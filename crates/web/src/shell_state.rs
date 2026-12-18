//! Shell state glue: the sidebar entry projection, the host-state broadcast to
//! plugin frames and the session permission save.

use leptos::prelude::*;
use wasm_bindgen_futures::spawn_local;

use crate::ui::api::*;
use crate::ui::net::*;
use crate::ui::slots::{HostSession, push_host_state_all};

use serde_json::Value;

#[derive(Clone, Copy)]
pub(crate) struct StateCtx {
    pub(crate) access: RwSignal<String>,
    pub(crate) busy: RwSignal<bool>,
    pub(crate) current: RwSignal<Option<String>>,
    pub(crate) lang: RwSignal<dshr_i18n::Lang>,
    pub(crate) preset: RwSignal<String>,
    pub(crate) sessions: RwSignal<Vec<SessionSummary>>,
    pub(crate) theme: RwSignal<String>,
    pub(crate) token: RwSignal<String>,
    pub(crate) wide_layout: Memo<bool>,
}

#[allow(unused_variables)]
pub(crate) fn session_entries(ctx: StateCtx) -> Vec<HostSession> {
    let StateCtx {
        access,
        busy,
        current,
        lang,
        preset,
        sessions,
        theme,
        token,
        wide_layout,
    } = ctx;
    sessions
        .get_untracked()
        .iter()
        .map(|session| HostSession {
            id: session.id.clone(),
            title: session
                .title
                .clone()
                .unwrap_or_else(|| session.model.clone()),
            cwd: session.cwd.clone(),
            model: session.model.clone(),
            turns: session.turns,
        })
        .collect::<Vec<_>>()
}

#[allow(unused_variables)]
pub(crate) fn broadcast(ctx: StateCtx) {
    let StateCtx {
        access,
        busy,
        current,
        lang,
        preset,
        sessions,
        theme,
        token,
        wide_layout,
    } = ctx;
    let entries = session_entries(ctx);
    let current_session = current.get_untracked();
    // `wide` follows the real sidebar geometry: a collapsed rail or a
    // dragged-narrow sidebar is not the reference "wide" layout.
    let wide = wide_layout.get_untracked();
    let status = if busy.get_untracked() { "busy" } else { "idle" };
    push_host_state_all(
        &theme.get_untracked(),
        current_session.as_deref(),
        status,
        &entries,
        wide,
        lang.get_untracked().code(),
    );
}

#[allow(unused_variables)]
pub(crate) fn save_permission(ctx: StateCtx) {
    let StateCtx {
        access,
        busy,
        current,
        lang,
        preset,
        sessions,
        theme,
        token,
        wide_layout,
    } = ctx;
    let Some(id) = current.get_untracked() else {
        return;
    };
    let value = token.get_untracked();
    let preset_value = preset.get_untracked();
    let access_value = access.get_untracked();
    spawn_local(async move {
        let _ = put_json::<Value>(
            &format!("/v1/sessions/{id}/permission"),
            &value,
            &serde_json::json!({
                "preset": preset_value,
                "access": access_value,
            }),
        )
        .await;
    });
}
