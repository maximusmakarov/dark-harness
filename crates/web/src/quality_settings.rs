//! Quality settings: runtime limits (applied to the next turn), the effective
//! reasoning effort, and the project instructions/skills discovered on disk.

use leptos::prelude::*;
use serde_json::{Map, Value, json};
use wasm_bindgen_futures::spawn_local;

use dshr_i18n::Lang;

use crate::ui::net::{get_json, post_json};

#[derive(Clone, Default)]
struct QualityForm {
    max_steps: String,
    max_tokens: String,
    output_limit_chars: String,
    threshold_tokens: String,
    keep_last_turns: String,
    max_summary_tokens: String,
}

fn text_of(section: Option<&Value>, key: &str) -> String {
    section
        .and_then(|value| value.get(key))
        .and_then(Value::as_u64)
        .map(|value| value.to_string())
        .unwrap_or_default()
}

fn apply_value(value: Value, snapshot: RwSignal<Option<Value>>, form: RwSignal<QualityForm>) {
    let compaction = value.get("compaction");
    form.set(QualityForm {
        max_steps: text_of(Some(&value), "max_steps"),
        max_tokens: text_of(Some(&value), "max_tokens"),
        output_limit_chars: text_of(Some(&value), "output_limit_chars"),
        threshold_tokens: text_of(compaction, "threshold_tokens"),
        keep_last_turns: text_of(compaction, "keep_last_turns"),
        max_summary_tokens: text_of(compaction, "max_summary_tokens"),
    });
    snapshot.set(Some(value));
}

#[component]
pub(crate) fn QualitySettings(token: RwSignal<String>, lang: RwSignal<Lang>) -> impl IntoView {
    let snapshot = RwSignal::new(None::<Value>);
    let form = RwSignal::new(QualityForm::default());
    let status = RwSignal::new(String::new());
    let error = RwSignal::new(String::new());

    let load = move || {
        let value = token.get_untracked();
        spawn_local(async move {
            match get_json::<Value>("/v1/config/quality", &value).await {
                Ok(payload) => {
                    apply_value(payload, snapshot, form);
                    error.set(String::new());
                }
                Err(message) => error.set(message),
            }
        });
    };
    Effect::new(move |_| load());

    let save = move |reset: bool| {
        let expected_revision = snapshot
            .get_untracked()
            .and_then(|value| value["revision"].as_u64());
        let body = if reset {
            json!({"reset": true, "expected_revision": expected_revision})
        } else {
            let current = form.get_untracked();
            let labels = lang.get_untracked().quality_labels();
            let fields = [
                ("max_steps", &current.max_steps, labels.max_steps),
                ("max_tokens", &current.max_tokens, labels.max_tokens),
                (
                    "output_limit_chars",
                    &current.output_limit_chars,
                    labels.output_limit,
                ),
                (
                    "compaction_threshold_tokens",
                    &current.threshold_tokens,
                    labels.compaction_threshold,
                ),
                (
                    "compaction_keep_last_turns",
                    &current.keep_last_turns,
                    labels.keep_last_turns,
                ),
                (
                    "compaction_max_summary_tokens",
                    &current.max_summary_tokens,
                    labels.max_summary,
                ),
            ];
            let mut object = Map::new();
            for (key, text, label) in fields {
                match text.trim().parse::<u64>() {
                    Ok(value) => {
                        object.insert(key.to_owned(), Value::from(value));
                    }
                    Err(_) => {
                        error.set(lang.get_untracked().quality_number_error(label));
                        return;
                    }
                }
            }
            if let Some(revision) = expected_revision {
                object.insert("expected_revision".into(), Value::from(revision));
            }
            Value::Object(object)
        };
        let value = token.get_untracked();
        error.set(String::new());
        let labels = lang.get_untracked().quality_labels();
        status.set(if reset {
            labels.restoring.to_owned()
        } else {
            labels.saving.to_owned()
        });
        spawn_local(async move {
            match post_json::<Value>("/v1/config/quality", &value, &body).await {
                Ok(payload) => {
                    apply_value(payload, snapshot, form);
                    let labels = lang.get_untracked().quality_labels();
                    status.set(if reset {
                        labels.restored.to_owned()
                    } else {
                        labels.saved.to_owned()
                    });
                }
                Err(message) => {
                    if message.contains("HTTP 409") {
                        // Another tab (or an external writer) moved the config
                        // revision; reload the effective values so the next
                        // save uses the current revision.
                        status.set(String::new());
                        error.set(lang.get_untracked().quality_labels().conflict.to_owned());
                        let value = token.get_untracked();
                        spawn_local(async move {
                            if let Ok(payload) =
                                get_json::<Value>("/v1/config/quality", &value).await
                            {
                                apply_value(payload, snapshot, form);
                            }
                        });
                    } else {
                        status.set(String::new());
                        error.set(message);
                    }
                }
            }
        });
    };

    view! {
        <div class="settings-section">
            <h4>{move || lang.get().quality_labels().heading}</h4>
            <p class="tool">{move || lang.get().quality_labels().intro}</p>
            {move || {
                let language = lang.get();
                let labels = language.quality_labels();
                snapshot.get().map(move |snapshot| {
                    let provider = snapshot["provider"].as_str().unwrap_or("—").to_owned();
                    let model = snapshot["model"].as_str().unwrap_or("—").to_owned();
                    let effort = &snapshot["reasoning_effort"];
                    let level = effort["level"].as_str().unwrap_or(labels.source_provider).to_owned();
                    let source = match effort["source"].as_str().unwrap_or("provider-default") {
                        "config" => labels.source_models,
                        "default" => labels.source_recommended,
                        _ => labels.source_provider,
                    };
                    let summary = language.quality_summary(&provider, &model, &level, source);
                    let defaults = &snapshot["defaults"];
                    let hint = language.quality_defaults(
                        defaults["max_steps"].as_u64().unwrap_or(0),
                        defaults["max_tokens"].as_u64().unwrap_or(0),
                        defaults["output_limit_chars"].as_u64().unwrap_or(0),
                        defaults["compaction"]["threshold_tokens"].as_u64().unwrap_or(0),
                    );
                    let agent_paths: Vec<String> = snapshot["instructions"]["agents"]
                        .as_array()
                        .map(|items| {
                            items
                                .iter()
                                .filter_map(|item| item["path"].as_str().map(str::to_owned))
                                .collect()
                        })
                        .unwrap_or_default();
                    let agent_lines: Vec<String> = if agent_paths.is_empty() {
                        vec![labels.no_agents.to_owned()]
                    } else {
                        agent_paths
                    };
                    let skill_lines: Vec<String> = snapshot["instructions"]["skills"]
                        .as_array()
                        .map(|items| {
                            items
                                .iter()
                                .map(|item| {
                                    let name = item["name"].as_str().unwrap_or("?");
                                    let description = item["description"].as_str().unwrap_or("");
                                    let path = item["path"].as_str().unwrap_or("");
                                    format!("{name} — {description} ({path})")
                                })
                                .collect()
                        })
                        .filter(|lines: &Vec<String>| !lines.is_empty())
                        .unwrap_or_else(|| vec![labels.no_skills.to_owned()]);
                    view! {
                        <p class="tool">{summary}</p>
                        <p class="tool">{hint}</p>
                        <p class="tool">{labels.instructions_note}</p>
                        <ul class="quality-list">
                            {agent_lines.into_iter().map(|line| view! { <li><code>{line}</code></li> }).collect_view()}
                        </ul>
                        <p class="tool">{labels.discovered_skills}</p>
                        <ul class="quality-list">
                            {skill_lines.into_iter().map(|line| view! { <li>{line}</li> }).collect_view()}
                        </ul>
                    }
                })
            }}
            <div class="quality-grid">
                <div class="settings-field">
                    <label class="settings-field-label" for="quality-max-steps">
                        {move || lang.get().quality_labels().max_steps}
                    </label>
                    <input
                        id="quality-max-steps"
                        type="number"
                        min="1"
                        max="200"
                        prop:value=move || form.get().max_steps
                        on:input=move |event| {
                            let value = event_target_value(&event);
                            form.update(|current| current.max_steps = value);
                        }
                    />
                </div>
                <div class="settings-field">
                    <label class="settings-field-label" for="quality-max-tokens">
                        {move || lang.get().quality_labels().max_tokens}
                    </label>
                    <input
                        id="quality-max-tokens"
                        type="number"
                        min="1"
                        max="1000000"
                        prop:value=move || form.get().max_tokens
                        on:input=move |event| {
                            let value = event_target_value(&event);
                            form.update(|current| current.max_tokens = value);
                        }
                    />
                </div>
                <div class="settings-field">
                    <label class="settings-field-label" for="quality-output-limit">
                        {move || lang.get().quality_labels().output_limit}
                    </label>
                    <input
                        id="quality-output-limit"
                        type="number"
                        min="1024"
                        max="1000000"
                        prop:value=move || form.get().output_limit_chars
                        on:input=move |event| {
                            let value = event_target_value(&event);
                            form.update(|current| current.output_limit_chars = value);
                        }
                    />
                </div>
                <div class="settings-field">
                    <label class="settings-field-label" for="quality-compaction-threshold">
                        {move || lang.get().quality_labels().compaction_threshold}
                    </label>
                    <input
                        id="quality-compaction-threshold"
                        type="number"
                        min="1000"
                        max="1000000"
                        prop:value=move || form.get().threshold_tokens
                        on:input=move |event| {
                            let value = event_target_value(&event);
                            form.update(|current| current.threshold_tokens = value);
                        }
                    />
                </div>
                <div class="settings-field">
                    <label class="settings-field-label" for="quality-keep-turns">
                        {move || lang.get().quality_labels().keep_last_turns}
                    </label>
                    <input
                        id="quality-keep-turns"
                        type="number"
                        min="1"
                        max="100"
                        prop:value=move || form.get().keep_last_turns
                        on:input=move |event| {
                            let value = event_target_value(&event);
                            form.update(|current| current.keep_last_turns = value);
                        }
                    />
                </div>
                <div class="settings-field">
                    <label class="settings-field-label" for="quality-summary-tokens">
                        {move || lang.get().quality_labels().max_summary}
                    </label>
                    <input
                        id="quality-summary-tokens"
                        type="number"
                        min="64"
                        max="16384"
                        prop:value=move || form.get().max_summary_tokens
                        on:input=move |event| {
                            let value = event_target_value(&event);
                            form.update(|current| current.max_summary_tokens = value);
                        }
                    />
                </div>
            </div>
            <div class="row">
                <button type="button" on:click=move |_| save(false)>
                    {move || lang.get().quality_labels().save}
                </button>
                <button type="button" on:click=move |_| save(true)>
                    {move || lang.get().quality_labels().reset}
                </button>
                <span class="tool">{move || status.get()}</span>
            </div>
            <p class="settings-error" role="alert">{move || error.get()}</p>
        </div>
    }
}
