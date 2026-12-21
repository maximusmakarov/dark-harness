//! Desktop application bootstrap: CLI flags, the Tauri builder, windows, the
//! tray and the server lifecycle wiring. `main` only calls `run`.

use crate::*;

pub(crate) fn run() {
    let args: Vec<String> = std::env::args().collect();
    let folder = match folder_argument(&args) {
        Ok(folder) => folder,
        Err(error) => {
            eprintln!("dshr-desktop: {error}");
            std::process::exit(1);
        }
    };
    if args.iter().any(|argument| argument == "--check") {
        match check_server(folder.as_deref()) {
            Ok(url) => println!("desktop check ok: {url}"),
            Err(error) => {
                eprintln!("desktop check failed: {error}");
                std::process::exit(1);
            }
        }
        return;
    }
    if args
        .iter()
        .any(|argument| argument == "--export-diagnostics")
    {
        match export_diagnostics() {
            Ok(path) => println!("{}", path.display()),
            Err(error) => {
                eprintln!("diagnostics failed: {error}");
                std::process::exit(1);
            }
        }
        return;
    }

    let home = home_dir();
    // The home must exist before the lock; first-run detection stays here so a
    // lock file cannot make an empty home look initialized.
    let first_run = ensure_home(&home);
    migrate_provider_selection(&home);
    let _instance = match instance::InstanceLock::acquire_within(&home, Duration::from_secs(3)) {
        Ok(Some(lock)) => Some(lock),
        Ok(None) => {
            match instance::forward_launch(&home, folder.as_deref()) {
                Ok(true) => println!(
                    "dshr desktop is already running for {}; opening {} there",
                    home.display(),
                    folder
                        .as_deref()
                        .map(|path| path.display().to_string())
                        .unwrap_or_default()
                ),
                _ => println!("dshr desktop is already running for {}", home.display()),
            }
            return;
        }
        Err(error) => {
            eprintln!("dshr-desktop: single-instance lock unavailable: {error}");
            None
        }
    };

    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            recovery_action,
            save_settings_form,
            update_state,
            save_update_channel_form,
            unlock_nightly_channel,
            update_check,
            update_download,
            update_install,
            sign_in_deepseek,
            plugins_list,
            plugin_toggle,
            pick_project_folder,
            choose_project_folder,
            open_app_settings,
            cancel_sign_in
        ])
        .setup(move |app| {
            let home = home_dir();
            let profile = current_profile(&home);
            if let Err(error) = cli::write_shim(&home, &profile) {
                log_line(&home, &format!("cli launcher: {error}"));
            }
            let folder = folder.clone().or_else(|| load_desktop_folder(&home));
            let settings = load_server_settings(&home);
            let local_mode =
                settings.mode == "local" || std::env::args().any(|argument| argument == "--local");
            let (base_url, token, child) = if local_mode {
                // The embedded server starts even without a credential. Only
                // `desktop.env` is forwarded (when present); whether this is a
                // first run is the server's `needs_provider`, never a local
                // guess from env/desktop.env.
                let provider = match ensure_provider(&home) {
                    Ok(provider) => provider,
                    Err(error) => {
                        log_line(&home, &format!("desktop.env unreadable: {error}"));
                        None
                    }
                };
                let (port, token, child) =
                    match start_server(&home, &profile, folder.as_deref(), provider.as_ref()) {
                        Ok(started) => started,
                        Err(error) => {
                            show_recovery_window(app.handle(), &error)?;
                            return Ok(());
                        }
                    };
                save_last_good(&home, &profile);
                let base_url = format!("http://127.0.0.1:{port}");
                // The server owns the first-run decision (it sees
                // credentials.json and the login environment forwarded to the
                // child). The main window opens `/`, whose onboarding follows
                // the same `/v1/setup`; native Settings stays an alternative.
                match fetch_setup(&base_url, &token) {
                    Ok(setup) => {
                        let onboarding = first_run_onboarding(Some(&setup));
                        log_line(
                            &home,
                            &format!(
                                "server setup: needs_provider={} ready={} onboarding={}",
                                setup.needs_provider, setup.ready, onboarding
                            ),
                        );
                        if onboarding {
                            log_line(&home, "provider needed: onboarding is shown on /");
                        }
                    }
                    Err(error) => {
                        log_line(
                            &home,
                            &format!(
                                "server setup state unavailable: {error}; / decides onboarding"
                            ),
                        );
                    }
                }
                (base_url, token, Some(child))
            } else {
                // Attach mode (default): no child server, no provider setup —
                // the remote server owns both.
                let settings = if settings
                    .url
                    .as_deref()
                    .is_some_and(|url| !url.trim().is_empty())
                {
                    settings
                } else {
                    log_line(
                        &home,
                        "attach mode without a server URL: opening server settings",
                    );
                    show_settings(app.handle())?;
                    return Ok(());
                };
                let url = settings.url.clone().unwrap_or_default();
                if let Err(error) = attach_health(&url) {
                    log_line(&home, &format!("attach failed: {error}"));
                    show_recovery_window(app.handle(), &error)?;
                    return Ok(());
                }
                log_line(&home, &format!("attach to {}", server_base(&url)));
                (server_base(&url), settings.token.unwrap_or_default(), None)
            };
            if first_run {
                notify("dshr", tr("First run: home initialized"));
            }
            app.manage(DesktopState {
                server: Mutex::new(child),
                base_url: base_url.clone(),
                token: token.clone(),
            });

            #[allow(unused_mut)]
            let mut url = desktop_shell_url(&base_url, &token);
            let window_settings = load_window_settings(&home);
            #[cfg(not(target_os = "macos"))]
            if window_settings.mode == "extended" {
                url.push_str("&frame=custom");
            }
            let mut builder =
                WebviewWindowBuilder::new(app, "main", WebviewUrl::External(url.parse()?))
                    .title("Dark Harness")
                    .inner_size(1280.0, 860.0)
                    .min_inner_size(720.0, 480.0);
            #[cfg(not(target_os = "macos"))]
            if window_settings.mode == "extended" {
                builder = builder.decorations(false);
            }
            #[cfg(target_os = "macos")]
            {
                if window_settings.mode == "enhanced" {
                    builder = builder
                        .title_bar_style(tauri::TitleBarStyle::Overlay)
                        .hidden_title(true);
                } else if window_settings.mode == "extended" {
                    builder = builder
                        .title_bar_style(tauri::TitleBarStyle::Overlay)
                        .hidden_title(true)
                        .traffic_light_position(tauri::LogicalPosition::new(16.0, 18.0));
                }
                if window_settings.material {
                    builder = builder.transparent(true);
                }
            }
            // Windows GUI smoke (B3) and diagnostics can pass WebView2 flags
            // such as --remote-debugging-port through this env var. The base
            // wry args stay present because additional_browser_args replaces
            // the default list.
            #[cfg(target_os = "windows")]
            {
                if let Ok(extra) = std::env::var("DSHR_DESKTOP_WEBVIEW_ARGS") {
                    let extra = extra.trim();
                    if !extra.is_empty() {
                        builder = builder.additional_browser_args(&format!(
                            "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection {extra}"
                        ));
                    }
                }
            }
            let window = builder.build()?;
            let handle = app.handle().clone();
            window.on_window_event(move |event| {
                if let tauri::WindowEvent::DragDrop(tauri::DragDropEvent::Drop { paths, .. }) =
                    event
                    && let Some(path) = paths.iter().find(|path| path.is_dir())
                {
                    let home = home_dir();
                    if save_desktop_folder(&home, Some(path)).is_ok() {
                        stop_server(&handle);
                        handle.restart();
                    }
                }
            });
            #[cfg(target_os = "macos")]
            if window_settings.material {
                use window_vibrancy::{NSVisualEffectMaterial, apply_vibrancy};
                if let Err(error) =
                    apply_vibrancy(&window, NSVisualEffectMaterial::Sidebar, None, Some(16.0))
                {
                    eprintln!("vibrancy: {error}");
                }
            }

            tray::build_tray(app.handle(), &home, &profile)?;
            let _ = window;
            // Native surfaces follow `ui.language` (t12/FP-13): the tray is
            // rebuilt live when the config changes, while the system locale and
            // `DSHR_DESKTOP_LANG` remain overrides in `ui_lang()`. Windows that
            // are opened afterwards (Settings/recovery) use the new language.
            let language_handle = app.handle().clone();
            let language_home = home.clone();
            let language_profile = profile.clone();
            std::thread::spawn(move || {
                let mut current = i18n::ui_lang();
                loop {
                    std::thread::sleep(Duration::from_millis(1000));
                    let next = i18n::ui_lang();
                    if next == current {
                        continue;
                    }
                    current = next;
                    // NSStatusBar / Tauri tray operations must run on the main
                    // thread. Doing this from this worker (as this loop used
                    // to) trips BoardServices' main-run-loop assertion and
                    // aborts the app on macOS when the language changes back.
                    let refresh_handle = language_handle.clone();
                    let refresh_home = language_home.clone();
                    let refresh_profile = language_profile.clone();
                    let scheduled = language_handle.run_on_main_thread(move || {
                        refresh_handle.remove_tray_by_id("dshr");
                        if let Err(error) =
                            tray::build_tray(&refresh_handle, &refresh_home, &refresh_profile)
                        {
                            eprintln!("dshr-desktop: tray language refresh: {error}");
                        }
                    });
                    if let Err(error) = scheduled {
                        eprintln!("dshr-desktop: tray language refresh schedule: {error}");
                    }
                }
            });
            let pending_home = home.clone();
            let pending_handle = app.handle().clone();
            std::thread::spawn(move || {
                loop {
                    std::thread::sleep(Duration::from_millis(1500));
                    let Some(folder) = instance::take_pending_folder(&pending_home) else {
                        continue;
                    };
                    if save_desktop_folder(&pending_home, Some(&folder)).is_ok() {
                        stop_server(&pending_handle);
                        pending_handle.restart();
                    }
                }
            });
            let channel_home = home.clone();
            std::thread::spawn(move || {
                if let Ok(Some(release)) = check_for_updates(load_update_channel(&channel_home)) {
                    notify(
                        "dshr update available",
                        &update_available_notification(ui_lang(), &release.version),
                    );
                }
            });
            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .build(tauri::generate_context!())
        .unwrap_or_else(|error| {
            eprintln!("dshr-desktop: cannot build the app: {error}");
            std::process::exit(1);
        })
        .run(|app, event| {
            if let tauri::RunEvent::Exit = event {
                stop_server(app);
            }
        });
}
