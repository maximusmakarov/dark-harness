//! Official DSH optional/on-demand bundles in the Plugins dialog: compatibility
//! markers with reasons and install for the entries dshr supports.

use dshr_i18n::{Lang, PluginsLabels};
use leptos::prelude::*;
use serde_json::{Value, json};
use wasm_bindgen_futures::spawn_local;

use crate::ui::icons::Icon;
use crate::ui::net::{get_json, post_json};

fn localized(value: &Value, lang: Lang) -> String {
    if let Some(text) = value.as_str() {
        return text.to_owned();
    }
    value
        .get(lang.code())
        .and_then(Value::as_str)
        .or_else(|| value.get("en").and_then(Value::as_str))
        .or_else(|| {
            value
                .as_object()
                .and_then(|object| object.values().find_map(Value::as_str))
        })
        .unwrap_or_default()
        .to_owned()
}

fn kind_label(kind: &str, labels: PluginsLabels) -> &'static str {
    match kind {
        "optional" => labels.kind_optional,
        "on-demand" => labels.kind_on_demand,
        "connector" => labels.kind_connector,
        _ => labels.kind_official,
    }
}

fn load_official(
    token: String,
    entries: RwSignal<Vec<Value>>,
    error: RwSignal<String>,
    busy: RwSignal<bool>,
    lang: RwSignal<Lang>,
) {
    busy.set(true);
    spawn_local(async move {
        match get_json::<Value>("/v1/plugins/official", &token).await {
            Ok(payload) => {
                entries.set(payload["entries"].as_array().cloned().unwrap_or_default());
                error.set(String::new());
            }
            Err(message) => error.set(lang.get_untracked().official_catalog_error(&message)),
        }
        busy.set(false);
    });
}

#[allow(clippy::too_many_arguments)]
fn install_official(
    token: String,
    name: String,
    entries: RwSignal<Vec<Value>>,
    error: RwSignal<String>,
    busy: RwSignal<bool>,
    plugin_status: RwSignal<String>,
    lang: RwSignal<Lang>,
) {
    plugin_status.set(lang.get_untracked().official_installing(&name));
    busy.set(true);
    spawn_local(async move {
        match post_json::<Value>(
            "/v1/plugins/official/install",
            &token,
            &json!({"name": name.clone()}),
        )
        .await
        {
            Ok(value) => {
                let ok = value["ok"].as_bool().unwrap_or(false);
                let language = lang.get_untracked();
                if ok {
                    plugin_status.set(language.official_installed(&name));
                } else {
                    let output = value["output"].as_str().unwrap_or_default();
                    let detail: String = output.chars().take(240).collect();
                    plugin_status.set(language.official_install_failed(&detail));
                }
                error.set(String::new());
                if let Ok(payload) = get_json::<Value>("/v1/plugins/official", &token).await {
                    entries.set(payload["entries"].as_array().cloned().unwrap_or_default());
                }
            }
            Err(message) => error.set(lang.get_untracked().official_install_error(&message)),
        }
        busy.set(false);
    });
}

#[component]
pub(crate) fn OfficialBundles(
    token: RwSignal<String>,
    plugin_status: RwSignal<String>,
    lang: RwSignal<Lang>,
) -> impl IntoView {
    let entries = RwSignal::new(Vec::<Value>::new());
    let error = RwSignal::new(String::new());
    let busy = RwSignal::new(false);
    Effect::new(move |_| {
        load_official(token.get_untracked(), entries, error, busy, lang);
    });

    view! {
        <div class="plugins-group">
            <h4 class="plugins-group-title">
                {move || lang.get().plugins_labels().official_title}
            </h4>
            <p class="plugin-market-note">
                {move || lang.get().plugins_labels().official_intro}
            </p>
            <p class="plugin-market-error" role="alert">{move || error.get()}</p>
            <Show
                when=move || !entries.get().is_empty()
                fallback=move || view! {
                    <p class="plugins-empty">
                        {move || lang.get().plugins_labels().loading_official}
                    </p>
                }
            >
                <div class="plugins-grid">
                    {move || {
                        let language = lang.get();
                        let labels = language.plugins_labels();
                        entries.get().into_iter().map(|entry| {
                            let package = entry["package"].as_str().unwrap_or_default().to_owned();
                            let title = localized(&entry["title"], language);
                            let title = if title.is_empty() { package.clone() } else { title };
                            let description = localized(&entry["description"], language);
                            let kind = kind_label(entry["kind"].as_str().unwrap_or_default(), labels);
                            let compatible = entry["compatible"].as_bool().unwrap_or(false);
                            let installed = entry["installed"].as_bool().unwrap_or(false);
                            let experimental = entry["experimental"].as_bool().unwrap_or(false);
                            let reason = entry["reason"].as_str().unwrap_or_default().to_owned();
                            let owner = entry["owner"].as_str().unwrap_or_default().to_owned();
                            let install_name = package.clone();
                            view! {
                                <article class="plugin-card plugin-official" data-official=package.clone() data-compatible=compatible.to_string()>
                                    <div class="plugin-card-head">
                                        <div class="plugin-art"><Icon name="plugins" /></div>
                                        <div class="plugin-card-copy">
                                            <h4>{title}</h4>
                                            <p>{description}</p>
                                        </div>
                                    </div>
                                    <div class="plugin-card-meta">
                                        <span class="plugin-tag">{kind}</span>
                                        <span class="plugin-tag">{package.clone()}</span>
                                        {experimental.then(|| view! { <span class="plugin-tag">{labels.experimental}</span> })}
                                        {compatible.then(|| view! { <span class="plugin-rating">{labels.compatible}</span> })}
                                        {(!compatible).then(|| view! { <span class="plugin-rating">{labels.incompatible}</span> })}
                                        {installed.then(|| view! { <span class="plugin-tag">{labels.installed_tag}</span> })}
                                    </div>
                                    {(!compatible).then(|| view! {
                                        <p class="plugin-market-warning" role="note">
                                            {language.plugin_not_installable(&reason)}
                                        </p>
                                    })}
                                    {(!compatible && !owner.is_empty()).then(|| view! {
                                        <p class="plugin-market-note" data-official-owner=owner.clone()>
                                            {language.official_owner(&owner)}
                                        </p>
                                    })}
                                    <div class="plugin-card-actions">
                                        {if compatible && !installed {
                                            view! {
                                                <button
                                                    type="button"
                                                    class="primary"
                                                    disabled=move || busy.get()
                                                    on:click=move |_| {
                                                        install_official(
                                                            token.get_untracked(),
                                                            install_name.clone(),
                                                            entries,
                                                            error,
                                                            busy,
                                                            plugin_status,
                                                            lang,
                                                        );
                                                    }
                                                >{labels.install}</button>
                                            }.into_any()
                                        } else if compatible {
                                            view! { <span class="plugin-update-note">{labels.installed_tag}</span> }.into_any()
                                        } else {
                                            view! { <span class="plugin-update-note error">{labels.incompatible}</span> }.into_any()
                                        }}
                                    </div>
                                </article>
                            }
                        }).collect_view()
                    }}
                </div>
            </Show>
        </div>
    }
}
