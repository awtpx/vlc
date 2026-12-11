#![allow(non_camel_case_types, non_upper_case_globals, dead_code)]

use std::ffi::{c_char, c_int, c_uint, c_void, CStr};
use std::mem::ManuallyDrop;
use std::path::{Path, PathBuf};
use libloading::{Library, Symbol};

#[repr(C)]
pub struct libvlc_instance_t {
    _private: [u8; 0],
}

#[repr(C)]
pub struct libvlc_media_t {
    _private: [u8; 0],
}

#[repr(C)]
pub struct libvlc_media_player_t {
    _private: [u8; 0],
}

#[repr(C)]
pub struct libvlc_event_manager_t {
    _private: [u8; 0],
}

#[repr(C)]
pub struct libvlc_equalizer_t {
    _private: [u8; 0],
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum libvlc_meta_t {
    Title = 0,
    Artist = 1,
    Genre = 2,
    Copyright = 3,
    Album = 4,
    TrackNumber = 5,
    Description = 6,
    Rating = 7,
    Date = 8,
    Setting = 9,
    URL = 10,
    Language = 11,
    NowPlaying = 12,
    Publisher = 13,
    EncodedBy = 14,
    ArtworkURL = 15,
    TrackID = 16,
    TrackTotal = 17,
    Director = 18,
    Season = 19,
    Episode = 20,
    ShowName = 21,
    Actors = 22,
    AlbumArtist = 23,
    DiscNumber = 24,
    DiscTotal = 25,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum libvlc_state_t {
    NothingSpecial = 0,
    Opening = 1,
    Buffering = 2,
    Playing = 3,
    Paused = 4,
    Stopped = 5,
    Ended = 6,
    Error = 7,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum libvlc_track_type_t {
    Unknown = -1,
    Audio = 0,
    Video = 1,
    Text = 2,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct libvlc_media_stats_t {
    pub i_read_bytes: c_int,
    pub f_input_bitrate: f32,
    pub i_demux_read_bytes: c_int,
    pub f_demux_bitrate: f32,
    pub i_demux_corrupted: c_int,
    pub i_demux_discontinuity: c_int,
    pub i_decoded_video: c_int,
    pub i_decoded_audio: c_int,
    pub i_displayed_pictures: c_int,
    pub i_lost_pictures: c_int,
    pub i_played_abuffers: c_int,
    pub i_lost_abuffers: c_int,
    pub i_sent_packets: c_int,
    pub i_sent_bytes: c_int,
    pub f_send_bitrate: f32,
}

#[repr(C)]
pub struct libvlc_audio_track_t {
    pub i_channels: c_uint,
    pub i_rate: c_uint,
}

#[repr(C)]
pub struct libvlc_video_viewpoint_t {
    pub f_yaw: f32,
    pub f_pitch: f32,
    pub f_roll: f32,
    pub f_field_of_view: f32,
}

#[repr(C)]
pub struct libvlc_video_track_t {
    pub i_height: c_uint,
    pub i_width: c_uint,
    pub i_sar_num: c_uint,
    pub i_sar_den: c_uint,
    pub i_frame_rate_num: c_uint,
    pub i_frame_rate_den: c_uint,
    pub i_orientation: c_int,
    pub i_projection: c_int,
    pub pose: libvlc_video_viewpoint_t,
}

#[repr(C)]
pub struct libvlc_subtitle_track_t {
    pub psz_encoding: *mut c_char,
}

#[repr(C)]
pub union libvlc_media_track_u {
    pub audio: *mut libvlc_audio_track_t,
    pub video: *mut libvlc_video_track_t,
    pub subtitle: *mut libvlc_subtitle_track_t,
}

#[repr(C)]
pub struct libvlc_media_track_t {
    pub i_codec: u32,
    pub i_original_fourcc: u32,
    pub i_id: c_int,
    pub i_type: libvlc_track_type_t,
    pub i_profile: c_int,
    pub i_level: c_int,
    pub u: libvlc_media_track_u,
    pub i_bitrate: c_uint,
    pub psz_language: *mut c_char,
    pub psz_description: *mut c_char,
}

#[repr(C)]
pub struct libvlc_track_description_t {
    pub i_id: c_int,
    pub psz_name: *mut c_char,
    pub p_next: *mut libvlc_track_description_t,
}

#[repr(C)]
pub struct libvlc_audio_output_device_t {
    pub p_next: *mut libvlc_audio_output_device_t,
    pub psz_device: *mut c_char,
    pub psz_description: *mut c_char,
}

#[repr(C)]
pub struct libvlc_event_t {
    pub r#type: c_int,
    pub p_obj: *mut c_void,
    pub u: [u8; 32],
}

pub const libvlc_MediaPlayerMediaChanged: c_int = 0x100;
pub const libvlc_MediaPlayerOpening: c_int = 0x102;
pub const libvlc_MediaPlayerBuffering: c_int = 0x103;
pub const libvlc_MediaPlayerPlaying: c_int = 0x104;
pub const libvlc_MediaPlayerPaused: c_int = 0x105;
pub const libvlc_MediaPlayerStopped: c_int = 0x106;
pub const libvlc_MediaPlayerEndReached: c_int = 0x109;
pub const libvlc_MediaPlayerEncounteredError: c_int = 0x10a;
pub const libvlc_MediaPlayerTimeChanged: c_int = 0x10b;
pub const libvlc_MediaPlayerPositionChanged: c_int = 0x10c;
pub const libvlc_MediaPlayerLengthChanged: c_int = 0x111;
pub const libvlc_MediaPlayerVout: c_int = 0x112;

pub const libvlc_media_parse_local: c_int = 0x00;
pub const libvlc_media_parse_network: c_int = 0x01;
pub const libvlc_media_fetch_local: c_int = 0x02;

pub const libvlc_media_slave_type_subtitle: c_int = 0;
pub const libvlc_media_slave_type_audio: c_int = 1;

pub type LibvlcCallback = unsafe extern "C" fn(p_event: *const libvlc_event_t, p_data: *mut c_void);

pub struct LibVlcApi {
    _vlc_lib: ManuallyDrop<Library>,
    _core_lib: Option<ManuallyDrop<Library>>,
    pub vlc_dir: PathBuf,
    pub version: String,

    pub libvlc_new: unsafe extern "C" fn(c_int, *const *const c_char) -> *mut libvlc_instance_t,
    pub libvlc_release: unsafe extern "C" fn(*mut libvlc_instance_t),
    pub libvlc_get_version: unsafe extern "C" fn() -> *const c_char,
    pub libvlc_free: unsafe extern "C" fn(*mut c_void),
    pub libvlc_errmsg: unsafe extern "C" fn() -> *const c_char,

    pub libvlc_media_new_path: unsafe extern "C" fn(*mut libvlc_instance_t, *const c_char) -> *mut libvlc_media_t,
    pub libvlc_media_new_location: unsafe extern "C" fn(*mut libvlc_instance_t, *const c_char) -> *mut libvlc_media_t,
    pub libvlc_media_release: unsafe extern "C" fn(*mut libvlc_media_t),
    pub libvlc_media_add_option: unsafe extern "C" fn(*mut libvlc_media_t, *const c_char),
    pub libvlc_media_parse_with_options: unsafe extern "C" fn(*mut libvlc_media_t, c_int, c_int) -> c_int,
    pub libvlc_media_get_duration: unsafe extern "C" fn(*mut libvlc_media_t) -> i64,
    pub libvlc_media_get_meta: unsafe extern "C" fn(*mut libvlc_media_t, libvlc_meta_t) -> *mut c_char,
    pub libvlc_media_get_stats: unsafe extern "C" fn(*mut libvlc_media_t, *mut libvlc_media_stats_t) -> c_int,
    pub libvlc_media_tracks_get: unsafe extern "C" fn(*mut libvlc_media_t, *mut *mut *mut libvlc_media_track_t) -> c_uint,
    pub libvlc_media_tracks_release: unsafe extern "C" fn(*mut *mut libvlc_media_track_t, c_uint),

    pub libvlc_media_player_new: unsafe extern "C" fn(*mut libvlc_instance_t) -> *mut libvlc_media_player_t,
    pub libvlc_media_player_release: unsafe extern "C" fn(*mut libvlc_media_player_t),
    pub libvlc_media_player_set_media: unsafe extern "C" fn(*mut libvlc_media_player_t, *mut libvlc_media_t),
    pub libvlc_media_player_get_media: unsafe extern "C" fn(*mut libvlc_media_player_t) -> *mut libvlc_media_t,
    pub libvlc_media_player_event_manager: unsafe extern "C" fn(*mut libvlc_media_player_t) -> *mut libvlc_event_manager_t,
    pub libvlc_event_attach: unsafe extern "C" fn(*mut libvlc_event_manager_t, c_int, LibvlcCallback, *mut c_void) -> c_int,
    pub libvlc_event_detach: unsafe extern "C" fn(*mut libvlc_event_manager_t, c_int, LibvlcCallback, *mut c_void),

    pub libvlc_media_player_set_hwnd: unsafe extern "C" fn(*mut libvlc_media_player_t, *mut c_void),
    pub libvlc_media_player_play: unsafe extern "C" fn(*mut libvlc_media_player_t) -> c_int,
    pub libvlc_media_player_set_pause: unsafe extern "C" fn(*mut libvlc_media_player_t, c_int),
    pub libvlc_media_player_pause: unsafe extern "C" fn(*mut libvlc_media_player_t),
    pub libvlc_media_player_stop: unsafe extern "C" fn(*mut libvlc_media_player_t),
    pub libvlc_media_player_get_state: unsafe extern "C" fn(*mut libvlc_media_player_t) -> c_int,
    pub libvlc_media_player_is_playing: unsafe extern "C" fn(*mut libvlc_media_player_t) -> c_int,
    pub libvlc_media_player_get_length: unsafe extern "C" fn(*mut libvlc_media_player_t) -> i64,
    pub libvlc_media_player_get_time: unsafe extern "C" fn(*mut libvlc_media_player_t) -> i64,
    pub libvlc_media_player_set_time: unsafe extern "C" fn(*mut libvlc_media_player_t, i64),
    pub libvlc_media_player_get_position: unsafe extern "C" fn(*mut libvlc_media_player_t) -> f32,
    pub libvlc_media_player_set_position: unsafe extern "C" fn(*mut libvlc_media_player_t, f32),
    pub libvlc_media_player_set_rate: unsafe extern "C" fn(*mut libvlc_media_player_t, f32) -> c_int,
    pub libvlc_media_player_get_rate: unsafe extern "C" fn(*mut libvlc_media_player_t) -> f32,
    pub libvlc_media_player_get_chapter: unsafe extern "C" fn(*mut libvlc_media_player_t) -> c_int,
    pub libvlc_media_player_get_chapter_count: unsafe extern "C" fn(*mut libvlc_media_player_t) -> c_int,
    pub libvlc_media_player_set_chapter: unsafe extern "C" fn(*mut libvlc_media_player_t, c_int),
    pub libvlc_media_player_add_slave: unsafe extern "C" fn(*mut libvlc_media_player_t, c_int, *const c_char, bool) -> c_int,

    pub libvlc_audio_get_volume: unsafe extern "C" fn(*mut libvlc_media_player_t) -> c_int,
    pub libvlc_audio_set_volume: unsafe extern "C" fn(*mut libvlc_media_player_t, c_int) -> c_int,
    pub libvlc_audio_get_mute: unsafe extern "C" fn(*mut libvlc_media_player_t) -> c_int,
    pub libvlc_audio_set_mute: unsafe extern "C" fn(*mut libvlc_media_player_t, c_int),
    pub libvlc_audio_get_track: unsafe extern "C" fn(*mut libvlc_media_player_t) -> c_int,
    pub libvlc_audio_set_track: unsafe extern "C" fn(*mut libvlc_media_player_t, c_int) -> c_int,
    pub libvlc_audio_get_track_description: unsafe extern "C" fn(*mut libvlc_media_player_t) -> *mut libvlc_track_description_t,
    pub libvlc_audio_get_delay: unsafe extern "C" fn(*mut libvlc_media_player_t) -> i64,
    pub libvlc_audio_set_delay: unsafe extern "C" fn(*mut libvlc_media_player_t, i64) -> c_int,
    pub libvlc_audio_output_device_enum: unsafe extern "C" fn(*mut libvlc_media_player_t) -> *mut libvlc_audio_output_device_t,
    pub libvlc_audio_output_device_list_release: unsafe extern "C" fn(*mut libvlc_audio_output_device_t),
    pub libvlc_audio_output_device_set: unsafe extern "C" fn(*mut libvlc_media_player_t, *const c_char, *const c_char),
    pub libvlc_audio_output_device_get: unsafe extern "C" fn(*mut libvlc_media_player_t) -> *mut c_char,

    pub libvlc_video_get_track: unsafe extern "C" fn(*mut libvlc_media_player_t) -> c_int,
    pub libvlc_video_set_track: unsafe extern "C" fn(*mut libvlc_media_player_t, c_int) -> c_int,
    pub libvlc_video_get_track_description: unsafe extern "C" fn(*mut libvlc_media_player_t) -> *mut libvlc_track_description_t,
    pub libvlc_video_get_spu: unsafe extern "C" fn(*mut libvlc_media_player_t) -> c_int,
    pub libvlc_video_set_spu: unsafe extern "C" fn(*mut libvlc_media_player_t, c_int) -> c_int,
    pub libvlc_video_get_spu_description: unsafe extern "C" fn(*mut libvlc_media_player_t) -> *mut libvlc_track_description_t,
    pub libvlc_video_get_spu_delay: unsafe extern "C" fn(*mut libvlc_media_player_t) -> i64,
    pub libvlc_video_set_spu_delay: unsafe extern "C" fn(*mut libvlc_media_player_t, i64) -> c_int,
    pub libvlc_video_set_aspect_ratio: unsafe extern "C" fn(*mut libvlc_media_player_t, *const c_char),
    pub libvlc_video_get_aspect_ratio: unsafe extern "C" fn(*mut libvlc_media_player_t) -> *mut c_char,
    pub libvlc_video_set_crop_geometry: unsafe extern "C" fn(*mut libvlc_media_player_t, *const c_char),
    pub libvlc_video_get_size: unsafe extern "C" fn(*mut libvlc_media_player_t, c_uint, *mut c_uint, *mut c_uint) -> c_int,
    pub libvlc_video_take_snapshot: unsafe extern "C" fn(*mut libvlc_media_player_t, c_uint, *const c_char, c_uint, c_uint) -> c_int,
    pub libvlc_video_set_mouse_input: unsafe extern "C" fn(*mut libvlc_media_player_t, c_uint),
    pub libvlc_video_set_key_input: unsafe extern "C" fn(*mut libvlc_media_player_t, c_uint),
    pub libvlc_track_description_list_release: unsafe extern "C" fn(*mut libvlc_track_description_t),

    pub libvlc_audio_equalizer_get_preset_count: unsafe extern "C" fn() -> c_uint,
    pub libvlc_audio_equalizer_get_preset_name: unsafe extern "C" fn(c_uint) -> *const c_char,
    pub libvlc_audio_equalizer_get_band_count: unsafe extern "C" fn() -> c_uint,
    pub libvlc_audio_equalizer_get_band_frequency: unsafe extern "C" fn(c_uint) -> f32,
    pub libvlc_audio_equalizer_new: unsafe extern "C" fn() -> *mut libvlc_equalizer_t,
    pub libvlc_audio_equalizer_new_from_preset: unsafe extern "C" fn(c_uint) -> *mut libvlc_equalizer_t,
    pub libvlc_audio_equalizer_release: unsafe extern "C" fn(*mut libvlc_equalizer_t),
    pub libvlc_audio_equalizer_set_preamp: unsafe extern "C" fn(*mut libvlc_equalizer_t, f32) -> c_int,
    pub libvlc_audio_equalizer_get_preamp: unsafe extern "C" fn(*mut libvlc_equalizer_t) -> f32,
    pub libvlc_audio_equalizer_set_amp_at_index: unsafe extern "C" fn(*mut libvlc_equalizer_t, f32, c_uint) -> c_int,
    pub libvlc_audio_equalizer_get_amp_at_index: unsafe extern "C" fn(*mut libvlc_equalizer_t, c_uint) -> f32,
    pub libvlc_media_player_set_equalizer: unsafe extern "C" fn(*mut libvlc_media_player_t, *mut libvlc_equalizer_t) -> c_int,
}

unsafe impl Send for LibVlcApi {}
unsafe impl Sync for LibVlcApi {}

fn candidate_vlc_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            dirs.push(parent.to_path_buf());
            dirs.push(parent.join("vlc"));
        }
    }
    if let Ok(env_path) = std::env::var("LIBVLC_PATH") {
        dirs.push(PathBuf::from(env_path));
    }
    dirs.push(PathBuf::from(r"C:\Program Files\VideoLAN\VLC"));
    dirs.push(PathBuf::from(r"C:\Program Files (x86)\VideoLAN\VLC"));
    dirs
}

#[cfg(windows)]
fn set_dll_search_dir(dir: &Path) {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::System::LibraryLoader::SetDllDirectoryW;
    let wide: Vec<u16> = dir.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
    unsafe {
        SetDllDirectoryW(wide.as_ptr());
    }
}

#[cfg(not(windows))]
fn set_dll_search_dir(_dir: &Path) {}

unsafe fn sym<T: Copy>(lib: &Library, name: &[u8]) -> Result<T, String> {
    let symbol: Symbol<T> = lib
        .get(name)
        .map_err(|e| format!("Missing libvlc symbol {}: {}", String::from_utf8_lossy(name), e))?;
    Ok(*symbol)
}

impl LibVlcApi {
    pub fn load() -> Result<Self, String> {
        let vlc_dir = candidate_vlc_dirs()
            .into_iter()
            .find(|d| d.join("libvlc.dll").exists())
            .ok_or_else(|| {
                "Could not locate libvlc.dll. Install VLC 3.0.x or place libvlc.dll + plugins next to the executable."
                    .to_string()
            })?;

        set_dll_search_dir(&vlc_dir);
        let plugins_dir = vlc_dir.join("plugins");
        if plugins_dir.exists() {
            std::env::set_var("VLC_PLUGIN_PATH", &plugins_dir);
        }

        let core_path = vlc_dir.join("libvlccore.dll");
        let core_lib = if core_path.exists() {
            Some(ManuallyDrop::new(
                unsafe { Library::new(&core_path) }
                    .map_err(|e| format!("Failed loading libvlccore.dll: {e}"))?,
            ))
        } else {
            None
        };

        let vlc_path = vlc_dir.join("libvlc.dll");
        let vlc_lib = ManuallyDrop::new(
            unsafe { Library::new(&vlc_path) }
                .map_err(|e| format!("Failed loading {}: {e}", vlc_path.display()))?,
        );

        unsafe {
            let libvlc_get_version: unsafe extern "C" fn() -> *const c_char = sym(&vlc_lib, b"libvlc_get_version\0")?;
            let ver_ptr = libvlc_get_version();
            let version = if ver_ptr.is_null() {
                "unknown".to_string()
            } else {
                CStr::from_ptr(ver_ptr).to_string_lossy().into_owned()
            };

            Ok(Self {
                _core_lib: core_lib,
                vlc_dir,
                version,
                libvlc_new: sym(&vlc_lib, b"libvlc_new\0")?,
                libvlc_release: sym(&vlc_lib, b"libvlc_release\0")?,
                libvlc_get_version,
                libvlc_free: sym(&vlc_lib, b"libvlc_free\0")?,
                libvlc_errmsg: sym(&vlc_lib, b"libvlc_errmsg\0")?,
                libvlc_media_new_path: sym(&vlc_lib, b"libvlc_media_new_path\0")?,
                libvlc_media_new_location: sym(&vlc_lib, b"libvlc_media_new_location\0")?,
                libvlc_media_release: sym(&vlc_lib, b"libvlc_media_release\0")?,
                libvlc_media_add_option: sym(&vlc_lib, b"libvlc_media_add_option\0")?,
                libvlc_media_parse_with_options: sym(&vlc_lib, b"libvlc_media_parse_with_options\0")?,
                libvlc_media_get_duration: sym(&vlc_lib, b"libvlc_media_get_duration\0")?,
                libvlc_media_get_meta: sym(&vlc_lib, b"libvlc_media_get_meta\0")?,
                libvlc_media_get_stats: sym(&vlc_lib, b"libvlc_media_get_stats\0")?,
                libvlc_media_tracks_get: sym(&vlc_lib, b"libvlc_media_tracks_get\0")?,
                libvlc_media_tracks_release: sym(&vlc_lib, b"libvlc_media_tracks_release\0")?,
                libvlc_media_player_new: sym(&vlc_lib, b"libvlc_media_player_new\0")?,
                libvlc_media_player_release: sym(&vlc_lib, b"libvlc_media_player_release\0")?,
                libvlc_media_player_set_media: sym(&vlc_lib, b"libvlc_media_player_set_media\0")?,
                libvlc_media_player_get_media: sym(&vlc_lib, b"libvlc_media_player_get_media\0")?,
                libvlc_media_player_event_manager: sym(&vlc_lib, b"libvlc_media_player_event_manager\0")?,
                libvlc_event_attach: sym(&vlc_lib, b"libvlc_event_attach\0")?,
                libvlc_event_detach: sym(&vlc_lib, b"libvlc_event_detach\0")?,
                libvlc_media_player_set_hwnd: sym(&vlc_lib, b"libvlc_media_player_set_hwnd\0")?,
                libvlc_media_player_play: sym(&vlc_lib, b"libvlc_media_player_play\0")?,
                libvlc_media_player_set_pause: sym(&vlc_lib, b"libvlc_media_player_set_pause\0")?,
                libvlc_media_player_pause: sym(&vlc_lib, b"libvlc_media_player_pause\0")?,
                libvlc_media_player_stop: sym(&vlc_lib, b"libvlc_media_player_stop\0")?,
                libvlc_media_player_get_state: sym(&vlc_lib, b"libvlc_media_player_get_state\0")?,
                libvlc_media_player_is_playing: sym(&vlc_lib, b"libvlc_media_player_is_playing\0")?,
                libvlc_media_player_get_length: sym(&vlc_lib, b"libvlc_media_player_get_length\0")?,
                libvlc_media_player_get_time: sym(&vlc_lib, b"libvlc_media_player_get_time\0")?,
                libvlc_media_player_set_time: sym(&vlc_lib, b"libvlc_media_player_set_time\0")?,
                libvlc_media_player_get_position: sym(&vlc_lib, b"libvlc_media_player_get_position\0")?,
                libvlc_media_player_set_position: sym(&vlc_lib, b"libvlc_media_player_set_position\0")?,
                libvlc_media_player_set_rate: sym(&vlc_lib, b"libvlc_media_player_set_rate\0")?,
                libvlc_media_player_get_rate: sym(&vlc_lib, b"libvlc_media_player_get_rate\0")?,
                libvlc_media_player_get_chapter: sym(&vlc_lib, b"libvlc_media_player_get_chapter\0")?,
                libvlc_media_player_get_chapter_count: sym(&vlc_lib, b"libvlc_media_player_get_chapter_count\0")?,
                libvlc_media_player_set_chapter: sym(&vlc_lib, b"libvlc_media_player_set_chapter\0")?,
                libvlc_media_player_add_slave: sym(&vlc_lib, b"libvlc_media_player_add_slave\0")?,
                libvlc_audio_get_volume: sym(&vlc_lib, b"libvlc_audio_get_volume\0")?,
                libvlc_audio_set_volume: sym(&vlc_lib, b"libvlc_audio_set_volume\0")?,
                libvlc_audio_get_mute: sym(&vlc_lib, b"libvlc_audio_get_mute\0")?,
                libvlc_audio_set_mute: sym(&vlc_lib, b"libvlc_audio_set_mute\0")?,
                libvlc_audio_get_track: sym(&vlc_lib, b"libvlc_audio_get_track\0")?,
                libvlc_audio_set_track: sym(&vlc_lib, b"libvlc_audio_set_track\0")?,
                libvlc_audio_get_track_description: sym(&vlc_lib, b"libvlc_audio_get_track_description\0")?,
                libvlc_audio_get_delay: sym(&vlc_lib, b"libvlc_audio_get_delay\0")?,
                libvlc_audio_set_delay: sym(&vlc_lib, b"libvlc_audio_set_delay\0")?,
                libvlc_audio_output_device_enum: sym(&vlc_lib, b"libvlc_audio_output_device_enum\0")?,
                libvlc_audio_output_device_list_release: sym(&vlc_lib, b"libvlc_audio_output_device_list_release\0")?,
                libvlc_audio_output_device_set: sym(&vlc_lib, b"libvlc_audio_output_device_set\0")?,
                libvlc_audio_output_device_get: sym(&vlc_lib, b"libvlc_audio_output_device_get\0")?,
                libvlc_video_get_track: sym(&vlc_lib, b"libvlc_video_get_track\0")?,
                libvlc_video_set_track: sym(&vlc_lib, b"libvlc_video_set_track\0")?,
                libvlc_video_get_track_description: sym(&vlc_lib, b"libvlc_video_get_track_description\0")?,
                libvlc_video_get_spu: sym(&vlc_lib, b"libvlc_video_get_spu\0")?,
                libvlc_video_set_spu: sym(&vlc_lib, b"libvlc_video_set_spu\0")?,
                libvlc_video_get_spu_description: sym(&vlc_lib, b"libvlc_video_get_spu_description\0")?,
                libvlc_video_get_spu_delay: sym(&vlc_lib, b"libvlc_video_get_spu_delay\0")?,
                libvlc_video_set_spu_delay: sym(&vlc_lib, b"libvlc_video_set_spu_delay\0")?,
                libvlc_video_set_aspect_ratio: sym(&vlc_lib, b"libvlc_video_set_aspect_ratio\0")?,
                libvlc_video_get_aspect_ratio: sym(&vlc_lib, b"libvlc_video_get_aspect_ratio\0")?,
                libvlc_video_set_crop_geometry: sym(&vlc_lib, b"libvlc_video_set_crop_geometry\0")?,
                libvlc_video_get_size: sym(&vlc_lib, b"libvlc_video_get_size\0")?,
                libvlc_video_take_snapshot: sym(&vlc_lib, b"libvlc_video_take_snapshot\0")?,
                libvlc_video_set_mouse_input: sym(&vlc_lib, b"libvlc_video_set_mouse_input\0")?,
                libvlc_video_set_key_input: sym(&vlc_lib, b"libvlc_video_set_key_input\0")?,
                libvlc_track_description_list_release: sym(&vlc_lib, b"libvlc_track_description_list_release\0")?,
                libvlc_audio_equalizer_get_preset_count: sym(&vlc_lib, b"libvlc_audio_equalizer_get_preset_count\0")?,
                libvlc_audio_equalizer_get_preset_name: sym(&vlc_lib, b"libvlc_audio_equalizer_get_preset_name\0")?,
                libvlc_audio_equalizer_get_band_count: sym(&vlc_lib, b"libvlc_audio_equalizer_get_band_count\0")?,
                libvlc_audio_equalizer_get_band_frequency: sym(&vlc_lib, b"libvlc_audio_equalizer_get_band_frequency\0")?,
                libvlc_audio_equalizer_new: sym(&vlc_lib, b"libvlc_audio_equalizer_new\0")?,
                libvlc_audio_equalizer_new_from_preset: sym(&vlc_lib, b"libvlc_audio_equalizer_new_from_preset\0")?,
                libvlc_audio_equalizer_release: sym(&vlc_lib, b"libvlc_audio_equalizer_release\0")?,
                libvlc_audio_equalizer_set_preamp: sym(&vlc_lib, b"libvlc_audio_equalizer_set_preamp\0")?,
                libvlc_audio_equalizer_get_preamp: sym(&vlc_lib, b"libvlc_audio_equalizer_get_preamp\0")?,
                libvlc_audio_equalizer_set_amp_at_index: sym(&vlc_lib, b"libvlc_audio_equalizer_set_amp_at_index\0")?,
                libvlc_audio_equalizer_get_amp_at_index: sym(&vlc_lib, b"libvlc_audio_equalizer_get_amp_at_index\0")?,
                libvlc_media_player_set_equalizer: sym(&vlc_lib, b"libvlc_media_player_set_equalizer\0")?,
                _vlc_lib: vlc_lib,
            })
        }
    }
}

pub fn fourcc_to_string(fourcc: u32) -> String {
    let bytes = fourcc.to_le_bytes();
    let s: String = bytes
        .iter()
        .map(|&b| if b.is_ascii_graphic() || b == b' ' { b as char } else { '?' })
        .collect();
    s.trim().to_uppercase()
}
