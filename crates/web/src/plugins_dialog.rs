//! Plugins dialog of the shell: catalog, installed/updates tabs, detail panel and
//! the slot region. Extracted from the App view; all state and actions arrive as
//! props.

use leptos::prelude::*;

use crate::official_bundles::OfficialBundles;
use crate::plugin_market_index::PluginMarketIndex;
use crate::ui::api::*;
use crate::ui::icons::Icon;
use crate::ui::plugins::PackageCard;
use crate::ui::slots::SlotRegion;

use serde_json::Value;
use std::collections::BTreeMap;

#[component]
pub(crate) fn PluginsDialog(
    plugins_open: RwSignal<bool>,
    plugins_tab: RwSignal<String>,
    plugin_query: RwSignal<String>,
    plugin_status: RwSignal<String>,
    token: RwSignal<String>,
    lang: RwSignal<dshr_i18n::Lang>,
    plugin_updates: RwSignal<BTreeMap<String, PluginUpdate>>,
    installed_plugins: RwSignal<Vec<InstalledPlugin>>,
    live_plugins: RwSignal<Vec<LivePlugin>>,
    clients: RwSignal<Vec<ClientHalfInfo>>,
    reviews: RwSignal<BTreeMap<String, ReviewSummary>>,
    shown_packages: Memo<Vec<PackageHit>>,
    tools: RwSignal<Vec<ToolInfo>>,
    checking_updates: RwSignal<bool>,
    check_updates: Callback<()>,
    install_cb: Callback<String>,
    info_cb: Callback<String>,
    open_panel: Callback<ClientHalfInfo>,
    plugin_action: Callback<(&'static str, Value)>,
    reload_plugin: Callback<String>,
    review_cb: Callback<String>,
    search_plugins: Callback<()>,
    update_plugin: Callback<String>,
) -> impl IntoView {
    let check_updates = move || check_updates.run(());
    let open_panel = move |half: ClientHalfInfo| open_panel.run(half);
    let plugin_action = move |path: &'static str, body: Value| plugin_action.run((path, body));
    let reload_plugin = move |name: String| reload_plugin.run(name);
    let search_plugins = move || search_plugins.run(());
    let update_plugin = move |name: String| update_plugin.run(name);

    move || {
        plugins_open.get().then(|| {
            let language = lang.get();
            let labels = language.plugins_labels();
            view! {
                <div class="modal-mask" on:click=move |_| plugins_open.set(false)></div>
                <dialog open class="plugins-dialog" aria-modal="true">
                    <header class="plugins-head">
                        <div>
                            <h3>{labels.title}</h3>
                            <p>{labels.intro}</p>
                        </div>
                        <button
                            class="plugins-close"
                            title=labels.close_title
                            on:click=move |_| plugins_open.set(false)
                        ><Icon name="x" /><span>{labels.close}</span></button>
                    </header>
                    <div class="plugins-toolbar">
                        <div class="plugins-tabs" role="tablist">
                            {[
                                ("discover", labels.tab_discover),
                                ("market", labels.tab_market),
                                ("installed", labels.tab_installed),
                                ("builtin", labels.tab_builtin),
                            ].into_iter().map(|(id, label)| {
                                let selected_id = id.to_string();
                                let click_id = selected_id.clone();
                                view! {
                                    <button
                                        role="tab"
                                        class:active=move || plugins_tab.get() == selected_id
                                        on:click=move |_| plugins_tab.set(click_id.clone())
                                    >{label}</button>
                                }
                            }).collect_view()}
                        </div>
                        <div class="plugins-search">
                            <input
                                placeholder=labels.search_placeholder
                                prop:value=move || plugin_query.get()
                                on:input=move |event| plugin_query.set(event_target_value(&event))
                                on:keydown=move |event: web_sys::KeyboardEvent| {
                                    if event.key() == "Enter" {
                                        event.prevent_default();
                                        search_plugins();
                                    }
                                }
                            />
                            <button on:click=move |_| search_plugins()>{labels.search}</button>
                            <SlotRegion region="plugins.add" />
                        </div>
                    </div>
                    <p class="plugins-status">{move || plugin_status.get()}</p>
                    <div class="plugins-body">
                        {move || (plugins_tab.get() == "discover").then(move || view! {
                            <OfficialBundles token=token plugin_status=plugin_status lang=lang />
                            <div class="plugins-group">
                                <h4 class="plugins-group-title">
                                    {move || if plugin_query.get().trim().is_empty() { labels.featured } else { labels.search_results }}
                                </h4>
                                <Show when=move || !shown_packages.get().is_empty() fallback=move || view! {
                                    <p class="plugins-empty">{labels.no_plugins}</p>
                                }>
                                    <div class="plugins-grid">
                                        <For
                                            each=move || shown_packages.get()
                                            key=|package| package.name.clone()
                                            children=move |package| {
                                                let review = reviews
                                                    .get()
                                                    .get(&package.name)
                                                    .map(|summary| (summary.average, summary.count))
                                                    .unwrap_or((0.0, 0));
                                                view! {
                                                    <PackageCard
                                                        package=package
                                                        average=review.0
                                                        count=review.1
                                                        on_install=install_cb
                                                        on_info=info_cb
                                                        on_review=review_cb
                                                        lang=lang
                                                    />
                                                }
                                            }
                                        />
                                    </div>
                                </Show>
                            </div>
                        })}
                        {move || (plugins_tab.get() == "market").then(move || view! {
                            <PluginMarketIndex token=token plugin_status=plugin_status lang=lang />
                        })}
                        {move || (plugins_tab.get() == "installed").then(move || view! {
                            <div class="plugins-group">
                                <div class="plugins-group-head">
                                    <h4 class="plugins-group-title">{labels.installed_title}</h4>
                                    <button
                                        class="plugin-check-updates"
                                        disabled=move || checking_updates.get()
                                            || installed_plugins.get().iter().all(|plugin| plugin.package.is_none())
                                        on:click=move |_| check_updates()
                                    >{move || if checking_updates.get() { labels.checking } else { labels.check_updates }}</button>
                                </div>
                                <Show when=move || !installed_plugins.get().is_empty() fallback=move || view! {
                                    <p class="plugins-empty">{labels.no_installed}</p>
                                }>
                                    <div class="plugins-grid">
                                        <For
                                            each=move || installed_plugins.get()
                                            key=|plugin| plugin.name.clone()
                                            children=move |plugin| {
                                                let name = plugin.name.clone();
                                                let state_name = plugin.name.clone();
                                                let toggle_name = plugin.name.clone();
                                                let remove_name = plugin.name.clone();
                                                let update_name = plugin.name.clone();
                                                let update_version = plugin.version.clone().unwrap_or_default();
                                                let version = plugin.version.clone().unwrap_or_default();
                                                let package = plugin.package.clone().unwrap_or_default();
                                                let version_label = if version.is_empty() {
                                                    labels.version_unknown.to_owned()
                                                } else if package.is_empty() {
                                                    format!("v{version}")
                                                } else {
                                                    format!("{package} v{version}")
                                                };
                                                let enabled = plugin.enabled;
                                                let state = move || {
                                                    let live = live_plugins.get().into_iter()
                                                        .find(|item| item.name == state_name);
                                                    match live {
                                                        Some(item) if item.running => language.plugin_running(
                                                            item.tools.len(),
                                                            item.generation,
                                                        ),
                                                        Some(item) => item.error
                                                            .clone()
                                                            .unwrap_or_else(|| labels.stopped.to_owned()),
                                                        None => labels.not_running.to_owned(),
                                                    }
                                                };
                                                view! {
                                                    <article class="plugin-card plugin-installed" data-plugin=name.clone()>
                                                        <div class="plugin-card-head">
                                                            <div class="plugin-art"><Icon name="plugins" /></div>
                                                            <div class="plugin-card-copy">
                                                                <h4>{name.clone()}</h4>
                                                                <p class="plugin-version" data-version=version.clone()>{version_label}</p>
                                                                <p>{state}</p>
                                                            </div>
                                                            <button
                                                                class="switch"
                                                                class:on=enabled
                                                                role="switch"
                                                                aria-checked=enabled.to_string()
                                                                title=if enabled { labels.disable_plugin } else { labels.enable_plugin }
                                                                on:click=move |_| plugin_action(
                                                                    "/v1/plugins/toggle",
                                                                    serde_json::json!({"name": toggle_name.clone(), "enabled": !enabled}),
                                                                )
                                                            ><span class="switch-knob"></span></button>
                                                        </div>
                                                        <div class="plugin-card-actions">
                                                            {move || {
                                                                let installed = update_version.clone();
                                                                match update_state(&installed, plugin_updates.get().get(&update_name)) {
                                                                    UpdateState::Available(latest) => {
                                                                        let target = update_name.clone();
                                                                        view! {
                                                                            <button
                                                                                class="primary"
                                                                                on:click=move |_| update_plugin(target.clone())
                                                                            >{language.plugin_update_to(&latest)}</button>
                                                                        }.into_any()
                                                                    }
                                                                    UpdateState::Current => view! {
                                                                        <span class="plugin-update-note">{labels.up_to_date}</span>
                                                                    }.into_any(),
                                                                    UpdateState::Failed => view! {
                                                                        <span class="plugin-update-note error">{labels.update_check_failed}</span>
                                                                    }.into_any(),
                                                                    UpdateState::Unknown => ().into_any(),
                                                                }
                                                            }}
                                                            <button on:click=move |_| plugin_action(
                                                                "/v1/plugins/remove",
                                                                serde_json::json!({"name": remove_name.clone()}),
                                                            )>{labels.remove}</button>
                                                        </div>
                                                    </article>
                                                }
                                            }
                                        />
                                    </div>
                                </Show>
                            </div>
                        })}
                        {move || (plugins_tab.get() == "builtin").then(move || view! {
                            <div class="plugins-group">
                                <h4 class="plugins-group-title">{labels.client_panels}</h4>
                                <Show when=move || !clients.get().is_empty() fallback=move || view! {
                                    <p class="plugins-empty">{labels.no_client_panels}</p>
                                }>
                                    <div class="plugins-grid">
                                        <For
                                            each=move || clients.get()
                                            key=|client| client.name.clone()
                                            children=move |client| {
                                                let open_client = client.clone();
                                                let reload_name = client.name.clone();
                                                let package = client.package.clone().unwrap_or_default();
                                                let bundle = client.bundle.clone();
                                                view! {
                                                    <article class="plugin-card">
                                                        <div class="plugin-card-head">
                                                            <div class="plugin-art"><Icon name="plugins" /></div>
                                                            <div class="plugin-card-copy">
                                                                <h4>{client.name.clone()}</h4>
                                                                <p>{format!("{package} · {bundle}")}</p>
                                                            </div>
                                                        </div>
                                                        <div class="plugin-card-actions">
                                                            <button class="primary" on:click=move |_| open_panel(open_client.clone())>{labels.open}</button>
                                                            <button on:click=move |_| reload_plugin(reload_name.clone())>{labels.reload}</button>
                                                        </div>
                                                    </article>
                                                }
                                            }
                                        />
                                    </div>
                                </Show>
                                <h4 class="plugins-group-title">{labels.agent_tools}</h4>
                                <div class="plugin-tool-list">
                                    <For
                                        each=move || tools.get()
                                        key=|tool| tool.name.clone()
                                        children=move |tool| view! {
                                            <div class="plugin-tool-row">
                                                <strong>{tool.name}</strong>
                                                <span>{tool.description}</span>
                                            </div>
                                        }
                                    />
                                </div>
                            </div>
                        })}
                        <SlotRegion region="plugins.detail" />
                    </div>
                </dialog>
            }
        })
    }
}
