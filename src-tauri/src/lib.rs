mod commands;
mod models;

use tauri::{Emitter, LogicalPosition, LogicalSize, Manager};
use tauri::menu::{MenuBuilder, MenuItemBuilder};
use tauri::tray::{TrayIconBuilder, TrayIconEvent, MouseButton, MouseButtonState};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut builder = tauri::Builder::default();

    #[cfg(desktop)]
    {
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                window.show().ok();
                window.set_focus().ok();
            }
        }));
    }

    builder
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_notification::init())
        .setup(|app| {
            // --- Logging ---
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }

            // --- System Tray ---
            let quit_item = MenuItemBuilder::with_id("quit", "退出 Commander").build(app)?;
            let show_item = MenuItemBuilder::with_id("show", "显示 Commander").build(app)?;
            let menu = MenuBuilder::new(app)
                .item(&show_item)
                .item(&quit_item)
                .build()?;

            let _tray = TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .menu(&menu)
                .tooltip("Commander — 秋招备战指挥官")
                .on_menu_event(move |app, event| {
                    match event.id().as_ref() {
                        "quit" => app.exit(0),
                        "show" => {
                            if let Some(window) = app.get_webview_window("main") {
                                window.show().ok();
                                window.set_focus().ok();
                            }
                        }
                        _ => {}
                    }
                })
                .on_tray_icon_event(|tray, event| {
                    // Double-click to show
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        let app = tray.app_handle();
                        if let Some(window) = app.get_webview_window("main") {
                            if window.is_visible().unwrap_or(false) {
                                window.hide().ok();
                            } else {
                                window.show().ok();
                                window.set_focus().ok();
                            }
                        }
                    }
                })
                .build(app)?;

            // --- Start collapsed: small window, only character visible ---
            if let Some(window) = app.get_webview_window("main") {
                window.set_size(LogicalSize::new(150.0, 160.0)).ok();

                if let Some(monitor) = window.available_monitors().ok().and_then(|m| m.into_iter().next()) {
                    let monitor_size = monitor.size().to_logical::<f64>(monitor.scale_factor());
                    let x = (monitor_size.width - 150.0) / 2.0;
                    window.set_position(LogicalPosition::new(x, 200.0)).ok();
                }

                window.show().ok();
            }

            // --- Start Beijing time scheduler ---
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                commands::scheduler::start_scheduler(handle).await.ok();
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::tasks::get_tasks,
            commands::tasks::add_task,
            commands::tasks::complete_task,
            commands::tasks::update_task_status,
            commands::tasks::delete_task,
            commands::tasks::get_overdue_tasks,
            commands::tasks::downgrade_overdue_tasks,
            commands::feishu::list_wiki_spaces,
            commands::feishu::list_wiki_nodes,
            commands::feishu::get_doc_content,
            commands::feishu::save_knowledge_map,
            commands::feishu::load_knowledge_map,
            commands::feishu::merge_knowledge_nodes,
            commands::knowledge::get_default_domains,
            commands::knowledge::get_beijing_time,
            commands::knowledge::get_today_date,
            commands::knowledge::get_beijing_weekday,
            commands::knowledge::load_config,
            commands::knowledge::save_config,
            commands::scheduler::start_scheduler,
            commands::scheduler::stop_scheduler,
            commands::scheduler::is_scheduler_running,
            commands::brain::chat_commander,
            commands::brain::set_deepseek_key,
            commands::brain::set_user_profile,
            commands::brain::set_persona,
            commands::brain::get_settings,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
