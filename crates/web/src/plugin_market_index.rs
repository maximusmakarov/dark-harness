//! DSH-compatible plugin market indexes in the Plugins dialog: manage index
//! sources, search/filter/sort/paginate one index, pick a version and install
//! it only after an explicit preview/confirmation step.

use dshr_i18n::Lang;
use leptos::prelude::*;
use serde_json::{Value, json};
use wasm_bindgen_futures::spawn_local;

use crate::ui::icons::Icon;
use crate::ui::net::{get_json, post_json, put_json};

/// Page sizes offered by the market pagination control; the server accepts
/// `limit` from 1 to 100.
const PAGE_SIZES: [usize; 4] = [10, 20, 50, 100];

/// Percent-encodes one query component. Kept in pure Rust (not
/// `encodeURIComponent`) so the query builder is unit-testable off-wasm.
fn encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(char::from(byte));
            }
            _ => {
                out.push('%');
                out.push_str(&format!("{byte:02X}"));
            }
        }
    }
    out
}

fn is_plain_http(url: &str) -> bool {
    url.trim()
        .get(..7)
        .is_some_and(|scheme| scheme.eq_ignore_ascii_case("http://"))
}

fn source_urls(sources: &[Value]) -> Vec<String> {
    sources
        .iter()
        .filter_map(|source| source["url"].as_str().map(str::to_owned))
        .collect()
}

/// Builds the GET path for one market page. Empty filters are omitted; labels
/// are comma separated because the server requires all of them to match.
#[allow(clippy::too_many_arguments)]
fn market_index_path(
    url: &str,
    query: &str,
    category: &str,
    labels: &[String],
    sort: &str,
    direction: &str,
    limit: usize,
    offset: usize,
) -> String {
    let mut path = format!(
        "/v1/plugins/market/index?url={}&q={}",
        encode(url),
        encode(query)
    );
    let category = category.trim();
    if !category.is_empty() {
        path.push_str(&format!("&category={}", encode(category)));
    }
    if !labels.is_empty() {
        path.push_str(&format!("&labels={}", encode(&labels.join(","))));
    }
    if !sort.trim().is_empty() {
        path.push_str(&format!("&sort={}", encode(sort.trim())));
    }
    if !direction.trim().is_empty() {
        path.push_str(&format!("&direction={}", encode(direction.trim())));
    }
    path.push_str(&format!("&limit={limit}&offset={offset}"));
    path
}

/// Appends the explicit `refresh=true` flag used by the Retry action so a
/// short-lived cached failure is bypassed and the upstream is hit again.
fn with_refresh(mut path: String, refresh: bool) -> String {
    if refresh {
        path.push_str("&refresh=true");
    }
    path
}

/// Picks the localized string out of a format-1 localized field (a plain
/// string or an object keyed by language id).
fn localized_value(value: &Value, lang: Lang) -> String {
    if let Some(text) = value.as_str() {
        return text.to_owned();
    }
    let Some(object) = value.as_object() else {
        return String::new();
    };
    object
        .get(lang.code())
        .and_then(Value::as_str)
        .or_else(|| object.get("en").and_then(Value::as_str))
        .or_else(|| object.values().find_map(Value::as_str))
        .unwrap_or_default()
        .to_owned()
}

/// Declared `metadata.categories` / `metadata.labels` / `metadata.sortKeys`
/// entries of the current index, as `(id, localized title)` sorted by title.
fn declared_options(metadata: &Value, collection: &str, lang: Lang) -> Vec<(String, String)> {
    let Some(group) = metadata.get(collection).and_then(Value::as_object) else {
        return Vec::new();
    };
    let mut options: Vec<(String, String)> = group
        .iter()
        .map(|(id, declaration)| {
            let title = declaration
                .get("title")
                .map(|title| localized_value(title, lang))
                .filter(|title| !title.is_empty())
                .unwrap_or_else(|| id.clone());
            (id.clone(), title)
        })
        .collect();
    options.sort_by(|left, right| {
        left.1
            .to_lowercase()
            .cmp(&right.1.to_lowercase())
            .then(left.0.cmp(&right.0))
    });
    options
}

fn declared_title(metadata: &Value, collection: &str, id: &str, lang: Lang) -> String {
    metadata
        .get(collection)
        .and_then(|group| group.get(id))
        .and_then(|declaration| declaration.get("title"))
        .map(|title| localized_value(title, lang))
        .filter(|title| !title.is_empty())
        .unwrap_or_else(|| id.to_owned())
}

fn version_rows(plugin: &Value) -> Vec<Value> {
    plugin["versions"].as_array().cloned().unwrap_or_default()
}

/// The version selected when a card first renders: the server's compatible
/// default, otherwise the first compatible (or first listed) version.
fn initial_version(plugin: &Value) -> String {
    if let Some(default) = plugin["defaultVersion"]
        .as_str()
        .filter(|version| !version.is_empty())
    {
        return default.to_owned();
    }
    let versions = version_rows(plugin);
    versions
        .iter()
        .find(|version| incompatibility(version).is_none())
        .or_else(|| versions.first())
        .and_then(|version| version["version"].as_str())
        .unwrap_or_default()
        .to_owned()
}

/// `Some((engines.dsh range, runtime version))` when the version is marked
/// incompatible by the server; `None` when it can be installed.
fn incompatibility(version: &Value) -> Option<(String, String)> {
    let compatibility = &version["compatibility"];
    if compatibility["compatible"].as_bool().unwrap_or(true) {
        return None;
    }
    Some((
        compatibility["requirements"]["engines.dsh"]
            .as_str()
            .unwrap_or_default()
            .to_owned(),
        compatibility["runtimeVersion"]
            .as_str()
            .unwrap_or_default()
            .to_owned(),
    ))
}

fn selected_incompatibility(versions: &[Value], selected: &str) -> Option<(String, String)> {
    versions
        .iter()
        .find(|version| version["version"].as_str() == Some(selected))
        .and_then(incompatibility)
}

/// Every market signal lives in one `Copy` bundle so the fetch/install helpers
/// and the per-card component can share it without cloning signal handles.
#[derive(Clone, Copy)]
struct MarketState {
    token: RwSignal<String>,
    lang: RwSignal<Lang>,
    plugin_status: RwSignal<String>,
    sources: RwSignal<Vec<Value>>,
    selected: RwSignal<String>,
    new_source: RwSignal<String>,
    insecure_allowed: RwSignal<bool>,
    query: RwSignal<String>,
    category: RwSignal<String>,
    labels: RwSignal<Vec<String>>,
    sort: RwSignal<String>,
    direction: RwSignal<String>,
    limit: RwSignal<usize>,
    offset: RwSignal<usize>,
    seq: RwSignal<u64>,
    results_url: RwSignal<String>,
    entries: RwSignal<Vec<Value>>,
    metadata: RwSignal<Value>,
    results_title: RwSignal<String>,
    total: RwSignal<usize>,
    next_offset: RwSignal<Option<usize>>,
    error: RwSignal<String>,
    loading: RwSignal<bool>,
    busy: RwSignal<bool>,
    pending: RwSignal<Option<Value>>,
    allow_scripts: RwSignal<bool>,
}

fn fetch_entries(state: MarketState, refresh: bool) {
    let url = state.selected.get_untracked();
    if url.is_empty() {
        state.entries.set(Vec::new());
        state.metadata.set(Value::Null);
        state.results_title.set(String::new());
        state.total.set(0);
        state.next_offset.set(None);
        state.loading.set(false);
        return;
    }
    let ticket = state.seq.get_untracked().saturating_add(1);
    state.seq.set(ticket);
    let path = with_refresh(
        market_index_path(
            &url,
            &state.query.get_untracked(),
            &state.category.get_untracked(),
            &state.labels.get_untracked(),
            &state.sort.get_untracked(),
            &state.direction.get_untracked(),
            state.limit.get_untracked(),
            state.offset.get_untracked(),
        ),
        refresh,
    );
    let token = state.token.get_untracked();
    state.loading.set(true);
    state.error.set(String::new());
    state.entries.set(Vec::new());
    state.next_offset.set(None);
    spawn_local(async move {
        let outcome = get_json::<Value>(&path, &token).await;
        // A slower response for an older query must not overwrite a newer one.
        if state.seq.get_untracked() != ticket {
            return;
        }
        match outcome {
            Ok(payload) => {
                state.results_url.set(url);
                state
                    .entries
                    .set(payload["plugins"].as_array().cloned().unwrap_or_default());
                state.metadata.set(payload["metadata"].clone());
                state.total.set(
                    payload["total"]
                        .as_u64()
                        .and_then(|value| usize::try_from(value).ok())
                        .unwrap_or(0),
                );
                state.next_offset.set(
                    payload["nextOffset"]
                        .as_u64()
                        .and_then(|value| usize::try_from(value).ok()),
                );
                state
                    .results_title
                    .set(payload["title"].as_str().unwrap_or_default().to_owned());
                state.error.set(String::new());
            }
            Err(message) => {
                state.entries.set(Vec::new());
                state.metadata.set(Value::Null);
                state.total.set(0);
                state.next_offset.set(None);
                state.error.set(message);
            }
        }
        state.loading.set(false);
    });
}

/// Resets the page offset and fetches the current filters.
fn reload_page(state: MarketState, offset: usize) {
    state.offset.set(offset);
    fetch_entries(state, false);
}

fn load_sources(state: MarketState, refresh: bool) {
    let token = state.token.get_untracked();
    spawn_local(async move {
        let path = if refresh {
            "/v1/plugins/market/indexes?refresh=true"
        } else {
            "/v1/plugins/market/indexes"
        };
        match get_json::<Value>(path, &token).await {
            Ok(payload) => {
                let list = payload["indexes"].as_array().cloned().unwrap_or_default();
                let urls = source_urls(&list);
                let current = state.selected.get_untracked();
                let healthy = |url: &str| {
                    list.iter().any(|source| {
                        source["url"].as_str() == Some(url)
                            && (source["error"].is_null()
                                || source["error"].as_str().is_some_and(str::is_empty))
                    })
                };
                let first_healthy = urls.iter().find(|url| healthy(url)).cloned();
                let next = if urls.contains(&current) && healthy(&current) {
                    current
                } else {
                    first_healthy
                        .or_else(|| urls.first().cloned())
                        .unwrap_or_default()
                };
                state.insecure_allowed.set(
                    payload["allow_insecure_market_indexes"]
                        .as_bool()
                        .unwrap_or(false),
                );
                state.sources.set(list);
                state.category.set(String::new());
                state.labels.set(Vec::new());
                state.sort.set("index".to_owned());
                state.direction.set(String::new());
                state.offset.set(0);
                state.selected.set(next);
                state.error.set(String::new());
                fetch_entries(state, refresh);
            }
            Err(message) => {
                state.error.set(message);
                state.loading.set(false);
            }
        }
    });
}

fn save_indexes(state: MarketState, urls: Vec<String>, clear_input: bool) {
    let token = state.token.get_untracked();
    state.busy.set(true);
    spawn_local(async move {
        match put_json::<Value>(
            "/v1/plugins/market/indexes",
            &token,
            &json!({"indexes": urls}),
        )
        .await
        {
            Ok(_) => {
                if clear_input {
                    state.new_source.set(String::new());
                }
                state.error.set(String::new());
                state.sources.set(Vec::new());
                state.selected.set(String::new());
                state.busy.set(false);
                load_sources(state, false);
            }
            Err(message) => {
                state.error.set(message);
                state.busy.set(false);
            }
        }
    });
}

/// Asks the server to describe the exact install target (name, version,
/// source, spec, registry, commit) and its lifecycle-script warning before
/// anything is installed.
fn preview_entry(state: MarketState, url: String, name: String, version: String) {
    let token = state.token.get_untracked();
    state.allow_scripts.set(false);
    state.error.set(String::new());
    state.busy.set(true);
    spawn_local(async move {
        match post_json::<Value>(
            "/v1/plugins/market/preview",
            &token,
            &json!({"url": url, "name": name, "version": version}),
        )
        .await
        {
            Ok(value) => {
                state.pending.set(Some(value));
                state.error.set(String::new());
            }
            Err(message) => {
                state.pending.set(None);
                let lang = state.lang.get_untracked();
                state.error.set(lang.market_preview_error(&message));
            }
        }
        state.busy.set(false);
    });
}

/// Runs the install only after the user confirmed the previewed target.
fn install_entry(state: MarketState, url: String, name: String, version: String) {
    let token = state.token.get_untracked();
    let allow = state.allow_scripts.get_untracked();
    let lang = state.lang.get_untracked();
    state
        .plugin_status
        .set(lang.market_install_progress(&name, &version));
    state.error.set(String::new());
    state.busy.set(true);
    spawn_local(async move {
        match post_json::<Value>(
            "/v1/plugins/market/install",
            &token,
            &json!({
                "url": url,
                "name": name.clone(),
                "version": version.clone(),
                "confirm": true,
                "allow_lifecycle_scripts": allow,
            }),
        )
        .await
        {
            Ok(value) => {
                let ok = value["ok"].as_bool().unwrap_or(false);
                let output = value["output"].as_str().unwrap_or_default();
                let lang = state.lang.get_untracked();
                if ok {
                    let scripts = value["lifecycle_scripts"].as_str().unwrap_or("blocked");
                    state
                        .plugin_status
                        .set(lang.market_installed(&name, &version, scripts));
                } else {
                    let detail: String = output.chars().take(240).collect();
                    state.plugin_status.set(lang.market_install_failed(&detail));
                }
                state.error.set(String::new());
            }
            Err(message) => {
                let lang = state.lang.get_untracked();
                state
                    .plugin_status
                    .set(lang.market_install_failed(&message));
                state.error.set(lang.market_install_error(&message));
            }
        }
        state.pending.set(None);
        state.busy.set(false);
    });
}

fn preview_field(preview: &Value, key: &str, fallback: &str) -> String {
    preview[key]
        .as_str()
        .filter(|value| !value.is_empty())
        .unwrap_or(fallback)
        .to_owned()
}

fn source_text(preview: &Value) -> String {
    let source = &preview["source"];
    match source["type"].as_str() {
        Some("git") => format!("git {}", source["url"].as_str().unwrap_or_default()),
        Some("npm") => match source["registry"].as_str() {
            Some(registry) => format!("npm ({registry})"),
            None => "npm".to_owned(),
        },
        _ => source.to_string(),
    }
}

#[component]
fn MarketPluginCard(
    plugin: Value,
    metadata: Value,
    url: String,
    state: MarketState,
) -> impl IntoView {
    let name = plugin["name"].as_str().unwrap_or_default().to_owned();
    let title = plugin["title"]
        .as_str()
        .filter(|title| !title.is_empty())
        .unwrap_or(&name)
        .to_owned();
    let description = plugin["description"]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    let author = plugin["author"].as_str().unwrap_or_default().to_owned();
    let installed = plugin["installed"].as_bool().unwrap_or(false);
    let versions = RwSignal::new(version_rows(&plugin));
    let selected_version = RwSignal::new(initial_version(&plugin));
    let url_empty = url.is_empty();

    let mut tags: Vec<(&'static str, String)> = Vec::new();
    if let Some(category) = plugin["category"].as_str().filter(|id| !id.is_empty()) {
        tags.push(("categories", category.to_owned()));
    }
    for label in plugin["labels"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
    {
        tags.push(("labels", label.to_owned()));
    }

    let incompatible =
        move || selected_incompatibility(&versions.get(), &selected_version.get()).is_some();
    let install_name = name.clone();

    view! {
        <article class="plugin-card plugin-market-card" data-market-plugin=name.clone()>
            <div class="plugin-card-head">
                <div class="plugin-art"><Icon name="plugins" /></div>
                <div class="plugin-card-copy">
                    <h4>{title}</h4>
                    <p>{description}</p>
                </div>
            </div>
            <div class="plugin-card-meta">
                <span class="plugin-tag">{name.clone()}</span>
                {tags
                    .into_iter()
                    .map(|(collection, id)| {
                        let title_id = id.clone();
                        let tag_metadata = metadata.clone();
                        view! {
                            <span class="plugin-tag plugin-market-tag" data-tag-id=id.clone()>
                                {move || {
                                    declared_title(
                                        &tag_metadata,
                                        collection,
                                        &title_id,
                                        state.lang.get(),
                                    )
                                }}
                            </span>
                        }
                    })
                    .collect_view()}
                {(!author.is_empty()).then(|| view! {
                    <span class="plugin-rating">{author}</span>
                })}
                <span class="plugin-rating">
                    {move || {
                        let count = versions.get().len();
                        state.lang.get().market_versions(count)
                    }}
                </span>
                {installed.then(|| view! {
                    <span class="plugin-tag">
                        {move || state.lang.get().market_labels().installed_tag}
                    </span>
                })}
            </div>
            <div class="plugin-market-card-row">
                <select
                    class="plugin-market-version"
                    aria-label=move || state.lang.get().market_labels().version
                    prop:value=move || selected_version.get()
                    on:change=move |event| {
                        selected_version.set(event_target_value(&event));
                    }
                >
                    {move || {
                        versions
                            .get()
                            .into_iter()
                            .map(|version| {
                                let id = version["version"]
                                    .as_str()
                                    .unwrap_or_default()
                                    .to_owned();
                                let option_incompat = incompatibility(&version);
                                let option_id = id.clone();
                                view! {
                                    <option value=id.clone()>
                                        {move || match &option_incompat {
                                            Some((requirement, _)) => state
                                                .lang
                                                .get()
                                                .market_incompatible_option(&option_id, requirement),
                                            None => option_id.clone(),
                                        }}
                                    </option>
                                }
                            })
                            .collect_view()
                    }}
                </select>
                <button
                    type="button"
                    class="primary plugin-market-install"
                    disabled=move || {
                        state.busy.get()
                            || url_empty
                            || selected_version.get().is_empty()
                            || incompatible()
                    }
                    on:click=move |_| {
                        let version = selected_version.get_untracked();
                        if version.is_empty() {
                            return;
                        }
                        preview_entry(state, url.clone(), install_name.clone(), version);
                    }
                >
                    {move || state.lang.get().market_labels().install}
                </button>
            </div>
            {move || {
                let note = selected_incompatibility(&versions.get(), &selected_version.get())
                    .map(|(requirement, runtime)| {
                        state
                            .lang
                            .get()
                            .market_incompatible_note(&requirement, &runtime)
                    })
                    .unwrap_or_default();
                if note.is_empty() {
                    return view! { <span></span> }.into_any();
                }
                view! {
                    <p class="plugin-market-warning plugin-market-compat" role="note">{note}</p>
                }
                    .into_any()
            }}
        </article>
    }
}

#[component]
pub(crate) fn PluginMarketIndex(
    token: RwSignal<String>,
    plugin_status: RwSignal<String>,
    lang: RwSignal<Lang>,
) -> impl IntoView {
    let state = MarketState {
        token,
        lang,
        plugin_status,
        sources: RwSignal::new(Vec::<Value>::new()),
        selected: RwSignal::new(String::new()),
        new_source: RwSignal::new(String::new()),
        insecure_allowed: RwSignal::new(false),
        query: RwSignal::new(String::new()),
        category: RwSignal::new(String::new()),
        labels: RwSignal::new(Vec::<String>::new()),
        sort: RwSignal::new("index".to_owned()),
        direction: RwSignal::new(String::new()),
        limit: RwSignal::new(20usize),
        offset: RwSignal::new(0usize),
        seq: RwSignal::new(0u64),
        results_url: RwSignal::new(String::new()),
        entries: RwSignal::new(Vec::<Value>::new()),
        metadata: RwSignal::new(Value::Null),
        results_title: RwSignal::new(String::new()),
        total: RwSignal::new(0usize),
        next_offset: RwSignal::new(None::<usize>),
        error: RwSignal::new(String::new()),
        loading: RwSignal::new(false),
        busy: RwSignal::new(false),
        pending: RwSignal::new(None::<Value>),
        allow_scripts: RwSignal::new(false),
    };
    Effect::new(move |_| load_sources(state, false));

    view! {
        <div class="plugins-group">
            <h4 class="plugins-group-title">
                {move || state.lang.get().market_labels().heading}
            </h4>
            <p class="plugin-market-note">
                {move || state.lang.get().market_labels().note}
            </p>
            <div class="plugin-market-sources">
                <select
                    prop:value=move || state.selected.get()
                    aria-label=move || state.lang.get().market_labels().heading
                    on:change=move |event| {
                        state.selected.set(event_target_value(&event));
                        state.pending.set(None);
                        state.allow_scripts.set(false);
                        state.category.set(String::new());
                        state.labels.set(Vec::new());
                        state.sort.set("index".to_owned());
                        state.direction.set(String::new());
                        reload_page(state, 0);
                    }
                >
                    <Show when=move || state.sources.get().is_empty() fallback=|| ()>
                        <option value="">
                            {move || state.lang.get().market_labels().no_sources}
                        </option>
                    </Show>
                    {move || {
                        state
                            .sources
                            .get()
                            .into_iter()
                            .map(|source| {
                                let url = source["url"]
                                    .as_str()
                                    .unwrap_or_default()
                                    .to_owned();
                                let title = source["title"]
                                    .as_str()
                                    .filter(|title| !title.is_empty())
                                    .unwrap_or(&url)
                                    .to_owned();
                                view! { <option value=url.clone()>{format!("{title} — {url}")}</option> }
                            })
                            .collect_view()
                    }}
                </select>
                <input
                    placeholder=move || state.lang.get().market_labels().source_placeholder
                    prop:value=move || state.new_source.get()
                    on:input=move |event| state.new_source.set(event_target_value(&event))
                />
                <button
                    type="button"
                    disabled=move || {
                        state.busy.get()
                            || state.loading.get()
                            || state.new_source.get().trim().is_empty()
                            || (is_plain_http(&state.new_source.get())
                                && !state.insecure_allowed.get())
                    }
                    on:click=move |_| {
                        let raw = state.new_source.get_untracked().trim().to_owned();
                        if raw.is_empty() {
                            return;
                        }
                        let mut urls = source_urls(&state.sources.get_untracked());
                        if !urls.iter().any(|url| url == &raw) {
                            urls.push(raw);
                        }
                        save_indexes(state, urls, true);
                    }
                >
                    {move || state.lang.get().market_labels().add_source}
                </button>
                <button
                    type="button"
                    disabled=move || {
                        state.busy.get() || state.loading.get() || state.selected.get().is_empty()
                    }
                    on:click=move |_| {
                        let target = state.selected.get_untracked();
                        if target.is_empty() {
                            return;
                        }
                        let urls: Vec<String> = source_urls(&state.sources.get_untracked())
                            .into_iter()
                            .filter(|url| url != &target)
                            .collect();
                        save_indexes(state, urls, false);
                    }
                >
                    {move || state.lang.get().market_labels().remove_source}
                </button>
            </div>
            {move || {
                let candidate = state.new_source.get();
                let selected = state.selected.get();
                let url = if is_plain_http(&candidate) {
                    candidate.trim().to_owned()
                } else if is_plain_http(&selected) {
                    selected
                } else {
                    return view! { <span></span> }.into_any();
                };
                let allowed = state.insecure_allowed.get();
                let message_url = url.clone();
                view! {
                    <p class="plugin-market-warning" role="note">
                        {move || {
                            state.lang.get().market_insecure_warning(&message_url, allowed)
                        }}
                    </p>
                }
                    .into_any()
            }}
            {move || {
                state
                    .sources
                    .get()
                    .into_iter()
                    .filter_map(|source| {
                        let url = source["url"]
                            .as_str()
                            .unwrap_or_default()
                            .to_owned();
                        source["message"]
                            .as_str()
                            .or_else(|| source["error"].as_str())
                            .filter(|error| !error.is_empty())
                            .map(|error| {
                                let error = error.to_owned();
                                view! {
                                    <p class="plugin-market-error">{format!("{url}: {error}")}</p>
                                }
                            })
                    })
                    .collect_view()
            }}
            <div class="plugin-market-search">
                <input
                    placeholder=move || state.lang.get().market_labels().search_placeholder
                    prop:value=move || state.query.get()
                    on:input=move |event| state.query.set(event_target_value(&event))
                    on:keydown=move |event: web_sys::KeyboardEvent| {
                        if event.key() == "Enter" {
                            event.prevent_default();
                            state.pending.set(None);
                            state.allow_scripts.set(false);
                            reload_page(state, 0);
                        }
                    }
                />
                <button
                    type="button"
                    disabled=move || {
                        state.loading.get() || state.busy.get() || state.selected.get().is_empty()
                    }
                    on:click=move |_| {
                        state.pending.set(None);
                        state.allow_scripts.set(false);
                        reload_page(state, 0);
                    }
                >
                    {move || state.lang.get().market_labels().search}
                </button>
            </div>
            <div class="plugin-market-filters">
                <label class="plugin-market-filter">
                    <span>{move || state.lang.get().market_labels().category}</span>
                    <select
                        prop:value=move || state.category.get()
                        disabled=move || state.loading.get() || state.busy.get()
                        on:change=move |event| {
                            state.category.set(event_target_value(&event));
                            reload_page(state, 0);
                        }
                    >
                        <option value="">
                            {move || state.lang.get().market_labels().all_categories}
                        </option>
                        {move || {
                            declared_options(&state.metadata.get(), "categories", state.lang.get())
                                .into_iter()
                                .map(|(id, title)| view! { <option value=id.clone()>{title}</option> })
                                .collect_view()
                        }}
                    </select>
                </label>
                {move || {
                    let options = declared_options(&state.metadata.get(), "labels", state.lang.get());
                    if options.is_empty() {
                        return view! { <span></span> }.into_any();
                    }
                    view! {
                        <div class="plugin-market-filter plugin-market-labels">
                            <span>{move || state.lang.get().market_labels().labels}</span>
                            <div class="plugin-market-label-list">
                                {options
                                    .into_iter()
                                    .map(|(id, title)| {
                                        let value_id = id.clone();
                                        let checked_id = id.clone();
                                        view! {
                                            <label class="plugin-market-label">
                                                <input
                                                    type="checkbox"
                                                    value=value_id.clone()
                                                    prop:checked=move || {
                                                        state
                                                            .labels
                                                            .get()
                                                            .iter()
                                                            .any(|label| label == &checked_id)
                                                    }
                                                    on:change=move |event| {
                                                        let id = event_target_value(&event);
                                                        let checked = event_target_checked(&event);
                                                        state
                                                            .labels
                                                            .update(|list| {
                                                                if checked {
                                                                    if !list.contains(&id) {
                                                                        list.push(id);
                                                                    }
                                                                } else {
                                                                    list.retain(|item| item != &id);
                                                                }
                                                            });
                                                        reload_page(state, 0);
                                                    }
                                                />
                                                <span>{title}</span>
                                            </label>
                                        }
                                    })
                                    .collect_view()}
                            </div>
                        </div>
                    }
                        .into_any()
                }}
                <label class="plugin-market-filter">
                    <span>{move || state.lang.get().market_labels().sort}</span>
                    <select
                        prop:value=move || state.sort.get()
                        disabled=move || state.loading.get() || state.busy.get()
                        on:change=move |event| {
                            state.sort.set(event_target_value(&event));
                            reload_page(state, 0);
                        }
                    >
                        <option value="index">
                            {move || state.lang.get().market_labels().sort_index}
                        </option>
                        <option value="relevance">
                            {move || state.lang.get().market_labels().sort_relevance}
                        </option>
                        <option value="published">
                            {move || state.lang.get().market_labels().sort_published}
                        </option>
                        {move || {
                            declared_options(&state.metadata.get(), "sortKeys", state.lang.get())
                                .into_iter()
                                .filter(|(id, _)| {
                                    !matches!(id.as_str(), "index" | "relevance" | "published")
                                })
                                .map(|(id, title)| {
                                    view! { <option value=format!("key:{id}")>{title}</option> }
                                })
                                .collect_view()
                        }}
                    </select>
                </label>
                <label class="plugin-market-filter">
                    <span>{move || state.lang.get().market_labels().direction}</span>
                    <select
                        prop:value=move || state.direction.get()
                        disabled=move || state.loading.get() || state.busy.get()
                        on:change=move |event| {
                            state.direction.set(event_target_value(&event));
                            reload_page(state, 0);
                        }
                    >
                        <option value="">
                            {move || state.lang.get().market_labels().direction_default}
                        </option>
                        <option value="asc">
                            {move || state.lang.get().market_labels().ascending}
                        </option>
                        <option value="desc">
                            {move || state.lang.get().market_labels().descending}
                        </option>
                    </select>
                </label>
                <label class="plugin-market-filter">
                    <span>{move || state.lang.get().market_labels().per_page}</span>
                    <select
                        prop:value=move || state.limit.get().to_string()
                        disabled=move || state.loading.get() || state.busy.get()
                        on:change=move |event| {
                            let size = event_target_value(&event)
                                .parse::<usize>()
                                .ok()
                                .filter(|size| PAGE_SIZES.contains(size))
                                .unwrap_or(20);
                            state.limit.set(size);
                            reload_page(state, 0);
                        }
                    >
                        {PAGE_SIZES
                            .iter()
                            .map(|size| view! { <option value=size.to_string()>{size.to_string()}</option> })
                            .collect_view()}
                    </select>
                </label>
            </div>
            <p class="plugin-market-error" role="alert">{move || state.error.get()}</p>
            {move || {
                let has_error = !state.error.get().is_empty()
                    || state.sources.get().iter().any(|source| {
                        source["error"]
                            .as_str()
                            .is_some_and(|error| !error.is_empty())
                    });
                if !has_error {
                    return view! { <span></span> }.into_any();
                }
                let label = if state.lang.get().is_ru() {
                    "Повторить"
                } else {
                    "Retry"
                };
                view! {
                    <button
                        type="button"
                        class="plugin-market-retry"
                        disabled=move || state.loading.get() || state.busy.get()
                        on:click=move |_| {
                            state.pending.set(None);
                            state.allow_scripts.set(false);
                            load_sources(state, true);
                        }
                    >
                        {label}
                    </button>
                }
                .into_any()
            }}
            <p class="plugin-market-total">
                {move || {
                    let lang = state.lang.get();
                    if state.loading.get() || state.results_title.get().is_empty() {
                        String::new()
                    } else {
                        lang.market_summary(&state.results_title.get(), state.total.get())
                    }
                }}
            </p>
            <div class="plugin-market-pagination">
                <button
                    type="button"
                    disabled=move || {
                        state.loading.get() || state.busy.get() || state.offset.get() == 0
                    }
                    on:click=move |_| {
                        let step = state.limit.get_untracked().max(1);
                        let previous = state.offset.get_untracked().saturating_sub(step);
                        reload_page(state, previous);
                    }
                >
                    {move || state.lang.get().market_labels().previous}
                </button>
                <span class="plugin-market-range">
                    {move || {
                        if state.total.get() == 0 || state.entries.get().is_empty() {
                            String::new()
                        } else {
                            let start = state.offset.get().saturating_add(1);
                            let end = state
                                .offset
                                .get()
                                .saturating_add(state.entries.get().len());
                            state.lang.get().market_range(start, end, state.total.get())
                        }
                    }}
                </span>
                <button
                    type="button"
                    disabled=move || {
                        state.loading.get()
                            || state.busy.get()
                            || state.next_offset.get().is_none()
                    }
                    on:click=move |_| {
                        if let Some(next) = state.next_offset.get_untracked() {
                            reload_page(state, next);
                        }
                    }
                >
                    {move || state.lang.get().market_labels().next}
                </button>
            </div>
            {move || {
                let Some(preview) = state.pending.get() else {
                    return view! { <span></span> }.into_any();
                };
                let labels = state.lang.get().market_labels();
                let name = preview_field(&preview, "name", "?");
                let version = preview_field(&preview, "version", "?");
                let source = source_text(&preview);
                let spec = preview_field(&preview, "spec", "?");
                let npm_spec = preview_field(&preview, "npm_spec", &spec);
                let registry = preview_field(&preview, "registry", labels.default_registry);
                let commit = preview_field(&preview, "commit", "—");
                let warning = preview["warning"]
                    .as_str()
                    .or_else(|| preview["lifecycle_scripts"]["warning"].as_str())
                    .unwrap_or(labels.lifecycle_unknown)
                    .to_owned();
                let compatibility = &preview["compatibility"];
                let incompatible = compatibility["compatible"].as_bool() == Some(false);
                let incompat_note = if incompatible {
                    let requirement = compatibility["requirements"]["engines.dsh"]
                        .as_str()
                        .unwrap_or_default()
                        .to_owned();
                    let runtime = compatibility["runtimeVersion"]
                        .as_str()
                        .unwrap_or_default()
                        .to_owned();
                    Some(
                        state
                            .lang
                            .get()
                            .market_incompatible_note(&requirement, &runtime),
                    )
                } else {
                    None
                };
                let install_url = preview_field(&preview, "url", "");
                let install_name = name.clone();
                let install_version = version.clone();
                view! {
                    <section
                        class="plugin-market-confirm"
                        role="dialog"
                        aria-label=labels.confirm_title
                    >
                        <h4>{labels.confirm_title}</h4>
                        <p class="plugin-market-confirm-line">
                            {format!("{}: {name}", labels.package)}
                        </p>
                        <p class="plugin-market-confirm-line">
                            {format!("{}: {version}", labels.version)}
                        </p>
                        <p class="plugin-market-confirm-line">
                            {format!("{}: {source}", labels.source)}
                        </p>
                        <p class="plugin-market-confirm-line">
                            {format!("{}: {spec}", labels.install_spec)}
                        </p>
                        <p class="plugin-market-confirm-line">
                            {format!("{}: {npm_spec}", labels.npm_spec)}
                        </p>
                        <p class="plugin-market-confirm-line">
                            {format!("{}: {registry}", labels.registry)}
                        </p>
                        <p class="plugin-market-confirm-line">
                            {format!("{}: {commit}", labels.commit)}
                        </p>
                        <p class="plugin-market-warning" role="note">{warning}</p>
                        {incompat_note.map(|note| view! {
                            <p class="plugin-market-warning plugin-market-compat" role="note">
                                {note}
                            </p>
                        })}
                        <label class="plugin-market-confirm-check">
                            <input
                                type="checkbox"
                                prop:checked=move || state.allow_scripts.get()
                                on:change=move |event| {
                                    state.allow_scripts.set(event_target_checked(&event))
                                }
                            />
                            {labels.allow_scripts}
                        </label>
                        <div class="plugin-market-confirm-actions">
                            <button
                                type="button"
                                class="primary"
                                disabled=move || state.busy.get() || incompatible
                                on:click=move |_| {
                                    install_entry(
                                        state,
                                        install_url.clone(),
                                        install_name.clone(),
                                        install_version.clone(),
                                    );
                                }
                            >
                                {labels.confirm_install}
                            </button>
                            <button
                                type="button"
                                disabled=move || state.busy.get()
                                on:click=move |_| {
                                    state.pending.set(None);
                                    state.allow_scripts.set(false);
                                }
                            >
                                {labels.cancel}
                            </button>
                        </div>
                    </section>
                }
                    .into_any()
            }}
            {move || {
                let lang = state.lang.get();
                let labels = lang.market_labels();
                if state.loading.get() {
                    return view! {
                        <p class="plugin-market-loading" role="status">{labels.loading}</p>
                    }
                        .into_any();
                }
                if state.entries.get().is_empty() {
                    if !state.error.get().is_empty() {
                        return view! { <span></span> }.into_any();
                    }
                    return view! { <p class="plugins-empty">{labels.empty}</p> }.into_any();
                }
                let url = state.results_url.get();
                let metadata = state.metadata.get();
                view! {
                    <div class="plugins-grid">
                        {state
                            .entries
                            .get()
                            .into_iter()
                            .map(|plugin| {
                                view! {
                                    <MarketPluginCard
                                        plugin=plugin
                                        metadata=metadata.clone()
                                        url=url.clone()
                                        state=state
                                    />
                                }
                            })
                            .collect_view()}
                    </div>
                }
                    .into_any()
            }}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn index_path_encodes_filters_and_paging() {
        let path = market_index_path(
            "https://market.example/index.json",
            "foo bar",
            "tools",
            &["new".to_owned(), "beta".to_owned()],
            "key:stars",
            "desc",
            10,
            20,
        );
        assert!(path.starts_with(
            "/v1/plugins/market/index?url=https%3A%2F%2Fmarket.example%2Findex.json&q=foo%20bar"
        ));
        assert!(path.contains("&category=tools"));
        assert!(path.contains("&labels=new%2Cbeta"));
        assert!(path.contains("&sort=key%3Astars"));
        assert!(path.contains("&direction=desc"));
        assert!(path.ends_with("&limit=10&offset=20"));
    }

    #[test]
    fn index_path_omits_empty_filters() {
        let path = market_index_path("https://x/index.json", "", "  ", &[], "index", "", 20, 0);
        assert_eq!(
            path,
            "/v1/plugins/market/index?url=https%3A%2F%2Fx%2Findex.json&q=&sort=index&limit=20&offset=0"
        );
    }

    #[test]
    fn retry_path_requests_a_fresh_upstream_fetch() {
        let path = with_refresh(
            market_index_path("https://x/index.json", "", "", &[], "index", "", 20, 0),
            true,
        );
        assert!(path.ends_with("&refresh=true"), "{path}");
        let plain = with_refresh(
            market_index_path("https://x/index.json", "", "", &[], "index", "", 20, 0),
            false,
        );
        assert!(!plain.contains("refresh"), "{plain}");
    }

    #[test]
    fn initial_version_prefers_default_then_compatible() {
        let plugin = json!({
            "defaultVersion": "1.1.0",
            "versions": [
                {"version": "1.1.0", "compatibility": {"compatible": true}},
                {"version": "1.0.0", "compatibility": {"compatible": true}}
            ]
        });
        assert_eq!(initial_version(&plugin), "1.1.0");

        let plugin = json!({
            "defaultVersion": null,
            "versions": [
                {"version": "2.0.0", "compatibility": {
                    "compatible": false,
                    "runtimeVersion": "0.3.0",
                    "requirements": {"engines.dsh": ">=99.0.0"}
                }},
                {"version": "1.0.0", "compatibility": {"compatible": true}}
            ]
        });
        assert_eq!(initial_version(&plugin), "1.0.0");

        let plugin = json!({
            "defaultVersion": null,
            "versions": [
                {"version": "2.0.0", "compatibility": {"compatible": false}}
            ]
        });
        assert_eq!(initial_version(&plugin), "2.0.0");
    }

    #[test]
    fn incompatible_versions_expose_the_requirement() {
        let version = json!({
            "version": "2.0.0",
            "compatibility": {
                "compatible": false,
                "runtimeVersion": "0.3.0",
                "requirements": {"engines.dsh": ">=99.0.0"}
            }
        });
        assert_eq!(
            incompatibility(&version),
            Some((">=99.0.0".to_owned(), "0.3.0".to_owned()))
        );
        let compatible = json!({"version": "1.0.0", "compatibility": {"compatible": true}});
        assert_eq!(incompatibility(&compatible), None);
    }

    #[test]
    fn declared_options_localize_and_sort() {
        let metadata = json!({
            "categories": {
                "tools": {"title": {"en": "Tools", "ru": "Инструменты"}},
                "media": {"title": "Media"}
            }
        });
        let en = declared_options(&metadata, "categories", Lang::En);
        assert_eq!(
            en,
            vec![
                ("media".to_owned(), "Media".to_owned()),
                ("tools".to_owned(), "Tools".to_owned())
            ]
        );
        let ru = declared_options(&metadata, "categories", Lang::Ru);
        assert!(
            ru.iter()
                .any(|(id, title)| id == "tools" && title == "Инструменты")
        );
        assert_eq!(
            declared_title(&metadata, "categories", "tools", Lang::Ru),
            "Инструменты"
        );
        assert_eq!(
            declared_title(&metadata, "categories", "missing", Lang::En),
            "missing"
        );
    }

    #[test]
    fn plain_http_sources_are_detected() {
        assert!(is_plain_http("http://example.com/index.json"));
        assert!(is_plain_http("  HTTP://example.com"));
        assert!(!is_plain_http("https://example.com/index.json"));
        assert!(!is_plain_http("git+https://example.com/repo"));
    }
}
