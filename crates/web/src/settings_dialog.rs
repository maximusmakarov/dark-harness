//! Settings dialog of the shell: connection, account, models hints and plugin
//! preferences. Extracted from the App view; state and actions arrive as props.

use leptos::prelude::*;

use crate::models::ModelsSettings;
use crate::quality_settings::QualitySettings;
use crate::shell::invoke_desktop;
use crate::ui::api::*;
use crate::ui::icons::Icon;
use crate::ui::modes::{PRESET_OPTIONS, or_dash, preset_icon};
use crate::ui::plugin_settings::PluginSettings;
use crate::ui::slots::SlotRegion;

use serde_json::Value;

#[component]
pub(crate) fn SettingsDialog(
    account: RwSignal<AccountInfo>,
    default_preset: RwSignal<String>,
    desktop_update: RwSignal<DesktopUpdateResponse>,
    enter_to_send: RwSignal<bool>,
    installed_plugins: RwSignal<Vec<InstalledPlugin>>,
    lang: RwSignal<dshr_i18n::Lang>,
    plugins_open: RwSignal<bool>,
    server_access: RwSignal<String>,
    settings_brave: RwSignal<String>,
    settings_language: RwSignal<String>,
    settings_open: RwSignal<bool>,
    settings_search: RwSignal<String>,
    settings_server: RwSignal<String>,
    settings_tab: RwSignal<String>,
    settings_ui_status: RwSignal<String>,
    status: RwSignal<String>,
    theme: RwSignal<String>,
    token: RwSignal<String>,
    apply_theme: Callback<String>,
    broadcast_host_state: Callback<()>,
    load_account: Callback<()>,
    load_desktop_update: Callback<()>,
    load_search: Callback<()>,
    load_server: Callback<()>,
    load_ui_config: Callback<()>,
    plugin_action: Callback<(&'static str, Value)>,
    save_credential_onboarding: Callback<bool>,
    save_default_preset: Callback<String>,
    save_enter_to_send: Callback<bool>,
    save_language: Callback<String>,
    save_search: Callback<()>,
) -> impl IntoView {
    let apply_theme = move |value: String| apply_theme.run(value);
    let broadcast_host_state = move || broadcast_host_state.run(());
    let load_account = move || load_account.run(());
    let load_desktop_update = move || load_desktop_update.run(());
    let load_search = move || load_search.run(());
    let load_server = move || load_server.run(());
    let load_ui_config = move || load_ui_config.run(());
    let plugin_action = move |path: &'static str, body: Value| plugin_action.run((path, body));
    let save_credential_onboarding = move |enabled: bool| save_credential_onboarding.run(enabled);
    let save_default_preset = move |value: String| save_default_preset.run(value);
    let save_enter_to_send = move |enabled: bool| save_enter_to_send.run(enabled);
    let save_language = move |language: String| save_language.run(language);
    let save_search = move || save_search.run(());

    // The Connection tab is the default section when Settings opens; load the
    // server summary whenever it becomes visible instead of waiting for a
    // second click on the tab.
    Effect::new(move |_| {
        if settings_open.get() && settings_tab.get() == "connection" {
            load_server();
        }
    });

    move || {
        settings_open.get().then(|| {
            let language = lang.get();
            let labels = language.settings_labels();
            view! {
            <div class="modal-mask" on:click=move |_| settings_open.set(false)></div>
            <dialog open class="settings-dialog" aria-modal="true">
                <SlotRegion region="settings.icon" />
                <h3>{labels.title}</h3>
                <button
                    class="settings-close"
                    title=labels.close_title
                    on:click=move |_| settings_open.set(false)
                ><Icon name="x" /><span>{labels.close}</span></button>
                <div class="settings">
                    <nav class="settings-nav">
                        <button
                            data-settings-tab="account"
                            class:active=move || settings_tab.get() == "account"
                            on:click=move |_| { settings_tab.set("account".into()); load_account(); }
                        ><Icon name="user" /><span>{labels.tab_account}</span></button>
                        <button
                            data-settings-tab="general"
                            class:active=move || settings_tab.get() == "general"
                            on:click=move |_| {
                                settings_tab.set("general".into());
                                load_ui_config();
                                load_desktop_update();
                            }
                        ><Icon name="sun" /><span>{labels.tab_general}</span></button>
                        <button
                            data-settings-tab="presets"
                            class:active=move || settings_tab.get() == "presets"
                            on:click=move |_| { settings_tab.set("presets".into()); load_ui_config(); }
                        ><Icon name="network" /><span>{labels.tab_presets}</span></button>
                        <button
                            data-settings-tab="connection"
                            class:active=move || settings_tab.get() == "connection"
                            on:click=move |_| { settings_tab.set("connection".into()); load_server(); }
                        ><Icon name="link" /><span>{labels.tab_connection}</span></button>
                        <button
                            data-settings-tab="quality"
                            class:active=move || settings_tab.get() == "quality"
                            on:click=move |_| settings_tab.set("quality".into())
                        ><Icon name="shield" /><span>{labels.tab_quality}</span></button>
                        <button
                            data-settings-tab="models"
                            class:active=move || settings_tab.get() == "models"
                            on:click=move |_| settings_tab.set("models".into())
                        ><Icon name="data" /><span>{labels.tab_models}</span></button>
                        <button
                            data-settings-tab="search"
                            class:active=move || settings_tab.get() == "search"
                            on:click=move |_| { settings_tab.set("search".into()); load_search(); }
                        ><Icon name="search" /><span>{labels.tab_search}</span></button>
                        <button
                            data-settings-tab="plugins"
                            class:active=move || settings_tab.get() == "plugins"
                            on:click=move |_| settings_tab.set("plugins".into())
                        ><Icon name="plugins" /><span>{labels.tab_plugins}</span></button>

                    </nav>
                    <div class="settings-body">
                        {move || (settings_tab.get() == "account").then(|| view! {
                            <div class="settings-section">
                                <h4>{labels.tab_account}</h4>
                                <p class="tool">{labels.account_intro}</p>
                                <dl class="account-grid">
                                    <div>
                                        <dt>{labels.version}</dt>
                                        <dd>{move || or_dash(&account.get().version)}</dd>
                                    </div>
                                    <div>
                                        <dt>{labels.profile}</dt>
                                        <dd>{move || or_dash(&account.get().profile)}</dd>
                                    </div>
                                    <div>
                                        <dt>{labels.home}</dt>
                                        <dd><code>{move || or_dash(&account.get().home)}</code></dd>
                                    </div>
                                    <div>
                                        <dt>{labels.workspace}</dt>
                                        <dd><code>{move || or_dash(&account.get().workspace)}</code></dd>
                                    </div>
                                    <div>
                                        <dt>{labels.permission}</dt>
                                        <dd>{move || language.access_label(&server_access.get())}</dd>
                                    </div>
                                    <div>
                                        <dt>{labels.license}</dt>
                                        <dd>{move || or_dash(&account.get().license)}</dd>
                                    </div>
                                    <div>
                                        <dt>{labels.desktop_shell}</dt>
                                        <dd>{move || if account.get().desktop { labels.yes } else { labels.no }}</dd>
                                    </div>
                                </dl>
                                <p class="tool">{labels.account_note}</p>
                                <div class="row">
                                    <button on:click=move |_| load_account()>{labels.refresh}</button>
                                    <button on:click=move |_| settings_tab.set("models".into())>{labels.open_models}</button>
                                    <button on:click=move |_| { settings_tab.set("connection".into()); load_server(); }>{labels.open_connection}</button>
                                </div>
                            </div>
                        })}
                        {move || (settings_tab.get() == "connection").then(|| view! {
                            <div class="settings-section">
                                <h4>{labels.tab_connection}</h4>
                                <p class="tool">{labels.connection_intro}</p>
                                <div class="connection-card">
                                    <div class="connection-card-head">
                                        <span class="settings-field-label">{labels.server}</span>
                                        <button type="button" on:click=move |_| load_server()>{labels.refresh}</button>
                                    </div>
                                    <pre class="connection-summary">{move || settings_server.get()}</pre>
                                </div>
                                <div class="connection-card">
                                    <div class="connection-card-head">
                                        <span class="settings-field-label">{labels.project_folder}</span>
                                        <div class="connection-actions">
                                            {move || account.get().desktop.then(|| view! {
                                                <button
                                                    type="button"
                                                    on:click=move |_| {
                                                        if !invoke_desktop("choose_project_folder") {
                                                            status.set(labels.tray_hint.into());
                                                        }
                                                    }
                                                >{labels.choose_folder}</button>
                                            })}
                                            <button type="button" on:click=move |_| load_account()>{labels.refresh}</button>
                                        </div>
                                    </div>
                                    <code class="connection-path">{move || or_dash(&account.get().workspace)}</code>
                                    <p class="tool">{labels.project_folder_note}</p>
                                </div>
                                <div class="connection-card">
                                    <div class="connection-card-head">
                                        <span class="settings-field-label">{labels.credentials_title}</span>
                                    </div>
                                    <p class="tool">{labels.credentials_note}</p>
                                </div>
                            </div>
                        })}
                        {move || (settings_tab.get() == "general").then(|| view! {
                            <div class="settings-section">
                                <h4>{labels.tab_general}</h4>
                                <p class="tool">{labels.general_intro}</p>
                                <div class="settings-field">
                                    <span class="settings-field-label">{labels.theme}</span>
                                    <div class="row">
                                        <button
                                            class:active=move || theme.get() == "dark"
                                            on:click=move |_| {
                                                theme.set("dark".into());
                                                apply_theme("dark".into());
                                                broadcast_host_state();
                                            }
                                        >{labels.theme_dark}</button>
                                        <button
                                            class:active=move || theme.get() == "light"
                                            on:click=move |_| {
                                                theme.set("light".into());
                                                apply_theme("light".into());
                                                broadcast_host_state();
                                            }
                                        >{labels.theme_light}</button>
                                    </div>
                                </div>
                                <div class="settings-field">
                                    <label class="settings-field-label" for="settings-language">{labels.language}</label>
                                    <select
                                        id="settings-language"
                                        prop:value=move || {
                                            let value = settings_language.get();
                                            if value.is_empty() {
                                                lang.get().code().to_owned()
                                            } else {
                                                value
                                            }
                                        }
                                        on:change=move |event| save_language(event_target_value(&event))
                                    >
                                        <option value="en">"English"</option>
                                        <option value="ru">"Русский"</option>
                                    </select>
                                    <span class="tool">{move || settings_ui_status.get()}</span>
                                </div>
                                <div class="settings-field">
                                    <span class="settings-field-label">{labels.credential_onboarding}</span>
                                    <button
                                        type="button"
                                        class="switch"
                                        class:on=move || account.get().credential_onboarding
                                        role="switch"
                                        aria-checked=move || account.get().credential_onboarding.to_string()
                                        title=labels.onboarding_title
                                        on:click=move |_| save_credential_onboarding(!account.get_untracked().credential_onboarding)
                                    ><span class="switch-knob"></span></button>
                                    <span class="tool">{labels.onboarding_note}</span>
                                </div>
                                {move || {
                                    let update = desktop_update.get();
                                    if !update.available {
                                        return None;
                                    }
                                    let status = update.status.clone().unwrap_or_default();
                                    let phase = status["phase"].as_str().unwrap_or("unknown");
                                    let version = status["version"].as_str().unwrap_or_default();
                                    let error = status["errorKind"].as_str().unwrap_or_default();
                                    let detail = status["detail"].as_str().unwrap_or_default();
                                    let mut line = format!("{} · {phase}", update.channel);
                                    if !version.is_empty() {
                                        line.push_str(&format!(" · {version}"));
                                    }
                                    if !error.is_empty() {
                                        line.push_str(&format!(" · {error}"));
                                    }
                                    if !detail.is_empty() {
                                        line.push_str(&format!(" — {detail}"));
                                    }
                                    Some(view! {
                                        <div class="settings-field" data-desktop-update>
                                            <span class="settings-field-label">{labels.desktop_update}</span>
                                            <span class="tool">{line}</span>
                                        </div>
                                    })
                                }}
                                <div class="settings-field">
                                    <span class="settings-field-label">{labels.enter}</span>
                                    <button
                                        type="button"
                                        class="switch"
                                        class:on=move || enter_to_send.get()
                                        role="switch"
                                        aria-checked=move || enter_to_send.get().to_string()
                                        data-setting="enter-to-send"
                                        title=labels.enter_title
                                        on:click=move |_| save_enter_to_send(!enter_to_send.get_untracked())
                                    ><span class="switch-knob"></span></button>
                                    <span class="tool">{labels.enter_note}</span>
                                </div>
                            </div>
                        })}
                        {move || (settings_tab.get() == "presets").then(|| view! {
                            <div class="settings-section">
                                <h4>{labels.tab_presets}</h4>
                                <p class="tool">{labels.presets_intro}</p>
                                <p class="tool">
                                    {move || language.settings_preset_default(&default_preset.get())}
                                </p>
                                <div class="preset-grid">
                                    {PRESET_OPTIONS.into_iter().map(|option| {
                                        let key = option.key;
                                        let is_default = move || default_preset.get() == key;
                                        let mode = match key {
                                            "coding" => labels.uses_access,
                                            _ => language.access_label("read_only"),
                                        };
                                        view! {
                                            <article
                                                class="preset-card"
                                                class:active=is_default
                                                data-preset=key
                                                role="button"
                                                tabindex="0"
                                                title=labels.set_default_title
                                                aria-pressed=move || is_default().to_string()
                                                on:click=move |_| {
                                                    if !is_default() {
                                                        save_default_preset(key.to_owned());
                                                    }
                                                }
                                                on:keydown=move |event: web_sys::KeyboardEvent| {
                                                    if event.key() == "Enter" || event.key() == " " {
                                                        event.prevent_default();
                                                        if !is_default() {
                                                            save_default_preset(key.to_owned());
                                                        }
                                                    }
                                                }
                                            >
                                                <div class="preset-card-head">
                                                    <span class="preset-card-icon"><Icon name=preset_icon(key) /></span>
                                                    <div class="preset-card-title">
                                                        <strong>{language.preset_label(key)}</strong>
                                                        <span class="preset-card-role">{language.preset_role(key)}</span>
                                                    </div>
                                                    {move || is_default().then(|| view! {
                                                        <span class="preset-card-badge">{labels.default_badge}</span>
                                                    })}
                                                </div>
                                                <p class="preset-card-desc">{language.preset_description(key)}</p>
                                                <div class="preset-card-foot">
                                                    <span class="preset-card-mode">{mode}</span>
                                                    <span class="preset-default-hint">
                                                        {move || if is_default() { labels.default_for_new_sessions } else { labels.set_as_default }}
                                                    </span>
                                                </div>
                                            </article>
                                        }
                                    }).collect_view()}
                                </div>
                                <p class="tool">{labels.presets_note}</p>
                                <p class="tool" role="status">{move || settings_ui_status.get()}</p>
                            </div>
                        })}
                        {move || (settings_tab.get() == "models").then(|| view! {
                            <ModelsSettings token=token lang=lang />
                        })}
                        {move || (settings_tab.get() == "quality").then(|| view! {
                            <QualitySettings token=token lang=lang />
                        })}
                        {move || (settings_tab.get() == "search").then(|| view! {
                            <div class="settings-section">
                                <h4>{labels.tab_search}</h4>
                                <div class="row">
                                    <label>{labels.brave_key}</label>
                                    <input
                                        placeholder=labels.brave_placeholder
                                        prop:value=move || settings_brave.get()
                                        on:input=move |event| settings_brave.set(event_target_value(&event))
                                    />
                                </div>
                                <p class="tool">{move || settings_search.get()}</p>
                                <div class="row">
                                    <button on:click=move |_| save_search()>{labels.save_key}</button>
                                    <button on:click=move |_| load_search()>{labels.refresh}</button>
                                </div>
                            </div>
                        })}

                        {move || (settings_tab.get() == "plugins").then(|| view! {
                            <div class="settings-section">
                                <h4>{labels.tab_plugins}</h4>
                                <p class="tool">{labels.plugins_intro}</p>
                                <div class="settings-plugin-list">
                                    <For
                                        each=move || installed_plugins.get()
                                        key=|plugin| plugin.name.clone()
                                        children=move |plugin| {
                                            let name = plugin.name.clone();
                                            let toggle_name = plugin.name.clone();
                                            let enabled = plugin.enabled;
                                            view! {
                                                <div class="settings-plugin-row">
                                                    <Icon name="plugins" />
                                                    <div class="settings-plugin-copy">
                                                        <strong>{name}</strong>
                                                        <span>{if enabled { labels.enabled } else { labels.disabled }}</span>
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
                                            }
                                        }
                                    />
                                </div>
                                <div class="row">
                                    <button on:click=move |_| { settings_open.set(false); plugins_open.set(true); }>{labels.open_plugins}</button>
                                </div>
                                <h4>{labels.plugin_settings_title}</h4>
                                <p class="tool">{labels.plugin_settings_intro}</p>
                                <PluginSettings token=token lang=lang />
                            </div>
                        })}
                        <SlotRegion
                            region="settings.section"
                            owner_props="{\"close\":{\"$callback\":\"settings.section.close\"}}".to_string()
                        />
                        <SlotRegion region="settings.action" />
                    </div>
                </div>
            </dialog>
            }
        })
    }
}
