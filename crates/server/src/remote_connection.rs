//! Remote connection pairing service for the Web Settings page (`I1-08`).
//!
//! The desktop app does not mount this section; a local Web Host exposes a
//! real state machine here: one-time QR login tickets (credential in the URL
//! fragment), pairing requests that another device creates by presenting a
//! ticket, owner decisions (approve/deny), and a persisted device list with
//! sign-out. Ticket/secret values are unguessable UUIDs; only the owner
//! bearer can read state or decide a request, while `request` accepts the
//! ticket capability itself (the QR payload) exactly once.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

use axum::Json;
use axum::extract::{Path as AxumPath, State};
use axum::http::{HeaderMap, StatusCode};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::{AppState, authorize};

const DEFAULT_TICKET_LIFETIME_MS: u64 = 120_000;
const POLL_INTERVAL_MS: u64 = 1_000;
const COOKIE_MAX_AGE_DAYS: u64 = 30;
const REQUEST_LIFETIME_MS: u64 = 120_000;

#[derive(Default)]
struct Ticket {
    id: String,
    secret: String,
    url: String,
    created_at: u64,
    expires_at: u64,
    ttl_ms: u64,
    expired: bool,
}

#[derive(Default)]
struct RemoteState {
    qr: Option<Ticket>,
    requests: Vec<Value>,
}

fn states() -> &'static Mutex<HashMap<PathBuf, RemoteState>> {
    static STATES: OnceLock<Mutex<HashMap<PathBuf, RemoteState>>> = OnceLock::new();
    STATES.get_or_init(|| Mutex::new(HashMap::new()))
}

fn with_state<T>(home: &Path, action: impl FnOnce(&mut RemoteState) -> T) -> T {
    let mut guard = states()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let state = guard.entry(home.to_path_buf()).or_default();
    action(state)
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| u64::try_from(duration.as_millis()).unwrap_or(u64::MAX))
        .unwrap_or(0)
}

fn device_file(home: &Path) -> PathBuf {
    home.join("remote-connection.json")
}

fn read_devices(home: &Path) -> Vec<Value> {
    let Ok(text) = std::fs::read_to_string(device_file(home)) else {
        return Vec::new();
    };
    serde_json::from_str::<Value>(&text)
        .ok()
        .and_then(|value| value.get("devices").and_then(Value::as_array).cloned())
        .unwrap_or_default()
}

fn write_devices(home: &Path, devices: &[Value]) -> std::io::Result<()> {
    std::fs::create_dir_all(home)?;
    let path = device_file(home);
    let temporary = path.with_extension("json.tmp");
    std::fs::write(
        &temporary,
        serde_json::to_vec_pretty(&json!({ "devices": devices })).unwrap_or_default(),
    )?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&temporary, std::fs::Permissions::from_mode(0o600));
    }
    std::fs::rename(temporary, path)
}

fn address(state: &AppState) -> String {
    let bind = state.config.bind;
    if bind.ip().is_unspecified() {
        format!("http://127.0.0.1:{}", bind.port())
    } else {
        format!("http://{bind}")
    }
}

fn state_snapshot(state: &AppState) -> Value {
    let home = &state.config.home;
    let now = now_ms();
    let mut devices = vec![json!({
        "id": "current",
        "name": "This device",
        "status": "online",
        "lastSignIn": now,
        "authority": address(state),
        "current": true,
    })];
    devices.extend(read_devices(home));

    let (qr, requests) = with_state(home, |remote| {
        if let Some(ticket) = remote.qr.as_mut()
            && now >= ticket.expires_at
        {
            ticket.expired = true;
        }
        let requests = remote
            .requests
            .iter()
            .filter(|request| {
                request
                    .get("expiresAt")
                    .and_then(Value::as_u64)
                    .is_none_or(|expires| expires > now)
            })
            .cloned()
            .collect::<Vec<_>>();
        remote.requests = requests.clone();
        let qr = remote.qr.as_ref().map(|ticket| {
            json!({
                "id": ticket.id,
                "url": ticket.url,
                "createdAt": ticket.created_at,
                "expiresAt": ticket.expires_at,
                "ttlMs": ticket.ttl_ms,
                "expired": ticket.expired || now >= ticket.expires_at,
            })
        });
        (qr, requests)
    });

    json!({
        "address": address(state),
        "pollIntervalMs": POLL_INTERVAL_MS,
        "ticketLifetimeMs": DEFAULT_TICKET_LIFETIME_MS,
        "cookieMaxAgeDays": COOKIE_MAX_AGE_DAYS,
        "currentDeviceId": "current",
        "devices": devices,
        "pairingRequests": requests,
        "qr": qr,
        "extensions": [],
    })
}

/// `GET /v1/remote-connection/state`: the owner-visible snapshot.
pub(crate) async fn get_state(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, StatusCode> {
    authorize(&state, &headers, None)?;
    Ok(Json(state_snapshot(&state)))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateQr {
    #[serde(default)]
    ttl_ms: Option<u64>,
}

/// `POST /v1/remote-connection/qr`: create (or regenerate) a one-time ticket.
pub(crate) async fn create_qr(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Option<Json<CreateQr>>,
) -> Result<Json<Value>, StatusCode> {
    authorize(&state, &headers, None)?;
    let requested = body
        .and_then(|Json(body)| body.ttl_ms)
        .unwrap_or(DEFAULT_TICKET_LIFETIME_MS);
    let ttl_ms = requested.clamp(200, 3_600_000);
    let now = now_ms();
    let id = uuid::Uuid::new_v4().simple().to_string();
    let secret = uuid::Uuid::new_v4().simple().to_string();
    let url = format!("{}/?login=qr&ticket={}#{}", address(&state), id, secret);
    let ticket = Ticket {
        id: id.clone(),
        secret,
        url: url.clone(),
        created_at: now,
        expires_at: now.saturating_add(ttl_ms),
        ttl_ms,
        expired: false,
    };
    let home = state.config.home.clone();
    with_state(&home, |remote| {
        remote.qr = Some(ticket);
        remote.requests.clear();
    });
    Ok(Json(state_snapshot(&state)))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CancelQr {
    #[serde(default)]
    id: Option<String>,
}

/// `POST /v1/remote-connection/qr/cancel`: withdraw the current ticket.
pub(crate) async fn cancel_qr(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Option<Json<CancelQr>>,
) -> Result<Json<Value>, StatusCode> {
    authorize(&state, &headers, None)?;
    let expected = body.and_then(|Json(body)| body.id);
    let home = state.config.home.clone();
    with_state(&home, |remote| {
        if expected
            .as_deref()
            .is_none_or(|id| remote.qr.as_ref().is_some_and(|ticket| ticket.id == id))
        {
            remote.qr = None;
            remote.requests.clear();
        }
    });
    Ok(Json(state_snapshot(&state)))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RequestPairing {
    ticket: String,
    #[serde(default)]
    secret: String,
    #[serde(default)]
    device_name: Option<String>,
    #[serde(default)]
    authority: Option<String>,
    #[serde(default)]
    source_ip: Option<String>,
}

/// `POST /v1/remote-connection/request`: a second device presents the QR
/// capability and asks the owner to approve it. The ticket is single-use: an
/// accepted request consumes it (`expired=true`), a replayed or expired
/// ticket is refused.
pub(crate) async fn request_pairing(
    State(state): State<AppState>,
    Json(body): Json<RequestPairing>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let now = now_ms();
    let home = state.config.home.clone();
    let request_id = uuid::Uuid::new_v4().simple().to_string();
    let request = with_state(&home, |remote| {
        let Some(ticket) = remote.qr.as_mut() else {
            return Err((
                StatusCode::NOT_FOUND,
                Json(json!({"error": "remote/no-ticket", "message": "no active QR login ticket"})),
            ));
        };
        if ticket.id != body.ticket || now >= ticket.expires_at || ticket.expired {
            return Err((
                StatusCode::GONE,
                Json(
                    json!({"error": "remote/ticket-expired", "message": "QR login ticket is expired or was already used"}),
                ),
            ));
        }
        if body.secret != ticket.secret {
            return Err((
                StatusCode::FORBIDDEN,
                Json(
                    json!({"error": "remote/ticket-denied", "message": "QR login credential does not match"}),
                ),
            ));
        }
        ticket.expired = true;
        let request = json!({
            "id": request_id,
            "deviceName": body.device_name.clone().unwrap_or_else(|| "Paired device".to_owned()),
            "authority": body.authority.clone().unwrap_or_else(|| address(&state)),
            "sourceIp": body.source_ip.clone().unwrap_or_else(|| "127.0.0.1".to_owned()),
            "createdAt": now,
            "expiresAt": now.saturating_add(REQUEST_LIFETIME_MS),
        });
        remote.requests.push(request);
        Ok(())
    });
    match request {
        Ok(()) => Ok(Json(json!({ "ok": true, "requestId": request_id }))),
        Err(failure) => Err(failure),
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DecidePairing {
    id: String,
    approve: bool,
}

/// `POST /v1/remote-connection/pairing/decide`: approve or deny one request.
pub(crate) async fn decide_pairing(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<DecidePairing>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    authorize(&state, &headers, None).map_err(|status| {
        (
            status,
            Json(json!({"error": "remote/unauthorized", "message": "unauthorized"})),
        )
    })?;
    let now = now_ms();
    let home = state.config.home.clone();
    let pending = with_state(&home, |remote| {
        let position = remote
            .requests
            .iter()
            .position(|request| request["id"] == body.id)?;
        let request = remote.requests.remove(position);
        remote.requests.retain(|request| request["id"] != body.id);
        Some(request)
    });
    let Some(request) = pending else {
        return Err((
            StatusCode::NOT_FOUND,
            Json(
                json!({"error": "remote/request-not-found", "message": "pairing request is no longer pending"}),
            ),
        ));
    };
    if body.approve {
        let device = json!({
            "id": uuid::Uuid::new_v4().simple().to_string(),
            "name": request["deviceName"].as_str().unwrap_or("Paired device"),
            "status": "online",
            "lastSignIn": now,
            "authority": request["authority"].as_str().unwrap_or(""),
            "sourceIp": request["sourceIp"].as_str().unwrap_or(""),
            "current": false,
        });
        let mut devices = read_devices(&home);
        devices.push(device);
        write_devices(&home, &devices).map_err(|error| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"error": "remote/store-failed", "message": error.to_string()})),
            )
        })?;
    }
    Ok(Json(state_snapshot(&state)))
}

/// `DELETE /v1/remote-connection/devices/{id}`: sign a paired device out.
pub(crate) async fn remove_device(
    State(state): State<AppState>,
    AxumPath(id): AxumPath<String>,
    headers: HeaderMap,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    authorize(&state, &headers, None).map_err(|status| {
        (
            status,
            Json(json!({"error": "remote/unauthorized", "message": "unauthorized"})),
        )
    })?;
    if id == "current" {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(
                json!({"error": "remote/current-device", "message": "the current device cannot sign itself out"}),
            ),
        ));
    }
    let home = state.config.home.clone();
    let mut devices = read_devices(&home);
    let before = devices.len();
    devices.retain(|device| device["id"] != id);
    if devices.len() == before {
        return Err((
            StatusCode::NOT_FOUND,
            Json(json!({"error": "remote/device-not-found", "message": "device is not paired"})),
        ));
    }
    write_devices(&home, &devices).map_err(|error| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"error": "remote/store-failed", "message": error.to_string()})),
        )
    })?;
    Ok(Json(state_snapshot(&state)))
}
