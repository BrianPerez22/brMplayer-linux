#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod bridge;
mod core_daemon;
mod palette;

use crate::core_daemon::ManagedCore;
use std::sync::Arc;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{Manager, WebviewUrl, WebviewWindowBuilder, WindowEvent};

/// Inyecta `window.__BRM_PLATFORM__` en la UI idéntica de `brMplayer-web`
/// para activar el perfil exclusivo local de Arch Linux sin duplicar componentes.
const PLATFORM_BOOTSTRAP_JS: &str = r#"
(function () {
  const invoke = () => window.__TAURI__ && window.__TAURI__.core && window.__TAURI__.core.invoke;
  window.__BRM_PLATFORM__ = {
    profile: 'desktop-local',
    apiBase: 'http://127.0.0.1:3010/api/v1',
    async pickFolder() {
      const fn = invoke();
      return fn ? await fn('pick_folder') : null;
    },
    notify(title, body) {
      const fn = invoke();
      if (fn) fn('send_notification', { title: String(title || ''), body: String(body || '') }).catch(() => {});
    },
    async getSystemPalette() {
      const fn = invoke();
      return fn ? await fn('get_system_palette') : null;
    },
    syncNowPlaying(meta) {
      const fn = invoke();
      if (fn && meta) {
        fn('sync_now_playing', {
          meta: {
            title: String(meta.title || ''),
            artist: String(meta.artist || ''),
            playing: Boolean(meta.playing),
          },
        }).catch(() => {});
      }
    },
  };
})();
"#;

fn main() {
    let core = Arc::new(ManagedCore::new());
    core.ensure_started();
    let core_exit = core.clone();

    let app = tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            bridge::pick_folder,
            bridge::send_notification,
            bridge::get_system_palette,
            bridge::sync_now_playing,
        ])
        .setup(move |app| {
            // Ventana principal (carga exactamente el export estático de brMplayer-web)
            let win = WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
                .title("brMplayer")
                .inner_size(1280.0, 820.0)
                .min_inner_size(360.0, 560.0)
                .initialization_script(PLATFORM_BOOTSTRAP_JS)
                .build()?;

            // Cerrar la ventana la oculta al tray para que el audio siga sonando
            let win_hide = win.clone();
            win.on_window_event(move |event| {
                if let WindowEvent::CloseRequested { api, .. } = event {
                    api.prevent_close();
                    let _ = win_hide.hide();
                }
            });

            // System Tray nativo (libayatana-appindicator)
            let show_item = MenuItem::with_id(app, "show", "Mostrar brMplayer", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "Salir", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show_item, &quit_item])?;

            let mut tray_builder = TrayIconBuilder::with_id("main-tray")
                .tooltip("brMplayer")
                .menu(&menu)
                .on_menu_event(move |app, event| match event.id.as_ref() {
                    "show" => {
                        if let Some(w) = app.get_webview_window("main") {
                            let _ = w.show();
                            let _ = w.set_focus();
                        }
                    }
                    "quit" => {
                        core_exit.stop_if_owned();
                        app.exit(0);
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        if let Some(w) = tray.app_handle().get_webview_window("main") {
                            if w.is_visible().unwrap_or(false) {
                                let _ = w.hide();
                            } else {
                                let _ = w.show();
                                let _ = w.set_focus();
                            }
                        }
                    }
                });

            if let Some(icon) = app.default_window_icon() {
                tray_builder = tray_builder.icon(icon.clone());
            }
            tray_builder.build(app)?;

            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("Error iniciando brMplayer-linux");

    app.run(move |_app, event| {
        if let tauri::RunEvent::Exit = event {
            core.stop_if_owned();
        }
    });
}
