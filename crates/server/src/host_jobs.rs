//! Internal background-job bridge for Cordis sidecars.
//!
//! Plugins see `ctx.jobs`; the actual processes belong to the host's
//! `JobManager`, so list/output/kill go through the internal token.

use axum::Json;
use axum::extract::{Query, State};
use axum::http::{HeaderMap, StatusCode};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::{AppState, auth};

pub(crate) async fn list_jobs(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, StatusCode> {
    auth::internal_token_matches(&state, &headers)?;
    let Some(jobs) = state.jobs() else {
        return Ok(Json(json!({"jobs": []})));
    };
    let jobs: Vec<Value> = jobs
        .list()
        .await
        .into_iter()
        .map(|job| {
            json!({
                "id": job.id.to_string(),
                "command": job.command,
                "status": job.status.label(),
                "output_bytes": job.output_bytes,
            })
        })
        .collect();
    Ok(Json(json!({"jobs": jobs})))
}

pub(crate) async fn job_output(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<std::collections::HashMap<String, String>>,
) -> Result<Json<Value>, StatusCode> {
    auth::internal_token_matches(&state, &headers)?;
    let jobs = state.jobs().ok_or(StatusCode::NOT_FOUND)?;
    let id = query.get("id").ok_or(StatusCode::BAD_REQUEST)?;
    let output = jobs.output(id).await.map_err(|_| StatusCode::NOT_FOUND)?;
    Ok(Json(json!({"id": id, "output": output})))
}

#[derive(Debug, Deserialize)]
pub(crate) struct KillRequest {
    id: String,
}

pub(crate) async fn kill_job(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<KillRequest>,
) -> Result<Json<Value>, StatusCode> {
    auth::internal_token_matches(&state, &headers)?;
    let jobs = state.jobs().ok_or(StatusCode::NOT_FOUND)?;
    jobs.kill(&body.id)
        .await
        .map_err(|_| StatusCode::NOT_FOUND)?;
    Ok(Json(json!({"killed": body.id})))
}
