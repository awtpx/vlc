use std::ffi::{c_char, c_void, CStr, CString};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter};

use crate::libvlc_sys::{
    fourcc_to_string, libvlc_equalizer_t, libvlc_instance_t, libvlc_media_player_t,
    libvlc_media_stats_t, libvlc_media_t, libvlc_meta_t, libvlc_state_t, libvlc_track_description_t,
    libvlc_track_type_t, LibVlcApi, libvlc_media_fetch_local, libvlc_media_parse_local,
    libvlc_media_slave_type_subtitle,
};
use crate::persistence::{
    fnv1a_hash, load_state, save_state, thumbnails_dir, AppSettings, IptvChannel, PersistedState,
    PlaylistEntry, RecentMediaItem,
};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackOption {
    pub id: i32,
    pub name: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioDeviceOption {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackDetail {
    pub id: i32,
    pub kind: String,
    pub codec: String,
    pub bitrate_kbps: u32,
    pub language: String,
    pub description: String,
    pub details: String,
}

#[derive(Debug, Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct MediaStatsSnapshot {
    pub read_bytes: i32,
    pub input_bitrate_kbps: f32,
    pub demux_bitrate_kbps: f32,
    pub decoded_video: i32,
    pub decoded_audio: i32,
    pub displayed_pictures: i32,
    pub lost_pictures: i32,
    pub played_abuffers: i32,
    pub lost_abuffers: i32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerSnapshot {
    pub state: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub path_or_url: String,
    pub media_kind: String,
    pub has_video: bool,
    pub time_ms: i64,
    pub duration_ms: i64,
    pub position: f32,
    pub rate: f32,
    pub volume: i32,
    pub muted: bool,
    pub audio_delay_ms: i64,
    pub subtitle_delay_ms: i64,
    pub aspect_ratio: String,
    pub video_width: u32,
    pub video_height: u32,
    pub codec_summary: String,
    pub current_audio_track: i32,
    pub current_video_track: i32,
    pub current_subtitle_track: i32,
    pub audio_tracks: Vec<TrackOption>,
    pub video_tracks: Vec<TrackOption>,
    pub subtitle_tracks: Vec<TrackOption>,
    pub audio_devices: Vec<AudioDeviceOption>,
    pub current_audio_device: String,
    pub chapters_count: i32,
    pub current_chapter: i32,
    pub stats: MediaStatsSnapshot,
    pub tracks_detail: Vec<TrackDetail>,
    pub eq_enabled: bool,
    pub eq_bands: [f32; 10],
    pub eq_presets: Vec<String>,
    pub vlc_version: String,
    pub vlc_dir: String,
    pub error_message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConvertRequest {
    pub input_path: String,
    pub output_path: String,
    pub profile: String, // "mp4_h264" | "mkv_hevc" | "webm_vp9" | "mp3_320" | "flac"
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConvertProgress {
    pub active: bool,
    pub progress: f32,
    pub status: String,
    pub output_path: String,
    pub error: Option<String>,
}

struct RawVlcHandles {
    api: LibVlcApi,
    instance: *mut libvlc_instance_t,
    player: *mut libvlc_media_player_t,
    equalizer: *mut libvlc_equalizer_t,
}

unsafe impl Send for RawVlcHandles {}
unsafe impl Sync for RawVlcHandles {}

impl Drop for RawVlcHandles {
    fn drop(&mut self) {
        unsafe {
            if !self.player.is_null() {
                (self.api.libvlc_media_player_set_equalizer)(self.player, std::ptr::null_mut());
                (self.api.libvlc_media_player_stop)(self.player);
                (self.api.libvlc_media_player_release)(self.player);
            }
            if !self.equalizer.is_null() {
                (self.api.libvlc_audio_equalizer_release)(self.equalizer);
            }
            if !self.instance.is_null() {
                (self.api.libvlc_release)(self.instance);
            }
        }
    }
}

pub struct VlcController {
    handles: Mutex<Option<RawVlcHandles>>,
    init_error: Mutex<Option<String>>,
    persisted: Mutex<PersistedState>,
    current_path: Mutex<String>,
    current_kind: Mutex<String>,
    current_title_hint: Mutex<Option<String>>,
    current_aspect: Mutex<String>,
    pending_seek_ms: Mutex<Option<i64>>,
    desired_volume: Mutex<i32>,
    desired_muted: Mutex<bool>,
    eq_enabled: Mutex<bool>,
    eq_bands: Mutex<[f32; 10]>,
    snapshot_captured_for: Mutex<String>,
    convert_cancel: Arc<AtomicBool>,
    playlist: Mutex<Vec<PlaylistEntry>>,
    playlist_index: Mutex<Option<usize>>,
    repeat_mode: Mutex<String>, // "off" | "one" | "all"
    shuffle: Mutex<bool>,
}

impl VlcController {
    pub fn new() -> Self {
        let persisted = load_state();
        let eq_enabled = persisted.eq_enabled;
        let eq_bands = persisted.eq_bands;
        let default_vol = persisted.settings.default_volume.clamp(0, 200);

        match Self::create_raw_handles(&persisted.settings, eq_enabled, &eq_bands) {
            Ok(handles) => Self {
                handles: Mutex::new(Some(handles)),
                init_error: Mutex::new(None),
                persisted: Mutex::new(persisted),
                current_path: Mutex::new(String::new()),
                current_kind: Mutex::new("video".to_string()),
                current_title_hint: Mutex::new(None),
                current_aspect: Mutex::new("Default".to_string()),
                pending_seek_ms: Mutex::new(None),
                desired_volume: Mutex::new(default_vol),
                desired_muted: Mutex::new(false),
                eq_enabled: Mutex::new(eq_enabled),
                eq_bands: Mutex::new(eq_bands),
                snapshot_captured_for: Mutex::new(String::new()),
                convert_cancel: Arc::new(AtomicBool::new(false)),
                playlist: Mutex::new(Vec::new()),
                playlist_index: Mutex::new(None),
                repeat_mode: Mutex::new("off".to_string()),
                shuffle: Mutex::new(false),
            },
            Err(err) => Self {
                handles: Mutex::new(None),
                init_error: Mutex::new(Some(err)),
                persisted: Mutex::new(persisted),
                current_path: Mutex::new(String::new()),
                current_kind: Mutex::new("video".to_string()),
                current_title_hint: Mutex::new(None),
                current_aspect: Mutex::new("Default".to_string()),
                pending_seek_ms: Mutex::new(None),
                desired_volume: Mutex::new(default_vol),
                desired_muted: Mutex::new(false),
                eq_enabled: Mutex::new(eq_enabled),
                eq_bands: Mutex::new(eq_bands),
                snapshot_captured_for: Mutex::new(String::new()),
                convert_cancel: Arc::new(AtomicBool::new(false)),
                playlist: Mutex::new(Vec::new()),
                playlist_index: Mutex::new(None),
                repeat_mode: Mutex::new("off".to_string()),
                shuffle: Mutex::new(false),
            },
        }
    }

    fn create_raw_handles(
        settings: &AppSettings,
        eq_enabled: bool,
        eq_bands: &[f32; 10],
    ) -> Result<RawVlcHandles, String> {
        let api = LibVlcApi::load()?;

        let mut args_c = vec![
            CString::new("--no-video-title-show").unwrap(),
            CString::new("--ignore-config").unwrap(),
            CString::new("--quiet").unwrap(),
            CString::new(format!("--network-caching={}", settings.network_caching_ms)).unwrap(),
        ];
        if settings.hardware_acceleration {
            args_c.push(CString::new("--avcodec-hw=any").unwrap());
        } else {
            args_c.push(CString::new("--avcodec-hw=none").unwrap());
        }

        let argv: Vec<*const c_char> = args_c.iter().map(|s| s.as_ptr()).collect();
        let instance = unsafe { (api.libvlc_new)(argv.len() as i32, argv.as_ptr()) };
        if instance.is_null() {
            let err = unsafe { read_cstr_opt((api.libvlc_errmsg)()) }
                .unwrap_or_else(|| "libvlc_new returned null".to_string());
            return Err(err);
        }

        let player = unsafe { (api.libvlc_media_player_new)(instance) };
        if player.is_null() {
            unsafe { (api.libvlc_release)(instance) };
            return Err("libvlc_media_player_new returned null".to_string());
        }

        unsafe {
            (api.libvlc_video_set_mouse_input)(player, 0);
            (api.libvlc_video_set_key_input)(player, 0);
            (api.libvlc_audio_set_volume)(player, settings.default_volume.clamp(0, 200));
        }

        let equalizer = unsafe { (api.libvlc_audio_equalizer_new)() };
        if !equalizer.is_null() {
            unsafe {
                for (idx, &amp) in eq_bands.iter().enumerate() {
                    (api.libvlc_audio_equalizer_set_amp_at_index)(
                        equalizer,
                        amp.clamp(-20.0, 20.0),
                        idx as u32,
                    );
                }
                if eq_enabled {
                    (api.libvlc_media_player_set_equalizer)(player, equalizer);
                }
            }
        }

        Ok(RawVlcHandles {
            api,
            instance,
            player,
            equalizer,
        })
    }

    pub fn bind_video_hwnd(&self, video_hwnd: isize) {
        if let Ok(guard) = self.handles.lock() {
            if let Some(h) = guard.as_ref() {
                unsafe {
                    (h.api.libvlc_media_player_set_hwnd)(h.player, video_hwnd as *mut c_void);
                }
            }
        }
    }

    pub fn open_media(
        &self,
        path_or_url: String,
        title_hint: Option<String>,
        media_kind: Option<String>,
        start_time_ms: Option<i64>,
    ) -> Result<PlayerSnapshot, String> {
        let trimmed = path_or_url.trim().to_string();
        if trimmed.is_empty() {
            return Err("Media path or URL is empty".to_string());
        }

        let is_url = trimmed.contains("://");
        let kind = media_kind.unwrap_or_else(|| {
            if trimmed.starts_with("dvd://") || trimmed.starts_with("bluray://") || trimmed.starts_with("cdda://") {
                "disc".to_string()
            } else if is_url {
                "stream".to_string()
            } else if is_audio_extension(&trimmed) {
                "audio".to_string()
            } else {
                "video".to_string()
            }
        });

        let c_target = CString::new(trimmed.clone()).map_err(|_| "Invalid path characters")?;

        {
            let guard = self.handles.lock().map_err(|_| "Engine mutex poisoned")?;
            let h = guard
                .as_ref()
                .ok_or_else(|| self.init_error.lock().ok().and_then(|e| e.clone()).unwrap_or_else(|| "VLC engine not initialized".to_string()))?;

            unsafe {
                (h.api.libvlc_media_player_stop)(h.player);

                let media = if is_url {
                    (h.api.libvlc_media_new_location)(h.instance, c_target.as_ptr())
                } else {
                    (h.api.libvlc_media_new_path)(h.instance, c_target.as_ptr())
                };

                if media.is_null() {
                    let msg = read_cstr_opt((h.api.libvlc_errmsg)())
                        .unwrap_or_else(|| format!("Failed to open media: {trimmed}"));
                    return Err(msg);
                }

                if !is_url {
                    (h.api.libvlc_media_parse_with_options)(
                        media,
                        libvlc_media_parse_local | libvlc_media_fetch_local,
                        1500,
                    );
                }

                (h.api.libvlc_media_player_set_media)(h.player, media);
                (h.api.libvlc_media_release)(media);

                if *self.eq_enabled.lock().unwrap() && !h.equalizer.is_null() {
                    (h.api.libvlc_media_player_set_equalizer)(h.player, h.equalizer);
                }

                let rc = (h.api.libvlc_media_player_play)(h.player);
                if rc != 0 {
                    let msg = read_cstr_opt((h.api.libvlc_errmsg)())
                        .unwrap_or_else(|| "libvlc_media_player_play failed".to_string());
                    return Err(msg);
                }
                (h.api.libvlc_audio_set_volume)(h.player, *self.desired_volume.lock().unwrap());
                (h.api.libvlc_audio_set_mute)(
                    h.player,
                    if *self.desired_muted.lock().unwrap() { 1 } else { 0 },
                );
            }
        }

        *self.current_path.lock().unwrap() = trimmed.clone();
        *self.current_kind.lock().unwrap() = kind.clone();
        *self.current_title_hint.lock().unwrap() = title_hint.clone();
        *self.snapshot_captured_for.lock().unwrap() = String::new();
        *self.pending_seek_ms.lock().unwrap() = start_time_ms.filter(|&t| t > 1500);

        if is_url {
            if let Ok(mut p) = self.persisted.lock() {
                p.recent_urls.retain(|u| u != &trimmed);
                p.recent_urls.insert(0, trimmed.clone());
                p.recent_urls.truncate(12);
                save_state(&p);
            }
        }

        // Ensure item is present in playlist if playlist is empty or doesn't include it
        {
            let mut pl = self.playlist.lock().unwrap();
            let mut idx_guard = self.playlist_index.lock().unwrap();
            if let Some(pos) = pl.iter().position(|e| e.path_or_url == trimmed) {
                *idx_guard = Some(pos);
            } else {
                let fallback_title = title_hint.clone().unwrap_or_else(|| display_name_from_target(&trimmed));
                pl.push(PlaylistEntry {
                    id: format!("pl-{:x}", fnv1a_hash(&trimmed)),
                    title: fallback_title,
                    path_or_url: trimmed,
                    duration_ms: 0,
                    media_kind: kind,
                });
                *idx_guard = Some(pl.len() - 1);
            }
        }

        Ok(self.snapshot())
    }

    pub fn toggle_play_pause(&self) -> Result<PlayerSnapshot, String> {
        let guard = self.handles.lock().map_err(|_| "Engine mutex poisoned")?;
        let h = guard.as_ref().ok_or("VLC engine unavailable")?;
        unsafe {
            let state = (h.api.libvlc_media_player_get_state)(h.player);
            if state == libvlc_state_t::Playing as i32 {
                (h.api.libvlc_media_player_set_pause)(h.player, 1);
            } else if state == libvlc_state_t::Paused as i32 {
                (h.api.libvlc_media_player_set_pause)(h.player, 0);
            } else {
                (h.api.libvlc_media_player_play)(h.player);
            }
        }
        drop(guard);
        Ok(self.snapshot())
    }

    pub fn set_paused(&self, paused: bool) -> Result<PlayerSnapshot, String> {
        let guard = self.handles.lock().map_err(|_| "Engine mutex poisoned")?;
        let h = guard.as_ref().ok_or("VLC engine unavailable")?;
        unsafe {
            (h.api.libvlc_media_player_set_pause)(h.player, if paused { 1 } else { 0 });
        }
        drop(guard);
        Ok(self.snapshot())
    }

    pub fn stop(&self) -> Result<PlayerSnapshot, String> {
        self.record_recent_progress();
        if let Ok(guard) = self.handles.lock() {
            if let Some(h) = guard.as_ref() {
                unsafe {
                    (h.api.libvlc_media_player_stop)(h.player);
                }
            }
        }
        *self.current_path.lock().unwrap() = String::new();
        *self.current_title_hint.lock().unwrap() = None;
        *self.pending_seek_ms.lock().unwrap() = None;
        Ok(self.snapshot())
    }

    pub fn seek_time(&self, time_ms: i64) -> Result<PlayerSnapshot, String> {
        let guard = self.handles.lock().map_err(|_| "Engine mutex poisoned")?;
        let h = guard.as_ref().ok_or("VLC engine unavailable")?;
        unsafe {
            (h.api.libvlc_media_player_set_time)(h.player, time_ms.max(0));
        }
        drop(guard);
        Ok(self.snapshot())
    }

    pub fn seek_relative(&self, delta_ms: i64) -> Result<PlayerSnapshot, String> {
        let guard = self.handles.lock().map_err(|_| "Engine mutex poisoned")?;
        let h = guard.as_ref().ok_or("VLC engine unavailable")?;
        unsafe {
            let cur = (h.api.libvlc_media_player_get_time)(h.player).max(0);
            let len = (h.api.libvlc_media_player_get_length)(h.player);
            let target = if len > 0 {
                (cur + delta_ms).clamp(0, len)
            } else {
                (cur + delta_ms).max(0)
            };
            (h.api.libvlc_media_player_set_time)(h.player, target);
        }
        drop(guard);
        Ok(self.snapshot())
    }

    pub fn seek_position(&self, pos: f32) -> Result<PlayerSnapshot, String> {
        let guard = self.handles.lock().map_err(|_| "Engine mutex poisoned")?;
        let h = guard.as_ref().ok_or("VLC engine unavailable")?;
        unsafe {
            (h.api.libvlc_media_player_set_position)(h.player, pos.clamp(0.0, 1.0));
        }
        drop(guard);
        Ok(self.snapshot())
    }

    pub fn set_rate(&self, rate: f32) -> Result<PlayerSnapshot, String> {
        let guard = self.handles.lock().map_err(|_| "Engine mutex poisoned")?;
        let h = guard.as_ref().ok_or("VLC engine unavailable")?;
        unsafe {
            (h.api.libvlc_media_player_set_rate)(h.player, rate.clamp(0.25, 4.0));
        }
        drop(guard);
        Ok(self.snapshot())
    }

    pub fn set_volume(&self, volume: i32) -> Result<PlayerSnapshot, String> {
        let clamped = volume.clamp(0, 200);
        *self.desired_volume.lock().unwrap() = clamped;
        if clamped > 0 {
            *self.desired_muted.lock().unwrap() = false;
        }
        let guard = self.handles.lock().map_err(|_| "Engine mutex poisoned")?;
        let h = guard.as_ref().ok_or("VLC engine unavailable")?;
        unsafe {
            (h.api.libvlc_audio_set_volume)(h.player, clamped);
            if clamped > 0 && (h.api.libvlc_audio_get_mute)(h.player) != 0 {
                (h.api.libvlc_audio_set_mute)(h.player, 0);
            }
        }
        drop(guard);
        Ok(self.snapshot())
    }

    pub fn toggle_mute(&self) -> Result<PlayerSnapshot, String> {
        let guard = self.handles.lock().map_err(|_| "Engine mutex poisoned")?;
        let h = guard.as_ref().ok_or("VLC engine unavailable")?;
        unsafe {
            let cur = *self.desired_muted.lock().unwrap();
            let next = !cur;
            *self.desired_muted.lock().unwrap() = next;
            (h.api.libvlc_audio_set_mute)(h.player, if next { 1 } else { 0 });
        }
        drop(guard);
        Ok(self.snapshot())
    }

    pub fn set_audio_track(&self, track_id: i32) -> Result<PlayerSnapshot, String> {
        let guard = self.handles.lock().map_err(|_| "Engine mutex poisoned")?;
        let h = guard.as_ref().ok_or("VLC engine unavailable")?;
        unsafe {
            (h.api.libvlc_audio_set_track)(h.player, track_id);
        }
        drop(guard);
        Ok(self.snapshot())
    }

    pub fn set_video_track(&self, track_id: i32) -> Result<PlayerSnapshot, String> {
        let guard = self.handles.lock().map_err(|_| "Engine mutex poisoned")?;
        let h = guard.as_ref().ok_or("VLC engine unavailable")?;
        unsafe {
            (h.api.libvlc_video_set_track)(h.player, track_id);
        }
        drop(guard);
        Ok(self.snapshot())
    }

    pub fn set_subtitle_track(&self, track_id: i32) -> Result<PlayerSnapshot, String> {
        let guard = self.handles.lock().map_err(|_| "Engine mutex poisoned")?;
        let h = guard.as_ref().ok_or("VLC engine unavailable")?;
        unsafe {
            (h.api.libvlc_video_set_spu)(h.player, track_id);
        }
        drop(guard);
        Ok(self.snapshot())
    }

    pub fn add_subtitle_file(&self, path: String) -> Result<PlayerSnapshot, String> {
        let uri = path_to_file_uri(&path);
        let c_uri = CString::new(uri).map_err(|_| "Invalid subtitle path")?;
        let guard = self.handles.lock().map_err(|_| "Engine mutex poisoned")?;
        let h = guard.as_ref().ok_or("VLC engine unavailable")?;
        unsafe {
            let rc = (h.api.libvlc_media_player_add_slave)(
                h.player,
                libvlc_media_slave_type_subtitle,
                c_uri.as_ptr(),
                true,
            );
            if rc != 0 {
                return Err("Failed to load subtitle file".to_string());
            }
        }
        drop(guard);
        Ok(self.snapshot())
    }

    pub fn set_audio_delay_ms(&self, delay_ms: i64) -> Result<PlayerSnapshot, String> {
        let guard = self.handles.lock().map_err(|_| "Engine mutex poisoned")?;
        let h = guard.as_ref().ok_or("VLC engine unavailable")?;
        unsafe {
            (h.api.libvlc_audio_set_delay)(h.player, delay_ms * 1000);
        }
        drop(guard);
        Ok(self.snapshot())
    }

    pub fn set_subtitle_delay_ms(&self, delay_ms: i64) -> Result<PlayerSnapshot, String> {
        let guard = self.handles.lock().map_err(|_| "Engine mutex poisoned")?;
        let h = guard.as_ref().ok_or("VLC engine unavailable")?;
        unsafe {
            (h.api.libvlc_video_set_spu_delay)(h.player, delay_ms * 1000);
        }
        drop(guard);
        Ok(self.snapshot())
    }

    pub fn set_aspect_ratio(&self, aspect: String) -> Result<PlayerSnapshot, String> {
        let guard = self.handles.lock().map_err(|_| "Engine mutex poisoned")?;
        let h = guard.as_ref().ok_or("VLC engine unavailable")?;
        unsafe {
            if aspect.eq_ignore_ascii_case("Default") || aspect.trim().is_empty() {
                (h.api.libvlc_video_set_aspect_ratio)(h.player, std::ptr::null());
            } else if let Ok(c) = CString::new(aspect.clone()) {
                (h.api.libvlc_video_set_aspect_ratio)(h.player, c.as_ptr());
            }
        }
        *self.current_aspect.lock().unwrap() = aspect;
        drop(guard);
        Ok(self.snapshot())
    }

    pub fn set_audio_device(&self, device_id: String) -> Result<PlayerSnapshot, String> {
        let c_dev = CString::new(device_id).map_err(|_| "Invalid device ID")?;
        let guard = self.handles.lock().map_err(|_| "Engine mutex poisoned")?;
        let h = guard.as_ref().ok_or("VLC engine unavailable")?;
        unsafe {
            (h.api.libvlc_audio_output_device_set)(h.player, std::ptr::null(), c_dev.as_ptr());
        }
        drop(guard);
        Ok(self.snapshot())
    }

    pub fn set_chapter(&self, chapter: i32) -> Result<PlayerSnapshot, String> {
        let guard = self.handles.lock().map_err(|_| "Engine mutex poisoned")?;
        let h = guard.as_ref().ok_or("VLC engine unavailable")?;
        unsafe {
            (h.api.libvlc_media_player_set_chapter)(h.player, chapter);
        }
        drop(guard);
        Ok(self.snapshot())
    }

    pub fn take_snapshot(&self, output_path: Option<String>) -> Result<String, String> {
        let path = output_path.unwrap_or_else(|| {
            let dir = std::env::var_os("USERPROFILE")
                .map(|p| Path::new(&p).join("Pictures"))
                .unwrap_or_else(|| thumbnails_dir());
            let _ = std::fs::create_dir_all(&dir);
            let ts = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);
            dir.join(format!("vlc-snapshot-{ts}.png"))
                .to_string_lossy()
                .into_owned()
        });
        let c_path = CString::new(path.clone()).map_err(|_| "Invalid snapshot path")?;
        let guard = self.handles.lock().map_err(|_| "Engine mutex poisoned")?;
        let h = guard.as_ref().ok_or("VLC engine unavailable")?;
        unsafe {
            let rc = (h.api.libvlc_video_take_snapshot)(h.player, 0, c_path.as_ptr(), 0, 0);
            if rc != 0 {
                return Err("Snapshot failed (no active video output)".to_string());
            }
        }
        Ok(path)
    }

    pub fn set_equalizer(&self, enabled: bool, bands: [f32; 10]) -> Result<PlayerSnapshot, String> {
        *self.eq_enabled.lock().unwrap() = enabled;
        *self.eq_bands.lock().unwrap() = bands;

        {
            let guard = self.handles.lock().map_err(|_| "Engine mutex poisoned")?;
            let h = guard.as_ref().ok_or("VLC engine unavailable")?;
            unsafe {
                if !h.equalizer.is_null() {
                    for (idx, &amp) in bands.iter().enumerate() {
                        (h.api.libvlc_audio_equalizer_set_amp_at_index)(
                            h.equalizer,
                            amp.clamp(-20.0, 20.0),
                            idx as u32,
                        );
                    }
                    if enabled {
                        (h.api.libvlc_media_player_set_equalizer)(h.player, h.equalizer);
                    } else {
                        (h.api.libvlc_media_player_set_equalizer)(h.player, std::ptr::null_mut());
                    }
                }
            }
        }

        if let Ok(mut p) = self.persisted.lock() {
            p.eq_enabled = enabled;
            p.eq_bands = bands;
            save_state(&p);
        }

        Ok(self.snapshot())
    }

    pub fn apply_equalizer_preset(&self, preset_index: u32) -> Result<PlayerSnapshot, String> {
        let mut bands = [0.0f32; 10];
        {
            let guard = self.handles.lock().map_err(|_| "Engine mutex poisoned")?;
            let h = guard.as_ref().ok_or("VLC engine unavailable")?;
            unsafe {
                let preset_eq = (h.api.libvlc_audio_equalizer_new_from_preset)(preset_index);
                if preset_eq.is_null() {
                    return Err("Invalid equalizer preset".to_string());
                }
                for (idx, slot) in bands.iter_mut().enumerate() {
                    *slot = (h.api.libvlc_audio_equalizer_get_amp_at_index)(preset_eq, idx as u32);
                }
                (h.api.libvlc_audio_equalizer_release)(preset_eq);
            }
        }
        self.set_equalizer(true, bands)
    }

    pub fn tick_and_snapshot(&self) -> PlayerSnapshot {
        // Apply pending resume seek once playback is active
        let pending = *self.pending_seek_ms.lock().unwrap();
        if let Some(target_ms) = pending {
            if let Ok(guard) = self.handles.lock() {
                if let Some(h) = guard.as_ref() {
                    unsafe {
                        let st = (h.api.libvlc_media_player_get_state)(h.player);
                        let len = (h.api.libvlc_media_player_get_length)(h.player);
                        if st == libvlc_state_t::Playing as i32 && len > target_ms {
                            (h.api.libvlc_media_player_set_time)(h.player, target_ms);
                            *self.pending_seek_ms.lock().unwrap() = None;
                        } else if st == libvlc_state_t::Error as i32 || st == libvlc_state_t::Ended as i32 {
                            *self.pending_seek_ms.lock().unwrap() = None;
                        }
                    }
                }
            }
        }

        let snap = self.snapshot();

        // Capture a recent thumbnail once video is rendering
        if snap.state == "playing" && snap.has_video && !snap.path_or_url.is_empty() {
            let mut captured = self.snapshot_captured_for.lock().unwrap();
            if *captured != snap.path_or_url && snap.time_ms > 800 {
                *captured = snap.path_or_url.clone();
                drop(captured);
                let thumb_file = thumbnails_dir().join(format!("{:x}.png", fnv1a_hash(&snap.path_or_url)));
                if !thumb_file.exists() {
                    let _ = self.take_snapshot(Some(thumb_file.to_string_lossy().into_owned()));
                }
            }
        }

        if snap.state == "playing" || snap.state == "paused" {
            self.record_recent_progress();
        }

        snap
    }

    pub fn handle_end_reached(&self) -> Option<PlayerSnapshot> {
        let repeat = self.repeat_mode.lock().unwrap().clone();
        let current = self.current_path.lock().unwrap().clone();
        if current.is_empty() {
            return None;
        }
        if repeat == "one" {
            return self.open_media(current, None, None, Some(0)).ok();
        }
        let next_entry = {
            let pl = self.playlist.lock().unwrap();
            let mut idx_g = self.playlist_index.lock().unwrap();
            if pl.is_empty() {
                None
            } else if let Some(idx) = *idx_guard_ref(&idx_g) {
                if idx + 1 < pl.len() {
                    *idx_g = Some(idx + 1);
                    Some(pl[idx + 1].clone())
                } else if repeat == "all" {
                    *idx_g = Some(0);
                    Some(pl[0].clone())
                } else {
                    None
                }
            } else {
                None
            }
        };
        if let Some(entry) = next_entry {
            return self
                .open_media(entry.path_or_url, Some(entry.title), Some(entry.media_kind), Some(0))
                .ok();
        }
        None
    }

    pub fn record_recent_progress(&self) {
        let snap = self.snapshot();
        if snap.path_or_url.is_empty() || snap.state == "idle" {
            return;
        }
        let thumb_file = thumbnails_dir().join(format!("{:x}.png", fnv1a_hash(&snap.path_or_url)));
        let thumb_opt = if thumb_file.exists() {
            Some(thumb_file.to_string_lossy().into_owned())
        } else {
            None
        };

        let is_live = snap.duration_ms <= 0 && snap.media_kind == "stream";
        let badge = if snap.video_height >= 2000 {
            "4K HDR".to_string()
        } else if snap.video_height >= 1000 {
            "1080p".to_string()
        } else if snap.video_height >= 700 {
            "720p".to_string()
        } else if snap.media_kind == "stream" {
            "IPTV".to_string()
        } else if snap.media_kind == "audio" {
            "FLAC / Audio".to_string()
        } else {
            "HD".to_string()
        };

        let subtitle = if is_live {
            format!("{badge} · Live Now")
        } else if snap.media_kind == "audio" {
            if !snap.artist.is_empty() {
                format!("{badge} · {}", snap.artist)
            } else {
                format!("{badge} · {}", format_ms_compact(snap.duration_ms))
            }
        } else {
            format!(
                "{badge} · {} / {}",
                format_ms_compact(snap.time_ms),
                format_ms_compact(snap.duration_ms)
            )
        };

        let gradients = [
            "linear-gradient(135deg, #6e4522 0%, #231914 100%)",
            "linear-gradient(135deg, #273c4d 0%, #141b24 100%)",
            "linear-gradient(135deg, #2b472d 0%, #141c17 100%)",
            "linear-gradient(135deg, #43284a 0%, #191522 100%)",
        ];
        let hash = fnv1a_hash(&snap.path_or_url);
        let gradient = gradients[(hash as usize) % gradients.len()].to_string();

        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);

        let item = RecentMediaItem {
            id: format!("rec-{hash:x}"),
            title: snap.title.clone(),
            subtitle,
            path_or_url: snap.path_or_url.clone(),
            media_kind: snap.media_kind.clone(),
            badge,
            position_ms: snap.time_ms,
            duration_ms: snap.duration_ms,
            is_live,
            thumbnail_path: thumb_opt,
            gradient,
            last_played_epoch: now,
        };

        if let Ok(mut p) = self.persisted.lock() {
            p.recents.retain(|r| r.path_or_url != item.path_or_url);
            p.recents.insert(0, item);
            p.recents.truncate(16);
            save_state(&p);
        }
    }

    pub fn snapshot(&self) -> PlayerSnapshot {
        let eq_enabled = *self.eq_enabled.lock().unwrap();
        let eq_bands = *self.eq_bands.lock().unwrap();
        let path_or_url = self.current_path.lock().unwrap().clone();
        let media_kind = self.current_kind.lock().unwrap().clone();
        let title_hint = self.current_title_hint.lock().unwrap().clone();
        let current_aspect = self.current_aspect.lock().unwrap().clone();

        let guard = self.handles.lock().unwrap();
        let Some(h) = guard.as_ref() else {
            let err = self.init_error.lock().unwrap().clone();
            return PlayerSnapshot {
                state: if err.is_some() { "error" } else { "idle" }.to_string(),
                title: "VLC Media Player".to_string(),
                artist: String::new(),
                album: String::new(),
                path_or_url,
                media_kind,
                has_video: false,
                time_ms: 0,
                duration_ms: 0,
                position: 0.0,
                rate: 1.0,
                volume: 100,
                muted: false,
                audio_delay_ms: 0,
                subtitle_delay_ms: 0,
                aspect_ratio: current_aspect,
                video_width: 0,
                video_height: 0,
                codec_summary: "4K · HDR10+ · AV1 · Dolby Atmos".to_string(),
                current_audio_track: -1,
                current_video_track: -1,
                current_subtitle_track: -1,
                audio_tracks: Vec::new(),
                video_tracks: Vec::new(),
                subtitle_tracks: Vec::new(),
                audio_devices: Vec::new(),
                current_audio_device: String::new(),
                chapters_count: 0,
                current_chapter: 0,
                stats: MediaStatsSnapshot::default(),
                tracks_detail: Vec::new(),
                eq_enabled,
                eq_bands,
                eq_presets: Vec::new(),
                vlc_version: "unavailable".to_string(),
                vlc_dir: String::new(),
                error_message: err,
            };
        };

        unsafe {
            let raw_state = (h.api.libvlc_media_player_get_state)(h.player);
            let state_str = if path_or_url.is_empty() && raw_state == libvlc_state_t::NothingSpecial as i32 {
                "idle"
            } else {
                match raw_state {
                    x if x == libvlc_state_t::Opening as i32 => "opening",
                    x if x == libvlc_state_t::Buffering as i32 => "buffering",
                    x if x == libvlc_state_t::Playing as i32 => "playing",
                    x if x == libvlc_state_t::Paused as i32 => "paused",
                    x if x == libvlc_state_t::Stopped as i32 => "stopped",
                    x if x == libvlc_state_t::Ended as i32 => "ended",
                    x if x == libvlc_state_t::Error as i32 => "error",
                    _ => "idle",
                }
            }
            .to_string();

            let time_ms = (h.api.libvlc_media_player_get_time)(h.player).max(0);
            let duration_ms = (h.api.libvlc_media_player_get_length)(h.player).max(0);
            let position = (h.api.libvlc_media_player_get_position)(h.player).clamp(0.0, 1.0);
            let rate = (h.api.libvlc_media_player_get_rate)(h.player);
            let raw_vol = (h.api.libvlc_audio_get_volume)(h.player);
            let desired_vol = *self.desired_volume.lock().unwrap();
            let volume = if state_str == "playing" && raw_vol >= 0 && (raw_vol - desired_vol).abs() <= 2 {
                raw_vol.clamp(0, 200)
            } else {
                desired_vol
            };
            let muted = *self.desired_muted.lock().unwrap();
            let audio_delay_ms = (h.api.libvlc_audio_get_delay)(h.player) / 1000;
            let subtitle_delay_ms = (h.api.libvlc_video_get_spu_delay)(h.player) / 1000;
            let chapters_count = (h.api.libvlc_media_player_get_chapter_count)(h.player).max(0);
            let current_chapter = (h.api.libvlc_media_player_get_chapter)(h.player).max(0);

            let current_audio_track = (h.api.libvlc_audio_get_track)(h.player);
            let current_video_track = (h.api.libvlc_video_get_track)(h.player);
            let current_subtitle_track = (h.api.libvlc_video_get_spu)(h.player);

            let audio_tracks = read_track_descriptions(&h.api, (h.api.libvlc_audio_get_track_description)(h.player));
            let video_tracks = read_track_descriptions(&h.api, (h.api.libvlc_video_get_track_description)(h.player));
            let subtitle_tracks = read_track_descriptions(&h.api, (h.api.libvlc_video_get_spu_description)(h.player));

            let mut video_width = 0u32;
            let mut video_height = 0u32;
            let _ = (h.api.libvlc_video_get_size)(h.player, 0, &mut video_width, &mut video_height);

            let mut title = title_hint
                .clone()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| display_name_from_target(&path_or_url));
            let mut artist = String::new();
            let mut album = String::new();
            let mut stats = MediaStatsSnapshot::default();
            let mut tracks_detail = Vec::new();
            let mut v_codec = String::new();
            let mut a_codec = String::new();

            let media = (h.api.libvlc_media_player_get_media)(h.player);
            if !media.is_null() {
                if title_hint.is_none() {
                    if let Some(meta_title) = read_meta(&h.api, media, libvlc_meta_t::Title) {
                        if !meta_title.is_empty() && !meta_title.contains("://") {
                            title = meta_title;
                        }
                    }
                }
                if let Some(a) = read_meta(&h.api, media, libvlc_meta_t::Artist) {
                    artist = a;
                }
                if let Some(al) = read_meta(&h.api, media, libvlc_meta_t::Album) {
                    album = al;
                }

                let mut raw_stats = libvlc_media_stats_t::default();
                if (h.api.libvlc_media_get_stats)(media, &mut raw_stats) != 0 {
                    stats = MediaStatsSnapshot {
                        read_bytes: raw_stats.i_read_bytes,
                        input_bitrate_kbps: (raw_stats.f_input_bitrate * 8000.0).max(0.0),
                        demux_bitrate_kbps: (raw_stats.f_demux_bitrate * 8000.0).max(0.0),
                        decoded_video: raw_stats.i_decoded_video,
                        decoded_audio: raw_stats.i_decoded_audio,
                        displayed_pictures: raw_stats.i_displayed_pictures,
                        lost_pictures: raw_stats.i_lost_pictures,
                        played_abuffers: raw_stats.i_played_abuffers,
                        lost_abuffers: raw_stats.i_lost_abuffers,
                    };
                }

                let mut raw_tracks: *mut *mut crate::libvlc_sys::libvlc_media_track_t = std::ptr::null_mut();
                let count = (h.api.libvlc_media_tracks_get)(media, &mut raw_tracks);
                if count > 0 && !raw_tracks.is_null() {
                    let slice = std::slice::from_raw_parts(raw_tracks, count as usize);
                    for &tp in slice {
                        if tp.is_null() {
                            continue;
                        }
                        let t = &*tp;
                        let codec = fourcc_to_string(t.i_codec);
                        let lang = read_cstr_opt(t.psz_language).unwrap_or_else(|| "und".to_string());
                        let desc = read_cstr_opt(t.psz_description).unwrap_or_default();
                        let (kind, details) = match t.i_type {
                            libvlc_track_type_t::Video => {
                                if v_codec.is_empty() {
                                    v_codec = normalize_codec(&codec);
                                }
                                let det = if !t.u.video.is_null() {
                                    let v = &*t.u.video;
                                    if video_width == 0 {
                                        video_width = v.i_width;
                                        video_height = v.i_height;
                                    }
                                    let fps = if v.i_frame_rate_den > 0 {
                                        v.i_frame_rate_num as f32 / v.i_frame_rate_den as f32
                                    } else {
                                        0.0
                                    };
                                    format!("{}×{} @ {:.2} fps", v.i_width, v.i_height, fps)
                                } else {
                                    "Video".to_string()
                                };
                                ("video".to_string(), det)
                            }
                            libvlc_track_type_t::Audio => {
                                if a_codec.is_empty() {
                                    a_codec = normalize_codec(&codec);
                                }
                                let det = if !t.u.audio.is_null() {
                                    let a = &*t.u.audio;
                                    format!("{} ch · {} Hz", a.i_channels, a.i_rate)
                                } else {
                                    "Audio".to_string()
                                };
                                ("audio".to_string(), det)
                            }
                            libvlc_track_type_t::Text => ("subtitle".to_string(), "Subtitle".to_string()),
                            _ => ("unknown".to_string(), String::new()),
                        };
                        tracks_detail.push(TrackDetail {
                            id: t.i_id,
                            kind,
                            codec: normalize_codec(&codec),
                            bitrate_kbps: t.i_bitrate / 1000,
                            language: lang,
                            description: desc,
                            details,
                        });
                    }
                    (h.api.libvlc_media_tracks_release)(raw_tracks, count);
                }
            }

            let has_video = state_str != "idle"
                && state_str != "stopped"
                && state_str != "ended"
                && (video_width > 0
                    || tracks_detail.iter().any(|t| t.kind == "video")
                    || media_kind == "video"
                    || media_kind == "disc");

            let codec_summary = if state_str == "idle" || path_or_url.is_empty() {
                "4K · HDR10+ · AV1 · Dolby Atmos".to_string()
            } else {
                let mut parts = Vec::new();
                if video_height >= 2000 {
                    parts.push("4K".to_string());
                } else if video_height > 0 {
                    parts.push(format!("{video_width}×{video_height}"));
                }
                if !v_codec.is_empty() {
                    parts.push(v_codec);
                }
                if !a_codec.is_empty() {
                    parts.push(a_codec);
                }
                if parts.is_empty() {
                    media_kind.to_uppercase()
                } else {
                    parts.join(" · ")
                }
            };

            let mut audio_devices = Vec::new();
            let dev_list = (h.api.libvlc_audio_output_device_enum)(h.player);
            if !dev_list.is_null() {
                let mut cur = dev_list;
                while !cur.is_null() {
                    let id = read_cstr_opt((*cur).psz_device).unwrap_or_default();
                    let name = read_cstr_opt((*cur).psz_description).unwrap_or_else(|| id.clone());
                    if !id.is_empty() {
                        audio_devices.push(AudioDeviceOption { id, name });
                    }
                    cur = (*cur).p_next;
                }
                (h.api.libvlc_audio_output_device_list_release)(dev_list);
            }

            let cur_dev_ptr = (h.api.libvlc_audio_output_device_get)(h.player);
            let current_audio_device = if !cur_dev_ptr.is_null() {
                let s = CStr::from_ptr(cur_dev_ptr).to_string_lossy().into_owned();
                (h.api.libvlc_free)(cur_dev_ptr as *mut c_void);
                s
            } else {
                String::new()
            };

            let preset_count = (h.api.libvlc_audio_equalizer_get_preset_count)();
            let mut eq_presets = Vec::new();
            for i in 0..preset_count {
                if let Some(name) = read_cstr_opt((h.api.libvlc_audio_equalizer_get_preset_name)(i)) {
                    eq_presets.push(name);
                }
            }

            let err_msg = if state_str == "error" {
                read_cstr_opt((h.api.libvlc_errmsg)())
                    .or_else(|| Some("Playback encountered an error for this media source.".to_string()))
            } else {
                None
            };

            PlayerSnapshot {
                state: state_str,
                title,
                artist,
                album,
                path_or_url,
                media_kind,
                has_video,
                time_ms,
                duration_ms,
                position,
                rate,
                volume,
                muted,
                audio_delay_ms,
                subtitle_delay_ms,
                aspect_ratio: current_aspect,
                video_width,
                video_height,
                codec_summary,
                current_audio_track,
                current_video_track,
                current_subtitle_track,
                audio_tracks,
                video_tracks,
                subtitle_tracks,
                audio_devices,
                current_audio_device,
                chapters_count,
                current_chapter,
                stats,
                tracks_detail,
                eq_enabled,
                eq_bands,
                eq_presets,
                vlc_version: h.api.version.clone(),
                vlc_dir: h.api.vlc_dir.to_string_lossy().into_owned(),
                error_message: err_msg,
            }
        }
    }

    pub fn get_persisted(&self) -> PersistedState {
        self.persisted.lock().unwrap().clone()
    }

    pub fn remove_recent(&self, id: &str) -> PersistedState {
        let mut p = self.persisted.lock().unwrap();
        p.recents.retain(|r| r.id != id);
        save_state(&p);
        p.clone()
    }

    pub fn clear_recents(&self) -> PersistedState {
        let mut p = self.persisted.lock().unwrap();
        p.recents.clear();
        save_state(&p);
        p.clone()
    }

    pub fn update_settings(&self, settings: AppSettings) -> PersistedState {
        let mut p = self.persisted.lock().unwrap();
        p.settings = settings;
        save_state(&p);
        p.clone()
    }

    pub fn add_iptv_channels(&self, channels: Vec<IptvChannel>, replace: bool) -> PersistedState {
        let mut p = self.persisted.lock().unwrap();
        if replace {
            p.iptv_channels = channels;
        } else {
            for ch in channels {
                if !p.iptv_channels.iter().any(|existing| existing.url == ch.url) {
                    p.iptv_channels.push(ch);
                }
            }
        }
        save_state(&p);
        p.clone()
    }

    pub fn get_playlist(&self) -> (Vec<PlaylistEntry>, Option<usize>, String, bool) {
        (
            self.playlist.lock().unwrap().clone(),
            *self.playlist_index.lock().unwrap(),
            self.repeat_mode.lock().unwrap().clone(),
            *self.shuffle.lock().unwrap(),
        )
    }

    pub fn add_to_playlist(&self, paths: Vec<String>) -> (Vec<PlaylistEntry>, Option<usize>, String, bool) {
        {
            let mut pl = self.playlist.lock().unwrap();
            for p in paths {
                let trimmed = p.trim().to_string();
                if trimmed.is_empty() || pl.iter().any(|e| e.path_or_url == trimmed) {
                    continue;
                }
                let kind = if trimmed.contains("://") {
                    "stream"
                } else if is_audio_extension(&trimmed) {
                    "audio"
                } else {
                    "video"
                };
                pl.push(PlaylistEntry {
                    id: format!("pl-{:x}", fnv1a_hash(&trimmed)),
                    title: display_name_from_target(&trimmed),
                    path_or_url: trimmed,
                    duration_ms: 0,
                    media_kind: kind.to_string(),
                });
            }
        }
        self.get_playlist()
    }

    pub fn remove_from_playlist(&self, id: &str) -> (Vec<PlaylistEntry>, Option<usize>, String, bool) {
        {
            let mut pl = self.playlist.lock().unwrap();
            let mut idx_g = self.playlist_index.lock().unwrap();
            if let Some(pos) = pl.iter().position(|e| e.id == id) {
                pl.remove(pos);
                if let Some(cur) = *idx_g {
                    if cur == pos {
                        *idx_g = None;
                    } else if cur > pos {
                        *idx_g = Some(cur - 1);
                    }
                }
            }
        }
        self.get_playlist()
    }

    pub fn set_repeat_mode(&self, mode: String) -> String {
        let mut r = self.repeat_mode.lock().unwrap();
        *r = mode.clone();
        mode
    }

    pub fn next_track(&self) -> Result<PlayerSnapshot, String> {
        let entry = {
            let pl = self.playlist.lock().unwrap();
            let mut idx_g = self.playlist_index.lock().unwrap();
            if pl.is_empty() {
                return Err("Playlist is empty".to_string());
            }
            let next_idx = match *idx_g {
                Some(i) => (i + 1) % pl.len(),
                None => 0,
            };
            *idx_g = Some(next_idx);
            pl[next_idx].clone()
        };
        self.open_media(entry.path_or_url, Some(entry.title), Some(entry.media_kind), Some(0))
    }

    pub fn prev_track(&self) -> Result<PlayerSnapshot, String> {
        let entry = {
            let pl = self.playlist.lock().unwrap();
            let mut idx_g = self.playlist_index.lock().unwrap();
            if pl.is_empty() {
                return Err("Playlist is empty".to_string());
            }
            let prev_idx = match *idx_g {
                Some(0) | None => pl.len() - 1,
                Some(i) => i - 1,
            };
            *idx_g = Some(prev_idx);
            pl[prev_idx].clone()
        };
        self.open_media(entry.path_or_url, Some(entry.title), Some(entry.media_kind), Some(0))
    }

    pub fn start_convert(&self, app: AppHandle, req: ConvertRequest) -> Result<(), String> {
        self.convert_cancel.store(false, Ordering::SeqCst);
        let cancel_flag = self.convert_cancel.clone();

        let guard = self.handles.lock().map_err(|_| "Engine mutex poisoned")?;
        let h = guard.as_ref().ok_or("VLC engine unavailable")?;
        let vlc_dir = h.api.vlc_dir.clone();
        drop(guard);

        let sout_opt = match req.profile.as_str() {
            "mp4_h264" => format!(
                ":sout=#transcode{{vcodec=h264,acodec=mp4a,ab=192,channels=2,samplerate=44100}}:std{{access=file,mux=mp4,dst={}}}",
                req.output_path
            ),
            "mkv_hevc" => format!(
                ":sout=#transcode{{vcodec=hevc,acodec=mp4a,ab=192,channels=2}}:std{{access=file,mux=mkv,dst={}}}",
                req.output_path
            ),
            "webm_vp9" => format!(
                ":sout=#transcode{{vcodec=VP90,vb=2000,acodec=vorb,ab=128,channels=2}}:std{{access=file,mux=webm,dst={}}}",
                req.output_path
            ),
            "mp3_320" => format!(
                ":sout=#transcode{{vcodec=none,acodec=mp3,ab=320,channels=2,samplerate=44100}}:std{{access=file,mux=raw,dst={}}}",
                req.output_path
            ),
            "flac" => format!(
                ":sout=#transcode{{vcodec=none,acodec=flac,channels=2,samplerate=44100}}:std{{access=file,mux=raw,dst={}}}",
                req.output_path
            ),
            _ => return Err("Unsupported output profile".to_string()),
        };

        std::thread::spawn(move || {
            let _ = vlc_dir;
            let Ok(api) = LibVlcApi::load() else {
                let _ = app.emit(
                    "convert-progress",
                    ConvertProgress {
                        active: false,
                        progress: 0.0,
                        status: "error".to_string(),
                        output_path: req.output_path,
                        error: Some("Failed to load libvlc for transcoding".to_string()),
                    },
                );
                return;
            };

            unsafe {
                let args_c = [
                    CString::new("--ignore-config").unwrap(),
                    CString::new("--quiet").unwrap(),
                    CString::new("--no-sout-all").unwrap(),
                ];
                let argv: Vec<*const c_char> = args_c.iter().map(|s| s.as_ptr()).collect();
                let inst = (api.libvlc_new)(argv.len() as i32, argv.as_ptr());
                if inst.is_null() {
                    return;
                }
                let mp = (api.libvlc_media_player_new)(inst);
                let is_url = req.input_path.contains("://");
                let c_in = CString::new(req.input_path.clone()).unwrap_or_default();
                let media = if is_url {
                    (api.libvlc_media_new_location)(inst, c_in.as_ptr())
                } else {
                    (api.libvlc_media_new_path)(inst, c_in.as_ptr())
                };

                if media.is_null() || mp.is_null() {
                    if !mp.is_null() {
                        (api.libvlc_media_player_release)(mp);
                    }
                    (api.libvlc_release)(inst);
                    return;
                }

                let c_sout = CString::new(sout_opt).unwrap();
                (api.libvlc_media_add_option)(media, c_sout.as_ptr());
                (api.libvlc_media_player_set_media)(mp, media);
                (api.libvlc_media_release)(media);
                (api.libvlc_media_player_play)(mp);

                loop {
                    if cancel_flag.load(Ordering::SeqCst) {
                        (api.libvlc_media_player_stop)(mp);
                        let _ = app.emit(
                            "convert-progress",
                            ConvertProgress {
                                active: false,
                                progress: 0.0,
                                status: "cancelled".to_string(),
                                output_path: req.output_path.clone(),
                                error: None,
                            },
                        );
                        break;
                    }

                    let st = (api.libvlc_media_player_get_state)(mp);
                    let pos = (api.libvlc_media_player_get_position)(mp).clamp(0.0, 1.0);

                    if st == libvlc_state_t::Ended as i32 {
                        let _ = app.emit(
                            "convert-progress",
                            ConvertProgress {
                                active: false,
                                progress: 1.0,
                                status: "completed".to_string(),
                                output_path: req.output_path.clone(),
                                error: None,
                            },
                        );
                        break;
                    }
                    if st == libvlc_state_t::Error as i32 {
                        let _ = app.emit(
                            "convert-progress",
                            ConvertProgress {
                                active: false,
                                progress: pos,
                                status: "error".to_string(),
                                output_path: req.output_path.clone(),
                                error: Some("Transcode failed for this media/profile".to_string()),
                            },
                        );
                        break;
                    }

                    let _ = app.emit(
                        "convert-progress",
                        ConvertProgress {
                            active: true,
                            progress: pos,
                            status: "converting".to_string(),
                            output_path: req.output_path.clone(),
                            error: None,
                        },
                    );
                    std::thread::sleep(std::time::Duration::from_millis(250));
                }

                (api.libvlc_media_player_release)(mp);
                (api.libvlc_release)(inst);
            }
        });

        Ok(())
    }

    pub fn cancel_convert(&self) {
        self.convert_cancel.store(true, Ordering::SeqCst);
    }
}

fn idx_guard_ref(g: &Option<usize>) -> &Option<usize> {
    g
}

unsafe fn read_cstr_opt(ptr: *const c_char) -> Option<String> {
    if ptr.is_null() {
        None
    } else {
        Some(CStr::from_ptr(ptr).to_string_lossy().into_owned())
    }
}

unsafe fn read_meta(api: &LibVlcApi, media: *mut libvlc_media_t, meta: libvlc_meta_t) -> Option<String> {
    let ptr = (api.libvlc_media_get_meta)(media, meta);
    if ptr.is_null() {
        None
    } else {
        let s = CStr::from_ptr(ptr).to_string_lossy().into_owned();
        (api.libvlc_free)(ptr as *mut c_void);
        Some(s)
    }
}

unsafe fn read_track_descriptions(
    api: &LibVlcApi,
    head: *mut libvlc_track_description_t,
) -> Vec<TrackOption> {
    let mut out = Vec::new();
    let mut cur = head;
    while !cur.is_null() {
        let id = (*cur).i_id;
        let name = read_cstr_opt((*cur).psz_name).unwrap_or_else(|| format!("Track {id}"));
        out.push(TrackOption { id, name });
        cur = (*cur).p_next;
    }
    if !head.is_null() {
        (api.libvlc_track_description_list_release)(head);
    }
    out
}

fn normalize_codec(fourcc: &str) -> String {
    match fourcc.trim() {
        "H264" | "AVC1" => "H.264".to_string(),
        "HEVC" | "H265" | "HVC1" => "HEVC".to_string(),
        "AV01" => "AV1".to_string(),
        "VP90" => "VP9".to_string(),
        "MP4A" => "AAC".to_string(),
        "AC3" | "A52" => "Dolby AC3".to_string(),
        "EAC3" => "Dolby Atmos / E-AC3".to_string(),
        "FLAC" => "FLAC".to_string(),
        "MPGA" | "MP3" => "MP3".to_string(),
        "OPUS" => "Opus".to_string(),
        "VORB" => "Vorbis".to_string(),
        other => other.to_string(),
    }
}

fn display_name_from_target(target: &str) -> String {
    if target.is_empty() {
        return "VLC Media Player".to_string();
    }
    if let Some(last) = target.rsplit(['/', '\\']).next() {
        let clean = last.split('?').next().unwrap_or(last);
        if !clean.is_empty() {
            return clean.to_string();
        }
    }
    target.to_string()
}

fn is_audio_extension(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    [".flac", ".mp3", ".wav", ".ogg", ".opus", ".aac", ".m4a", ".wma", ".alac", ".aiff"]
        .iter()
        .any(|ext| lower.ends_with(ext))
}

fn path_to_file_uri(path: &str) -> String {
    if path.contains("://") {
        return path.to_string();
    }
    let normalized = path.replace('\\', "/");
    if normalized.starts_with('/') {
        format!("file://{normalized}")
    } else {
        format!("file:///{normalized}")
    }
}

fn format_ms_compact(ms: i64) -> String {
    if ms <= 0 {
        return "--:--".to_string();
    }
    let total_secs = ms / 1000;
    let h = total_secs / 3600;
    let m = (total_secs % 3600) / 60;
    let s = total_secs % 60;
    if h > 0 {
        format!("{h:02}:{m:02}:{s:02}")
    } else {
        format!("{m:02}:{s:02}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::persistence::parse_m3u_playlist;

    #[test]
    fn test_libvlc_controller_and_wav_playback() {
        let ctrl = VlcController::new();
        let initial = ctrl.snapshot();
        assert_eq!(initial.state, "idle");
        assert!(
            initial.vlc_version.starts_with("3.0."),
            "Expected VLC 3.0.x, got {}",
            initial.vlc_version
        );
        assert!(
            !initial.eq_presets.is_empty(),
            "Expected built-in equalizer presets from libvlc"
        );

        // Apply equalizer and preset
        let eq_snap = ctrl
            .set_equalizer(true, [2.0, 1.5, 0.0, -1.0, 0.5, 1.0, 2.0, 3.0, 2.5, 1.0])
            .expect("set_equalizer failed");
        assert!(eq_snap.eq_enabled);
        assert_eq!(eq_snap.eq_bands[0], 2.0);

        let preset_snap = ctrl.apply_equalizer_preset(0).expect("apply preset failed");
        assert!(preset_snap.eq_enabled);

        // Create a valid 1-second 44.1kHz mono PCM WAV in temp dir and test real playback
        let tmp_wav = std::env::temp_dir().join("vlc_alphine_test_tone.wav");
        let sample_rate: u32 = 44100;
        let num_samples: u32 = sample_rate;
        let data_size: u32 = num_samples * 2;
        let mut wav = Vec::with_capacity((44 + data_size) as usize);
        wav.extend_from_slice(b"RIFF");
        wav.extend_from_slice(&(36 + data_size).to_le_bytes());
        wav.extend_from_slice(b"WAVEfmt ");
        wav.extend_from_slice(&16u32.to_le_bytes());
        wav.extend_from_slice(&1u16.to_le_bytes()); // PCM
        wav.extend_from_slice(&1u16.to_le_bytes()); // mono
        wav.extend_from_slice(&sample_rate.to_le_bytes());
        wav.extend_from_slice(&(sample_rate * 2).to_le_bytes());
        wav.extend_from_slice(&2u16.to_le_bytes());
        wav.extend_from_slice(&16u16.to_le_bytes());
        wav.extend_from_slice(b"data");
        wav.extend_from_slice(&data_size.to_le_bytes());
        for i in 0..num_samples {
            let sample = ((i as f32 * 440.0 * 2.0 * std::f32::consts::PI / sample_rate as f32).sin()
                * 1000.0) as i16;
            wav.extend_from_slice(&sample.to_le_bytes());
        }
        std::fs::write(&tmp_wav, wav).expect("write test wav");

        let play_snap = ctrl
            .open_media(
                tmp_wav.to_string_lossy().into_owned(),
                Some("Test Tone".to_string()),
                Some("audio".to_string()),
                None,
            )
            .expect("open_media failed");
        assert_eq!(play_snap.title, "Test Tone");

        std::thread::sleep(std::time::Duration::from_millis(250));
        let active = ctrl.set_volume(140).expect("set_volume failed");
        assert_eq!(active.volume, 140);
        let rated = ctrl.set_rate(1.5).expect("set_rate failed");
        assert!((rated.rate - 1.5).abs() < 0.1);
        let delayed = ctrl.set_audio_delay_ms(20).expect("set_audio_delay_ms failed");
        assert_eq!(delayed.audio_delay_ms, 20);

        let stopped = ctrl.stop().expect("stop failed");
        assert!(stopped.state == "stopped" || stopped.state == "idle");
        let _ = std::fs::remove_file(tmp_wav);
    }

    #[test]
    fn test_m3u_playlist_parser() {
        let m3u = "#EXTM3U\n#EXTINF:-1 group-title=\"News\",Sample Live TV\nhttps://example.com/live.m3u8\n#EXTINF:-1 group-title=\"Radio\" radio=\"true\",Chill FM\nhttps://example.com/chill.mp3\n";
        let channels = parse_m3u_playlist(m3u);
        assert_eq!(channels.len(), 2);
        assert_eq!(channels[0].name, "Sample Live TV");
        assert_eq!(channels[0].group, "News");
        assert!(!channels[0].is_radio);
        assert_eq!(channels[1].name, "Chill FM");
        assert!(channels[1].is_radio);
    }
}

