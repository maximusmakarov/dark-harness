//! Shell overlays: file preview, tool-call inspector and plugin detail dialog.
//! Extracted from the App view; each panel reads one signal.

use dshr_i18n::Lang;
use leptos::prelude::*;

use crate::ui::api::*;
use crate::ui::icons::Icon;

#[component]
pub(crate) fn FilePreviewModal(
    file_preview: RwSignal<Option<FilePreview>>,
    lang: RwSignal<Lang>,
) -> impl IntoView {
    move || {
        let language = lang.get();
        let labels = language.shell_labels();
        file_preview.get().map(|preview| view! {
            <dialog open class="inspector" data-file=preview.path.clone()>
                <h3>{language.file_title(&preview.path)}</h3>
                <div class="row">
                    <button on:click=move |_| file_preview.set(None)>{labels.close}</button>
                    {(!preview.error.is_empty()).then(|| view! { <span class="tool">{preview.error.clone()}</span> })}
                    {preview.loading.then(|| view! { <span class="tool">{labels.loading}</span> })}
                </div>
                <pre class="file-content">{preview.content.clone()}</pre>
            </dialog>
        })
    }
}

#[component]
pub(crate) fn CallInspectorModal(
    call_inspector: RwSignal<Option<serde_json::Value>>,
    lang: RwSignal<Lang>,
) -> impl IntoView {
    move || {
        let labels = lang.get().shell_labels();
        call_inspector.get().map(|value| {
            let call_id = value["id"].as_str().unwrap_or_default().to_owned();
            let pretty = serde_json::to_string_pretty(&value).unwrap_or_default();
            view! {
                <dialog open class="inspector" data-call=call_id>
                    <h3>{labels.tool_call}</h3>
                    <pre class="call-json">{pretty}</pre>
                    <div class="row">
                        <button on:click=move |_| call_inspector.set(None)>{labels.close}</button>
                    </div>
                </dialog>
            }
        })
    }
}

#[component]
pub(crate) fn PluginDetailModal(
    plugin_info: RwSignal<Option<PluginInfoView>>,
    install_cb: Callback<String>,
    lang: RwSignal<dshr_i18n::Lang>,
) -> impl IntoView {
    move || {
        plugin_info.get().map(|info| {
            let install_name = info.name.clone();
            let labels = lang.get().plugins_labels();
            view! {
                <div class="modal-mask" on:click=move |_| plugin_info.set(None)></div>
                <dialog open class="plugin-detail" aria-modal="true">
                    <header class="plugin-detail-head">
                        <div class="plugin-art"><Icon name="plugins" /></div>
                        <div class="plugin-detail-title">
                            <h3>{info.name.clone()}</h3>
                            <span>{format!("v{}", info.version)}</span>
                        </div>
                        <button
                            class="plugins-close"
                            title=labels.close_plugin_details
                            on:click=move |_| plugin_info.set(None)
                        ><Icon name="x" /><span>{labels.close}</span></button>
                    </header>
                    <p class="plugin-detail-desc">{info.description.clone()}</p>
                    {(!info.homepage.is_empty()).then(|| view! {
                        <p class="plugin-detail-link">{format!("{}: {}", labels.homepage, info.homepage)}</p>
                    })}
                    {(!info.repository.is_empty()).then(|| view! {
                        <p class="plugin-detail-link">{format!("{}: {}", labels.repository, info.repository)}</p>
                    })}
                    <div class="plugin-card-actions">
                        <button class="primary" on:click=move |_| {
                            install_cb.run(install_name.clone());
                            plugin_info.set(None);
                        }>{labels.install}</button>
                        <button on:click=move |_| plugin_info.set(None)>{labels.close}</button>
                    </div>
                </dialog>
            }
        })
    }
}
