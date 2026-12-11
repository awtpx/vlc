mod libvlc_sys;
mod persistence;
mod player;
mod video_host;

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State, WindowEvent};

use persistence::{
    detect_optical_and_removable_drives, parse_m3u_playlist, AppSettings, DriveInfo,
    PersistedState, PlaylistEntry,
};
use player::{ConvertRequest, PlayerSnapshot, VlcController};
use video_host::{hide_video_window, init_video_host, update_viewport, VideoViewport};

pub struct AppState {
    pub vlc: Arc<VlcController>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistPayload {
    pub items: Vec<PlaylistEntry>,
    pub current_index: Option<usize>,
    pub repeat_mode: String,
    pub shuffle: bool,
}

fn to_playlist_payload(tuple: (Vec<PlaylistEntry>, Option<usize>, String, bool)) -> PlaylistPayload {
    PlaylistPayload {
        items: tuple.0,
        current_index: tuple.1,
        repeat_mode: tuple.2,
        shuffle: tuple.3,
    }
}

#[tauri::command]
fn get_player_state(state: State<'_, AppState>) -> PlayerSnapshot {
    state.vlc.snapshot()
}

#[tauri::command]
fn open_media(
    state: State<'_, AppState>,
    path_or_url: String,
    title_hint: Option<String>,
    media_kind: Option<String>,
    start_time_ms: Option<i64>,
) -> Result<PlayerSnapshot, String> {
    state
        .vlc
        .open_media(path_or_url, title_hint, media_kind, start_time_ms)
}

#[tauri::command]
fn toggle_play_pause(state: State<'_, AppState>) -> Result<PlayerSnapshot, String> {
    state.vlc.toggle_play_pause()
}

#[tauri::command]
fn set_paused(state: State<'_, AppState>, paused: bool) -> Result<PlayerSnapshot, String> {
    state.vlc.set_paused(paused)
}

#[tauri::command]
fn stop_playback(state: State<'_, AppState>) -> Result<PlayerSnapshot, String> {
    hide_video_window();
    state.vlc.stop()
}

#[tauri::command]
fn seek_time(state: State<'_, AppState>, time_ms: i64) -> Result<PlayerSnapshot, String> {
    state.vlc.seek_time(time_ms)
}

#[tauri::command]
fn seek_relative(state: State<'_, AppState>, delta_ms: i64) -> Result<PlayerSnapshot, String> {
    state.vlc.seek_relative(delta_ms)
}

#[tauri::command]
fn seek_position(state: State<'_, AppState>, position: f32) -> Result<PlayerSnapshot, String> {
    state.vlc.seek_position(position)
}

#[tauri::command]
fn set_rate(state: State<'_, AppState>, rate: f32) -> Result<PlayerSnapshot, String> {
    state.vlc.set_rate(rate)
}

#[tauri::command]
fn set_volume(state: State<'_, AppState>, volume: i32) -> Result<PlayerSnapshot, String> {
    state.vlc.set_volume(volume)
}

#[tauri::command]
fn toggle_mute(state: State<'_, AppState>) -> Result<PlayerSnapshot, String> {
    state.vlc.toggle_mute()
}

#[tauri::command]
fn set_audio_track(state: State<'_, AppState>, track_id: i32) -> Result<PlayerSnapshot, String> {
    state.vlc.set_audio_track(track_id)
}

#[tauri::command]
fn set_video_track(state: State<'_, AppState>, track_id: i32) -> Result<PlayerSnapshot, String> {
    state.vlc.set_video_track(track_id)
}

#[tauri::command]
fn set_subtitle_track(state: State<'_, AppState>, track_id: i32) -> Result<PlayerSnapshot, String> {
    state.vlc.set_subtitle_track(track_id)
}

#[tauri::command]
fn add_subtitle_file(state: State<'_, AppState>, path: String) -> Result<PlayerSnapshot, String> {
    state.vlc.add_subtitle_file(path)
}

#[tauri::command]
fn set_audio_delay(state: State<'_, AppState>, delay_ms: i64) -> Result<PlayerSnapshot, String> {
    state.vlc.set_audio_delay_ms(delay_ms)
}

#[tauri::command]
fn set_subtitle_delay(state: State<'_, AppState>, delay_ms: i64) -> Result<PlayerSnapshot, String> {
    state.vlc.set_subtitle_delay_ms(delay_ms)
}

#[tauri::command]
fn set_aspect_ratio(state: State<'_, AppState>, aspect: String) -> Result<PlayerSnapshot, String> {
    state.vlc.set_aspect_ratio(aspect)
}

#[tauri::command]
fn set_audio_device(state: State<'_, AppState>, device_id: String) -> Result<PlayerSnapshot, String> {
    state.vlc.set_audio_device(device_id)
}

#[tauri::command]
fn set_chapter(state: State<'_, AppState>, chapter: i32) -> Result<PlayerSnapshot, String> {
    state.vlc.set_chapter(chapter)
}

#[tauri::command]
fn take_snapshot(state: State<'_, AppState>) -> Result<String, String> {
    state.vlc.take_snapshot(None)
}

#[tauri::command]
fn set_equalizer(
    state: State<'_, AppState>,
    enabled: bool,
    bands: [f32; 10],
) -> Result<PlayerSnapshot, String> {
    state.vlc.set_equalizer(enabled, bands)
}

#[tauri::command]
fn apply_equalizer_preset(
    state: State<'_, AppState>,
    preset_index: u32,
) -> Result<PlayerSnapshot, String> {
    state.vlc.apply_equalizer_preset(preset_index)
}

#[tauri::command]
fn set_video_viewport(
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    visible: bool,
    fullscreen: bool,
) {
    update_viewport(VideoViewport {
        x,
        y,
        width,
        height,
        visible,
        fullscreen,
    });
}

#[tauri::command]
fn get_persisted_state(state: State<'_, AppState>) -> PersistedState {
    state.vlc.get_persisted()
}

#[tauri::command]
fn remove_recent(state: State<'_, AppState>, id: String) -> PersistedState {
    state.vlc.remove_recent(&id)
}

#[tauri::command]
fn clear_recents(state: State<'_, AppState>) -> PersistedState {
    state.vlc.clear_recents()
}

#[tauri::command]
fn update_settings(state: State<'_, AppState>, settings: AppSettings) -> PersistedState {
    state.vlc.update_settings(settings)
}

#[tauri::command]
async fn fetch_m3u_playlist(
    state: State<'_, AppState>,
    source: String,
    replace: bool,
) -> Result<PersistedState, String> {
    let trimmed = source.trim().to_string();
    if trimmed.is_empty() {
        return Err("M3U URL or file path is empty".to_string());
    }

    let content = if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(12))
            .build()
            .map_err(|e| format!("HTTP client error: {e}"))?;
        let resp = client
            .get(&trimmed)
            .send()
            .await
            .map_err(|e| format!("Failed fetching M3U playlist: {e}"))?;
        if !resp.status().is_success() {
            return Err(format!("Playlist HTTP error: {}", resp.status()));
        }
        resp.text()
            .await
            .map_err(|e| format!("Failed reading playlist body: {e}"))?
    } else {
        std::fs::read_to_string(&trimmed).map_err(|e| format!("Failed reading M3U file: {e}"))?
    };

    let channels = parse_m3u_playlist(&content);
    if channels.is_empty() {
        return Err("No playable channels found in M3U playlist".to_string());
    }
    Ok(state.vlc.add_iptv_channels(channels, replace))
}

#[tauri::command]
fn detect_drives() -> Vec<DriveInfo> {
    detect_optical_and_removable_drives()
}

#[tauri::command]
fn get_playlist(state: State<'_, AppState>) -> PlaylistPayload {
    to_playlist_payload(state.vlc.get_playlist())
}

#[tauri::command]
fn add_to_playlist(state: State<'_, AppState>, paths: Vec<String>) -> PlaylistPayload {
    to_playlist_payload(state.vlc.add_to_playlist(paths))
}

#[tauri::command]
fn remove_from_playlist(state: State<'_, AppState>, id: String) -> PlaylistPayload {
    to_playlist_payload(state.vlc.remove_from_playlist(&id))
}

#[tauri::command]
fn set_repeat_mode(state: State<'_, AppState>, mode: String) -> String {
    state.vlc.set_repeat_mode(mode)
}

#[tauri::command]
fn next_track(state: State<'_, AppState>) -> Result<PlayerSnapshot, String> {
    state.vlc.next_track()
}

#[tauri::command]
fn prev_track(state: State<'_, AppState>) -> Result<PlayerSnapshot, String> {
    state.vlc.prev_track()
}

#[tauri::command]
fn start_convert(
    app: AppHandle,
    state: State<'_, AppState>,
    request: ConvertRequest,
) -> Result<(), String> {
    state.vlc.start_convert(app, request)
}

#[tauri::command]
fn cancel_convert(state: State<'_, AppState>) {
    state.vlc.cancel_convert();
}

#[tauri::command]
fn scan_folder_media(folder_path: String) -> Vec<String> {
    let media_exts = [
        "mp4", "mkv", "avi", "mov", "webm", "wmv", "flv", "m4v", "ts", "mts", "m2ts", "mpg",
        "mpeg", "vob", "ogv", "3gp", "mp3", "flac", "wav", "ogg", "opus", "aac", "m4a", "wma",
        "alac", "aiff",
    ];
    let mut files = Vec::new();
    if let Ok(entries) = std::fs::read_dir(Path::new(&folder_path)) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() {
                if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                    if media_exts.contains(&ext.to_ascii_lowercase().as_str()) {
                        files.push(path.to_string_lossy().into_owned());
                    }
                }
            }
        }
    }
    files.sort();
    files
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let vlc = Arc::new(VlcController::new());
    let vlc_for_setup = vlc.clone();
    let vlc_for_exit = vlc.clone();

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState { vlc })
        .setup(move |app| {
            if let Some(win) = app.get_webview_window("main") {
                if let Ok(wh) = win.window_handle() {
                    if let RawWindowHandle::Win32(h) = wh.as_raw() {
                        let ui_hwnd = h.hwnd.get();
                        if let Ok(video_hwnd) = init_video_host(ui_hwnd) {
                            vlc_for_setup.bind_video_hwnd(video_hwnd);
                        }
                    }
                }
            }

            let app_handle = app.handle().clone();
            let vlc_loop = vlc_for_setup.clone();
            tauri::async_runtime::spawn(async move {
                let mut last_state = String::new();
                let mut interval = tokio::time::interval(Duration::from_millis(200));
                loop {
                    interval.tick().await;
                    let mut snap = vlc_loop.tick_and_snapshot();
                    if snap.state == "ended" && last_state != "ended" {
                        if let Some(next_snap) = vlc_loop.handle_end_reached() {
                            snap = next_snap;
                        }
                    }
                    let is_active = snap.state != "idle" || last_state != "idle";
                    if is_active {
                        let _ = app_handle.emit("player-state", &snap);
                    }
                    last_state = snap.state;
                }
            });

            Ok(())
        })
        .on_window_event(move |_window, event| {
            if let WindowEvent::CloseRequested { .. } = event {
                hide_video_window();
                let _ = vlc_for_exit.stop();
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_player_state,
            open_media,
            toggle_play_pause,
            set_paused,
            stop_playback,
            seek_time,
            seek_relative,
            seek_position,
            set_rate,
            set_volume,
            toggle_mute,
            set_audio_track,
            set_video_track,
            set_subtitle_track,
            add_subtitle_file,
            set_audio_delay,
            set_subtitle_delay,
            set_aspect_ratio,
            set_audio_device,
            set_chapter,
            take_snapshot,
            set_equalizer,
            apply_equalizer_preset,
            set_video_viewport,
            get_persisted_state,
            remove_recent,
            clear_recents,
            update_settings,
            fetch_m3u_playlist,
            detect_drives,
            get_playlist,
            add_to_playlist,
            remove_from_playlist,
            set_repeat_mode,
            next_track,
            prev_track,
            start_convert,
            cancel_convert,
            scan_folder_media,
        ])
        .run(tauri::generate_context!())
        .expect("error while running VLC Media Player");
}
