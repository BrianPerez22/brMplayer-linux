use crate::palette::{read_system_palette, SystemPalette};
use notify_rust::Notification;
use serde::Deserialize;
use tauri::AppHandle;

#[tauri::command]
pub fn pick_folder() -> Option<String> {
    rfd::FileDialog::new()
        .set_title("Seleccionar carpeta de música")
        .pick_folder()
        .map(|p| p.to_string_lossy().to_string())
}

#[tauri::command]
pub fn send_notification(title: String, body: String) {
    let _ = Notification::new()
        .summary(&title)
        .body(&body)
        .appname("brMplayer")
        .show();
}

#[tauri::command]
pub fn get_system_palette() -> Option<SystemPalette> {
    read_system_palette()
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NowPlayingMeta {
    pub title: String,
    pub artist: String,
    pub playing: bool,
}

#[tauri::command]
pub fn sync_now_playing(app: AppHandle, meta: NowPlayingMeta) {
    let icon_state = if meta.playing { "▶" } else { "❚❚" };
    let tip = format!("{} {} — {}", icon_state, meta.title, meta.artist);
    if let Some(tray) = app.tray_by_id("main-tray") {
        let _ = tray.set_tooltip(Some(&tip));
    }
}
