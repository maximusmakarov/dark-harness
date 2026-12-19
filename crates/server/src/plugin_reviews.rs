//! Plugin reviews: local storage plus peer-to-peer federation.
//!
//! Every instance keeps its own reviews in `<home>/plugin-reviews.json` and
//! exports them at `GET /v1/plugins/reviews/federation` in the
//! `dshr.plugin-reviews.v1` schema. Peers listed in
//! `plugins.review_federation.sources` are merged into `GET /v1/plugins/reviews`
//! (local reviews first, remote reviews tagged with the feed URL, duplicates
//! removed by rating/text/timestamp). No central database or hosted service is
//! required: any dshr instance or static HTTPS host can serve a feed.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use axum::Json;
use axum::extract::{Query, State};
use axum::http::{HeaderMap, StatusCode};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::{AppState, authorize, valid_package_name};

pub(crate) const FEDERATION_SCHEMA: &str = "dshr.plugin-reviews.v1";
const MAX_FEED_BYTES: usize = 2 * 1024 * 1024;
const MAX_REVIEWS_PER_PLUGIN: usize = 500;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Review {
    pub rating: u8,
    pub text: String,
    pub at: u64,
    /// Set only in API responses: `"local"` or the peer feed URL. Never stored.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct FederationPlugin {
    #[serde(default)]
    reviews: Vec<Review>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub(crate) struct FederationDocument {
    #[serde(default)]
    schema: String,
    #[serde(default)]
    generated_at: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    origin: Option<String>,
    #[serde(default)]
    plugins: BTreeMap<String, FederationPlugin>,
}

#[derive(Clone)]
struct CacheEntry {
    at: Instant,
    result: Result<FederationDocument, String>,
}

fn feed_cache() -> &'static Mutex<HashMap<String, CacheEntry>> {
    static CACHE: OnceLock<Mutex<HashMap<String, CacheEntry>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

fn reviews_path(home: &Path) -> PathBuf {
    home.join("plugin-reviews.json")
}

pub(crate) fn load_reviews(home: &Path) -> BTreeMap<String, Vec<Review>> {
    std::fs::read_to_string(reviews_path(home))
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

fn save_review(home: &Path, name: &str, rating: u8, text: &str) -> std::io::Result<(f64, usize)> {
    let mut reviews = load_reviews(home);
    reviews.entry(name.to_owned()).or_default().push(Review {
        rating,
        text: text.chars().take(2000).collect(),
        at: now_secs(),
        source: None,
    });
    let json = serde_json::to_string_pretty(&reviews)
        .map_err(|error| std::io::Error::other(error.to_string()))?;
    std::fs::write(reviews_path(home), json)?;
    Ok(summarize(
        reviews.get(name).map(Vec::as_slice).unwrap_or_default(),
    ))
}

pub(crate) fn summarize(reviews: &[Review]) -> (f64, usize) {
    let count = reviews.len();
    if count == 0 {
        return (0.0, 0);
    }
    let total: u32 = reviews.iter().map(|review| u32::from(review.rating)).sum();
    (f64::from(total) / count as f64, count)
}

#[derive(Debug, Deserialize)]
pub(crate) struct ReviewsQuery {
    name: Option<String>,
}

pub(crate) async fn plugin_reviews(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<ReviewsQuery>,
) -> Result<Json<Value>, StatusCode> {
    authorize(&state, &headers, None)?;
    let snapshot = federation_snapshot(&state).await;
    if let Some(name) = query.name {
        if !valid_package_name(&name) {
            return Err(StatusCode::BAD_REQUEST);
        }
        let list = snapshot.reviews.get(&name).cloned().unwrap_or_default();
        let (average, count) = summarize(&list);
        return Ok(Json(json!({
            "average": average,
            "count": count,
            "reviews": list,
            "federation": snapshot.sources
        })));
    }
    let mut plugins = serde_json::Map::new();
    for (name, list) in snapshot.reviews {
        let (average, count) = summarize(&list);
        plugins.insert(
            name,
            json!({"average": average, "count": count, "reviews": list}),
        );
    }
    Ok(Json(
        json!({"plugins": plugins, "federation": snapshot.sources}),
    ))
}

#[derive(Debug, Deserialize)]
pub(crate) struct AddReview {
    name: String,
    rating: u8,
    #[serde(default)]
    text: String,
}

pub(crate) async fn add_review(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<AddReview>,
) -> Result<Json<Value>, StatusCode> {
    authorize(&state, &headers, None)?;
    if !valid_package_name(&body.name)
        || !(1..=5).contains(&body.rating)
        || body.text.chars().count() > 2000
    {
        return Err(StatusCode::BAD_REQUEST);
    }
    let (average, count) = save_review(&state.config.home, &body.name, body.rating, &body.text)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(
        json!({"ok": true, "average": average, "count": count}),
    ))
}

/// Read-only export of this instance's local reviews for peers.
pub(crate) async fn federation_export(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<FederationDocument>, StatusCode> {
    authorize(&state, &headers, None)?;
    let local = load_reviews(&state.config.home);
    let plugins = local
        .into_iter()
        .map(|(name, reviews)| (name, FederationPlugin { reviews }))
        .collect();
    Ok(Json(FederationDocument {
        schema: FEDERATION_SCHEMA.to_owned(),
        generated_at: now_secs(),
        origin: Some("local".to_owned()),
        plugins,
    }))
}

struct FederationSnapshot {
    reviews: BTreeMap<String, Vec<Review>>,
    sources: Vec<Value>,
}

fn federation_config(state: &AppState) -> dshr_config::ReviewFederationConfig {
    dshr_config::ConfigLoader::new(&state.config.home, &state.config.profile)
        .load()
        .ok()
        .map(|loaded| loaded.config.plugins.review_federation)
        .unwrap_or_default()
}

pub(crate) async fn merged_reviews(state: &AppState) -> BTreeMap<String, Vec<Review>> {
    federation_snapshot(state).await.reviews
}

async fn federation_snapshot(state: &AppState) -> FederationSnapshot {
    let language = crate::errors::request_language(state);
    let mut reviews = load_reviews(&state.config.home);
    for list in reviews.values_mut() {
        for review in list.iter_mut() {
            review.source = Some("local".to_owned());
        }
    }
    let config = federation_config(state);
    let mut sources = Vec::new();
    for source in &config.sources {
        let url = source.url.trim();
        match cached_feed(url, source.token_env.as_deref(), &config).await {
            Ok(document) => {
                let count: usize = document
                    .plugins
                    .values()
                    .map(|plugin| plugin.reviews.len())
                    .sum();
                for (name, plugin) in document.plugins {
                    if !valid_package_name(&name) {
                        continue;
                    }
                    let entry = reviews.entry(name).or_default();
                    for mut review in plugin.reviews {
                        if entry.len() >= MAX_REVIEWS_PER_PLUGIN {
                            break;
                        }
                        review.source = Some(url.to_owned());
                        let duplicate = entry.iter().any(|existing| {
                            existing.rating == review.rating
                                && existing.text == review.text
                                && existing.at == review.at
                        });
                        if !duplicate {
                            entry.push(review);
                        }
                    }
                }
                sources.push(json!({
                    "url": url,
                    "ok": true,
                    "error": Value::Null,
                    "reviews": count
                }));
            }
            Err(error) => {
                let localized =
                    crate::errors::error_fields(language, StatusCode::BAD_GATEWAY, &error);
                sources.push(json!({
                    "url": url,
                    "ok": false,
                    "error": error,
                    "reviews": 0,
                    "code": localized["code"],
                    "message": localized["message"],
                    "message_key": localized["message_key"],
                }));
            }
        }
    }
    FederationSnapshot { reviews, sources }
}

async fn cached_feed(
    url: &str,
    token_env: Option<&str>,
    config: &dshr_config::ReviewFederationConfig,
) -> Result<FederationDocument, String> {
    let ttl = Duration::from_secs(config.cache_ttl_seconds);
    let key = format!("{url}|{}", token_env.unwrap_or_default());
    {
        let guard = feed_cache()
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        if let Some(entry) = guard.get(&key)
            && entry.at.elapsed() < ttl
        {
            return entry.result.clone();
        }
    }
    let result = fetch_feed(
        url,
        token_env,
        config.timeout_seconds,
        config.allow_insecure_sources,
    )
    .await;
    let mut guard = feed_cache()
        .lock()
        .unwrap_or_else(|error| error.into_inner());
    guard.insert(
        key,
        CacheEntry {
            at: Instant::now(),
            result: result.clone(),
        },
    );
    result
}

async fn fetch_feed(
    url: &str,
    token_env: Option<&str>,
    timeout_seconds: u64,
    allow_insecure: bool,
) -> Result<FederationDocument, String> {
    let parsed =
        reqwest::Url::parse(url).map_err(|error| format!("invalid review feed URL: {error}"))?;
    let scheme = parsed.scheme();
    if scheme != "https" && !(scheme == "http" && allow_insecure) {
        return Err(format!(
            "review feed {url} must use https:// (plain http:// requires plugins.review_federation.allow_insecure_sources: true)"
        ));
    }
    if parsed.host_str().is_none() || !parsed.username().is_empty() || parsed.password().is_some() {
        return Err("review feed URL must have a host and no credentials".to_owned());
    }
    let token = match token_env {
        Some(name) => match std::env::var(name) {
            Ok(value) if !value.trim().is_empty() => Some(value),
            Ok(_) => return Err(format!("review feed token_env {name} is empty")),
            Err(_) => return Err(format!("review feed token_env {name} is not set")),
        },
        None => None,
    };
    let client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(timeout_seconds))
        .build()
        .map_err(|error| format!("review feed HTTP client: {error}"))?;
    let mut request = client
        .get(url)
        .header("User-Agent", "dshr-server")
        .header("Accept", "application/json");
    if let Some(token) = token {
        request = request.bearer_auth(token);
    }
    let response = request
        .send()
        .await
        .map_err(|error| format!("could not fetch review feed {url}: {error}"))?;
    if !response.status().is_success() {
        return Err(format!(
            "review feed {url} answered HTTP {}",
            response.status().as_u16()
        ));
    }
    if response
        .content_length()
        .is_some_and(|length| length > MAX_FEED_BYTES as u64)
    {
        return Err(format!("review feed {url} is larger than 2 MiB"));
    }
    let bytes = response
        .bytes()
        .await
        .map_err(|error| format!("could not read review feed {url}: {error}"))?;
    if bytes.len() > MAX_FEED_BYTES {
        return Err(format!("review feed {url} is larger than 2 MiB"));
    }
    let mut document: FederationDocument = serde_json::from_slice(&bytes)
        .map_err(|error| format!("review feed {url} is not valid JSON: {error}"))?;
    validate_document(&mut document, url)?;
    Ok(document)
}

fn validate_document(document: &mut FederationDocument, url: &str) -> Result<(), String> {
    if document.schema != FEDERATION_SCHEMA {
        return Err(format!(
            "review feed {url} has unsupported schema {:?} (expected {FEDERATION_SCHEMA})",
            document.schema
        ));
    }
    document.plugins.retain(|name, _| valid_package_name(name));
    for (name, plugin) in document.plugins.iter_mut() {
        plugin.reviews.truncate(MAX_REVIEWS_PER_PLUGIN);
        for review in &plugin.reviews {
            if !(1..=5).contains(&review.rating) {
                return Err(format!(
                    "review feed {url}: package {name} has a rating outside 1..=5"
                ));
            }
            if review.text.chars().count() > 2000 {
                return Err(format!(
                    "review feed {url}: package {name} has a review longer than 2000 characters"
                ));
            }
        }
        for review in plugin.reviews.iter_mut() {
            review.source = None;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summarizes_reviews_and_rejects_bad_feeds() {
        let reviews = vec![
            Review {
                rating: 5,
                text: "great".into(),
                at: 1,
                source: None,
            },
            Review {
                rating: 3,
                text: "ok".into(),
                at: 2,
                source: None,
            },
        ];
        assert_eq!(summarize(&reviews), (4.0, 2));

        let mut document = FederationDocument {
            schema: FEDERATION_SCHEMA.into(),
            ..Default::default()
        };
        assert!(validate_document(&mut document, "https://peer.example/feed").is_ok());

        let mut wrong = FederationDocument {
            schema: "other".into(),
            ..Default::default()
        };
        assert!(validate_document(&mut wrong, "https://peer.example/feed").is_err());

        let mut bad_rating = FederationDocument {
            schema: FEDERATION_SCHEMA.into(),
            ..Default::default()
        };
        bad_rating.plugins.insert(
            "cordis".into(),
            FederationPlugin {
                reviews: vec![Review {
                    rating: 9,
                    text: "bad".into(),
                    at: 1,
                    source: None,
                }],
            },
        );
        assert!(validate_document(&mut bad_rating, "https://peer.example/feed").is_err());
    }
}
