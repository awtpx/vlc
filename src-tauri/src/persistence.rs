use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecentMediaItem {
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub path_or_url: String,
    pub media_kind: String, // "video" | "audio" | "stream" | "disc"
    pub badge: String,      // e.g. "4K HDR", "1080p", "IPTV", "FLAC"
    pub position_ms: i64,
    pub duration_ms: i64,
    pub is_live: bool,
    pub thumbnail_path: Option<String>,
    pub gradient: String,
    pub last_played_epoch: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistEntry {
    pub id: String,
    pub title: String,
    pub path_or_url: String,
    pub duration_ms: i64,
    pub media_kind: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IptvChannel {
    pub id: String,
    pub name: String,
    pub group: String,
    pub url: String,
    pub logo: Option<String>,
    pub is_radio: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub hardware_acceleration: bool,
    pub default_volume: i32,
    pub max_volume_boost: i32,
    pub skip_seconds: i64,
    pub auto_load_subtitles: bool,
    pub resume_playback: bool,
    pub network_caching_ms: i32,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            hardware_acceleration: true,
            default_volume: 100,
            max_volume_boost: 200,
            skip_seconds: 10,
            auto_load_subtitles: true,
            resume_playback: true,
            network_caching_ms: 1000,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PersistedState {
    pub recents: Vec<RecentMediaItem>,
    pub recent_urls: Vec<String>,
    pub iptv_channels: Vec<IptvChannel>,
    pub settings: AppSettings,
    pub eq_bands: [f32; 10],
    pub eq_enabled: bool,
}

impl Default for PersistedState {
    fn default() -> Self {
        Self {
            recents: Vec::new(),
            recent_urls: vec![
                "https://test-streams.mux.dev/x36xhzz/x36xhzz.m3u8".to_string(),
                "https://commondatastorage.googleapis.com/gtv-videos-bucket/sample/BigBuckBunny.mp4".to_string(),
            ],
            iptv_channels: default_iptv_channels(),
            settings: AppSettings::default(),
            eq_bands: [0.0; 10],
            eq_enabled: false,
        }
    }
}

pub fn default_iptv_channels() -> Vec<IptvChannel> {
    vec![
        IptvChannel {
            id: "hls-bbb".to_string(),
            name: "Big Buck Bunny (4K/1080p HLS Test)".to_string(),
            group: "Sample Streams".to_string(),
            url: "https://test-streams.mux.dev/x36xhzz/x36xhzz.m3u8".to_string(),
            logo: None,
            is_radio: false,
        },
        IptvChannel {
            id: "hls-sintel".to_string(),
            name: "Tears of Steel (Open Movie HLS)".to_string(),
            group: "Sample Streams".to_string(),
            url: "https://demo.unified-streaming.com/k8s/features/stable/video/tears-of-steel/tears-of-steel.ism/.m3u8".to_string(),
            logo: None,
            is_radio: false,
        },
        IptvChannel {
            id: "radio-groovesalad".to_string(),
            name: "SomaFM — Groove Salad (Ambient)".to_string(),
            group: "Internet Radio".to_string(),
            url: "https://ice1.somafm.com/groovesalad-256-mp3".to_string(),
            logo: None,
            is_radio: true,
        },
        IptvChannel {
            id: "radio-defcon".to_string(),
            name: "SomaFM — DEF CON Radio".to_string(),
            group: "Internet Radio".to_string(),
            url: "https://ice1.somafm.com/defcon-256-mp3".to_string(),
            logo: None,
            is_radio: true,
        },
        IptvChannel {
            id: "radio-dronezone".to_string(),
            name: "SomaFM — Drone Zone (Space Ambient)".to_string(),
            group: "Internet Radio".to_string(),
            url: "https://ice1.somafm.com/dronezone-256-mp3".to_string(),
            logo: None,
            is_radio: true,
        },
        IptvChannel {
            id: "radio-swissjazz".to_string(),
            name: "Radio Swiss Jazz".to_string(),
            group: "Internet Radio".to_string(),
            url: "https://stream.srg-ssr.ch/m/rsj/mp3_128".to_string(),
            logo: None,
            is_radio: true,
        },
    ]
}

pub fn app_data_dir() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir());
    let dir = base.join("vlc-alphine");
    let _ = fs::create_dir_all(&dir);
    let _ = fs::create_dir_all(dir.join("thumbnails"));
    dir
}

pub fn state_file_path() -> PathBuf {
    app_data_dir().join("state.json")
}

pub fn thumbnails_dir() -> PathBuf {
    let dir = app_data_dir().join("thumbnails");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn load_state() -> PersistedState {
    let path = state_file_path();
    if let Ok(raw) = fs::read_to_string(&path) {
        if let Ok(mut parsed) = serde_json::from_str::<PersistedState>(&raw) {
            if parsed.iptv_channels.is_empty() {
                parsed.iptv_channels = default_iptv_channels();
            }
            return parsed;
        }
    }
    PersistedState::default()
}

pub fn save_state(state: &PersistedState) {
    let path = state_file_path();
    if let Ok(json) = serde_json::to_string_pretty(state) {
        let _ = fs::write(path, json);
    }
}

pub fn parse_m3u_playlist(content: &str) -> Vec<IptvChannel> {
    let mut channels = Vec::new();
    let mut current_name: Option<String> = None;
    let mut current_group = "Imported".to_string();
    let mut current_logo: Option<String> = None;
    let mut current_is_radio = false;

    for raw_line in content.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        if let Some(info) = line.strip_prefix("#EXTINF:") {
            current_group = extract_attr(info, "group-title").unwrap_or_else(|| "Imported".to_string());
            current_logo = extract_attr(info, "tvg-logo");
            current_is_radio = info.to_ascii_lowercase().contains("radio=\"true\"")
                || current_group.to_ascii_lowercase().contains("radio");
            let name = info
                .rsplit_once(',')
                .map(|(_, right)| right.trim().to_string())
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "Unnamed Channel".to_string());
            current_name = Some(name);
        } else if !line.starts_with('#') {
            let name = current_name
                .take()
                .unwrap_or_else(|| {
                    Path::new(line)
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or(line)
                        .to_string()
                });
            let id = format!("m3u-{:x}", fnv1a_hash(line));
            channels.push(IptvChannel {
                id,
                name,
                group: current_group.clone(),
                url: line.to_string(),
                logo: current_logo.take(),
                is_radio: current_is_radio,
            });
            current_is_radio = false;
        }
    }
    channels
}

fn extract_attr(line: &str, attr: &str) -> Option<String> {
    let needle = format!("{attr}=\"");
    let start = line.find(&needle)? + needle.len();
    let rest = &line[start..];
    let end = rest.find('"')?;
    let val = rest[..end].trim();
    if val.is_empty() {
        None
    } else {
        Some(val.to_string())
    }
}

pub fn fnv1a_hash(s: &str) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for b in s.as_bytes() {
        hash ^= *b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DriveInfo {
    pub letter: String,
    pub label: String,
    pub drive_type: String,
    pub mrl: String,
}

#[cfg(windows)]
pub fn detect_optical_and_removable_drives() -> Vec<DriveInfo> {
    use std::os::windows::ffi::OsStringExt;
    use windows_sys::Win32::Storage::FileSystem::{GetDriveTypeW, GetLogicalDrives, GetVolumeInformationW};

    let mut result = Vec::new();
    let mask = unsafe { GetLogicalDrives() };
    for i in 0..26u32 {
        if (mask & (1 << i)) == 0 {
            continue;
        }
        let letter_char = (b'A' + i as u8) as char;
        let root_str = format!("{letter_char}:\\");
        let wide_root: Vec<u16> = root_str.encode_utf16().chain(std::iter::once(0)).collect();
        let dtype = unsafe { GetDriveTypeW(wide_root.as_ptr()) };
        // 5 = DRIVE_CDROM, 2 = DRIVE_REMOVABLE, 3 = DRIVE_FIXED
        let kind_label = match dtype {
            5 => "Optical / DVD / Blu-ray",
            2 => "Removable Drive",
            _ => continue,
        };
        let mut vol_name = [0u16; 128];
        let ok = unsafe {
            GetVolumeInformationW(
                wide_root.as_ptr(),
                vol_name.as_mut_ptr(),
                vol_name.len() as u32,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                0,
            )
        };
        let label = if ok != 0 {
            let len = vol_name.iter().position(|&c| c == 0).unwrap_or(0);
            let s = std::ffi::OsString::from_wide(&vol_name[..len])
                .to_string_lossy()
                .into_owned();
            if s.is_empty() {
                kind_label.to_string()
            } else {
                s
            }
        } else {
            format!("{kind_label} (Empty)")
        };

        let mrl = if dtype == 5 {
            format!("dvd:///{letter_char}:/")
        } else {
            root_str.clone()
        };

        result.push(DriveInfo {
            letter: format!("{letter_char}:"),
            label,
            drive_type: kind_label.to_string(),
            mrl,
        });
    }
    result
}

#[cfg(not(windows))]
pub fn detect_optical_and_removable_drives() -> Vec<DriveInfo> {
    Vec::new()
}
