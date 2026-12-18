//! Sidebar session list.
//!
//! Renders the filtered sessions grouped by day, each row carrying the
//! `sidebar.session.action` seat. Moved out of the shell view tree; the markup,
//! classes and the slot occurrence are unchanged.

use dshr_i18n::Lang;
use leptos::prelude::*;

use crate::ui::api::SessionSummary;
use crate::ui::icons::Icon;
use crate::ui::layout::session_day;
use crate::ui::slots::SlotRegion;

/// One row of the project-grouped session list.
#[derive(Clone)]
enum SessionListRow {
    Project { path: String, name: String },
    Day { project: String, day: String },
    Session(SessionSummary),
}

fn project_name(path: &str, language: Lang) -> String {
    if path.is_empty() {
        return language.shell_labels().no_project.to_owned();
    }
    path.rsplit('/')
        .find(|part| !part.is_empty())
        .unwrap_or(path)
        .to_owned()
}

/// Sessions grouped under their project folder, then by day.
#[allow(clippy::needless_pass_by_value, clippy::too_many_arguments)]
pub(crate) fn session_list(
    visible: Memo<Vec<SessionSummary>>,
    sessions: RwSignal<Vec<SessionSummary>>,
    current: RwSignal<Option<String>>,
    wide: Memo<bool>,
    open: impl Fn(String) + Copy + Send + Sync + 'static,
    rename: impl Fn(String, String) + Copy + Send + Sync + 'static,
    delete: impl Fn(String) + Copy + Send + Sync + 'static,
    lang: RwSignal<Lang>,
) -> impl IntoView {
    let _ = sessions;
    view! {
        <For
                    each=move || {
                        let language = lang.get();
                        let mut projects: Vec<(String, Vec<SessionSummary>)> = Vec::new();
                        for session in visible.get() {
                            let path = session.cwd.clone();
                            if let Some((_, list)) = projects.iter_mut().find(|(p, _)| *p == path) {
                                list.push(session);
                            } else {
                                projects.push((path, vec![session]));
                            }
                        }
                        let mut rows = Vec::new();
                        for (path, list) in projects {
                            let name = project_name(&path, language);
                            rows.push(SessionListRow::Project { path: path.clone(), name });
                            let mut previous = String::new();
                            for session in list {
                                let day = session_day(
                                    &session.created_at,
                                    language.shell_labels().date_older,
                                );
                                if day != previous {
                                    rows.push(SessionListRow::Day {
                                        project: path.clone(),
                                        day: day.clone(),
                                    });
                                    previous = day;
                                }
                                rows.push(SessionListRow::Session(session));
                            }
                        }
                        rows
                    }
                    key=|row| match row {
                        SessionListRow::Project { path, .. } => format!("project:{path}"),
                        SessionListRow::Day { project, day } => format!("day:{project}:{day}"),
                        SessionListRow::Session(session) => format!(
                            "session:{}:{}:{}",
                            session.id,
                            session.title.as_deref().unwrap_or_default(),
                            session.turns
                        ),
                    }
                    children=move |row| match row {
                        SessionListRow::Project { path, name } => {
                            let project_path = path.clone();
                            view! {
                                <div class="project-head" title=path.clone()>
                                    <Icon name="folder" />
                                    <span class="project-name">{move || {
                                        let language = lang.get();
                                        if project_path.is_empty() {
                                            language.shell_labels().no_project.to_owned()
                                        } else {
                                            name.clone()
                                        }
                                    }}</span>
                                    <span class="project-path">{path.clone()}</span>
                                </div>
                            }.into_any()
                        }
                        SessionListRow::Day { project, day } => {
                            let _ = project;
                            view! { <div class="session-group">{day}</div> }.into_any()
                        }
                        SessionListRow::Session(session) => {
                            let id = session.id.clone();
                            let occurrence = session.id.clone();
                            let title = session
                                .title
                                .clone()
                                .filter(|title| !title.trim().is_empty())
                                .unwrap_or_else(|| session.id[..session.id.len().min(8)].to_owned());
                            let meta_model = session.model.clone();
                            let meta_turns = session.turns;
                            let rename_id = id.clone();
                            let rename_title = title.clone();
                            let delete_id = id.clone();
                            let active = current.get().as_deref() == Some(session.id.as_str());
                            let context = serde_json::json!({ "session": session.id }).to_string();
                            view! {
                                <div class="session-row">
                                    <button
                                        class="session"
                                        class:active=active
                                        on:click=move |_| open(id.clone())
                                    >
                                        <span class="session-title">{title}</span>
                                        <span class="session-meta">{move || lang.get().session_meta(&meta_model, meta_turns)}</span>
                                    </button>
                                    <button
                                        class="session-rename"
                                        title=move || lang.get().shell_labels().rename_session
                                        on:click=move |_| rename(rename_id.clone(), rename_title.clone())
                                    ><Icon name="edit" /></button>
                                    <button
                                        class="session-delete"
                                        title=move || lang.get().shell_labels().delete_session
                                        on:click=move |_| delete(delete_id.clone())
                                    ><Icon name="trash" /></button>
                                    {move || {
                                        let owner = if wide.get() {
                                            "{\"wide\":true}"
                                        } else {
                                            "{\"wide\":false}"
                                        };
                                        view! {
                                            <SlotRegion
                                                region="sidebar.session.action"
                                                occurrence=occurrence.clone()
                                                context=context.clone()
                                                owner_props=owner.to_string()
                                            />
                                        }
                                    }}
                                </div>
                            }.into_any()
                        }
                    }
                />
    }
}

/// Sidebar header, the new-session button and the session search box.
///
/// The actions arrive as `Copy` closures (they only capture signals), so the
/// caller keeps using them after this call.
#[allow(clippy::needless_pass_by_value)]
pub(crate) fn sidebar_head(
    query: RwSignal<String>,
    toggle: impl Fn() + Copy + Send + Sync + 'static,
    open_settings: impl Fn() + Copy + Send + Sync + 'static,
    toggle_theme: impl Fn() + Copy + Send + Sync + 'static,
    new_session: impl Fn() + Copy + Send + Sync + 'static,
    lang: RwSignal<Lang>,
) -> impl IntoView {
    view! {
                <header class="sidebar-head">
                    <SlotRegion region="shell.leading" />
                    <button
                        class="sidebar-toggle"
                        title=move || lang.get().shell_labels().toggle_sidebar
                        on:click=move |_| toggle()
                    ><Icon name="chevron-left" /></button>
                    <strong class="brand">"dshr"</strong>
                    <span class="spacer"></span>
                    <button on:click=move |_| open_settings()><Icon name="settings" /><span>{move || lang.get().shell_labels().settings}</span></button>
                    <button on:click=move |_| toggle_theme()><Icon name="moon" /><span>{move || lang.get().shell_labels().theme}</span></button>
                </header>
                <button
                    class="sidebar-new"
                    on:click=move |_| new_session()
                ><Icon name="plus" /><span>{move || lang.get().shell_labels().new_session}</span></button>
                <label class="sidebar-search">
                    <Icon name="search" />
                    <input
                        type="search"
                        placeholder=move || lang.get().shell_labels().search_sessions
                        aria-label=move || lang.get().shell_labels().search_sessions
                        prop:value=move || query.get()
                        on:input=move |event| query.set(event_target_value(&event))
                    />
                    {move || (!query.get().is_empty()).then(|| view! {
                        <button
                            type="button"
                            class="sidebar-search-clear"
                            title=move || lang.get().shell_labels().clear_search
                            on:click=move |_| query.set(String::new())
                        ><Icon name="x" /></button>
                    })}
                </label>
    }
}

/// Sidebar footer: the Plugins button, the export link, the status line and the
/// resize handle. The drawer toggle and the `</aside>` stay with the shell.
#[allow(clippy::too_many_arguments)]
pub(crate) fn sidebar_tail(
    current: RwSignal<Option<String>>,
    token: RwSignal<String>,
    status: RwSignal<String>,
    version: RwSignal<String>,
    sidebar_width: RwSignal<i32>,
    resize_start_x: RwSignal<i32>,
    resize_start_width: RwSignal<i32>,
    resizing: RwSignal<bool>,
    workspace: RwSignal<String>,
    recent_workspaces: RwSignal<Vec<String>>,
    choose_workspace: impl Fn() + Copy + Send + Sync + 'static,
    select_workspace: impl Fn(String) + Copy + Send + Sync + 'static,
    open_plugins: impl Fn() + Copy + Send + Sync + 'static,
    lang: RwSignal<Lang>,
) -> impl IntoView {
    let resizing_sidebar = resizing;
    view! {
                <SlotRegion region="sidebar.footer" />
                <div class="sidebar-workspaces">
                    <div class="sidebar-workspaces-head">
                        <span>{move || lang.get().shell_labels().workspaces}</span>
                        <button
                            title=move || lang.get().shell_labels().add_project_folder
                            on:click=move |_| choose_workspace()
                        ><Icon name="plus" /></button>
                    </div>
                    <For
                        each=move || recent_workspaces.get()
                        key=|path| path.clone()
                        children=move |path| {
                            let label = path
                                .rsplit('/')
                                .find(|part| !part.is_empty())
                                .unwrap_or("/")
                                .to_owned();
                            let target = path.clone();
                            let active_path = path.clone();
                            view! {
                                <button
                                    class="workspace-row"
                                    class:active=move || workspace.get() == active_path
                                    title=path
                                    on:click=move |_| select_workspace(target.clone())
                                >
                                    <Icon name="folder" />
                                    <span class="workspace-name">{label}</span>
                                </button>
                            }
                        }
                    />
                </div>
                <div class="sidebar-actions">
                    <button on:click=move |_| open_plugins()><Icon name="plugins" /><span>{move || lang.get().shell_labels().plugins}</span></button>
                    {move || current.get().map(|id| {
                        let href = format!(
                            "/v1/sessions/{id}/export?token={}",
                            token.get()
                        );
                        view! {
                            <a
                                class="sidebar-export"
                                href=href
                                download=format!("{id}.md")
                                title=move || lang.get().shell_labels().export_markdown_title
                            ><Icon name="download" /><span>{move || lang.get().shell_labels().export}</span></a>
                        }
                    })}
                </div>
                <div class="sidebar-status">
                    <span id="status">{move || status.get()}</span>
                    <span id="version">{move || version.get()}</span>
                    <button
                        class="sidebar-folder"
                        title=move || lang.get().shell_labels().open_project_folder
                        on:click=move |_| choose_workspace()
                    ><Icon name="folder" /></button>
                </div>
                <div
                    class="sidebar-resize"
                    title=move || lang.get().shell_labels().resize_sidebar
                    on:pointerdown=move |event: web_sys::PointerEvent| {
                        event.prevent_default();
                        resize_start_x.set(event.client_x());
                        resize_start_width.set(sidebar_width.get_untracked());
                        resizing_sidebar.set(true);
                    }
                ></div>
    }
}
