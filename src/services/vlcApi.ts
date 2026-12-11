import { invoke } from "@tauri-apps/api/core";
import { listen, UnlistenFn } from "@tauri-apps/api/event";
import type {
  AppSettings,
  ConvertProgress,
  ConvertRequest,
  DriveInfo,
  PersistedState,
  PlayerSnapshot,
  PlaylistPayload,
} from "../types/vlc";

export const vlcApi = {
  getPlayerState: () => invoke<PlayerSnapshot>("get_player_state"),
  openMedia: (
    pathOrUrl: string,
    titleHint?: string,
    mediaKind?: string,
    startTimeMs?: number
  ) =>
    invoke<PlayerSnapshot>("open_media", {
      pathOrUrl,
      titleHint: titleHint ?? null,
      mediaKind: mediaKind ?? null,
      startTimeMs: startTimeMs ?? null,
    }),
  togglePlayPause: () => invoke<PlayerSnapshot>("toggle_play_pause"),
  setPaused: (paused: boolean) => invoke<PlayerSnapshot>("set_paused", { paused }),
  stopPlayback: () => invoke<PlayerSnapshot>("stop_playback"),
  seekTime: (timeMs: number) => invoke<PlayerSnapshot>("seek_time", { timeMs }),
  seekRelative: (deltaMs: number) => invoke<PlayerSnapshot>("seek_relative", { deltaMs }),
  seekPosition: (position: number) => invoke<PlayerSnapshot>("seek_position", { position }),
  setRate: (rate: number) => invoke<PlayerSnapshot>("set_rate", { rate }),
  setVolume: (volume: number) => invoke<PlayerSnapshot>("set_volume", { volume }),
  toggleMute: () => invoke<PlayerSnapshot>("toggle_mute"),
  setAudioTrack: (trackId: number) => invoke<PlayerSnapshot>("set_audio_track", { trackId }),
  setVideoTrack: (trackId: number) => invoke<PlayerSnapshot>("set_video_track", { trackId }),
  setSubtitleTrack: (trackId: number) => invoke<PlayerSnapshot>("set_subtitle_track", { trackId }),
  addSubtitleFile: (path: string) => invoke<PlayerSnapshot>("add_subtitle_file", { path }),
  setAudioDelay: (delayMs: number) => invoke<PlayerSnapshot>("set_audio_delay", { delayMs }),
  setSubtitleDelay: (delayMs: number) => invoke<PlayerSnapshot>("set_subtitle_delay", { delayMs }),
  setAspectRatio: (aspect: string) => invoke<PlayerSnapshot>("set_aspect_ratio", { aspect }),
  setAudioDevice: (deviceId: string) => invoke<PlayerSnapshot>("set_audio_device", { deviceId }),
  setChapter: (chapter: number) => invoke<PlayerSnapshot>("set_chapter", { chapter }),
  takeSnapshot: () => invoke<string>("take_snapshot"),
  setEqualizer: (enabled: boolean, bands: number[]) =>
    invoke<PlayerSnapshot>("set_equalizer", { enabled, bands }),
  applyEqualizerPreset: (presetIndex: number) =>
    invoke<PlayerSnapshot>("apply_equalizer_preset", { presetIndex }),
  setVideoViewport: (
    x: number,
    y: number,
    width: number,
    height: number,
    visible: boolean,
    fullscreen: boolean
  ) =>
    invoke<void>("set_video_viewport", {
      x: Math.round(x),
      y: Math.round(y),
      width: Math.round(width),
      height: Math.round(height),
      visible,
      fullscreen,
    }),
  getPersistedState: () => invoke<PersistedState>("get_persisted_state"),
  removeRecent: (id: string) => invoke<PersistedState>("remove_recent", { id }),
  clearRecents: () => invoke<PersistedState>("clear_recents"),
  updateSettings: (settings: AppSettings) => invoke<PersistedState>("update_settings", { settings }),
  fetchM3uPlaylist: (source: string, replace: boolean) =>
    invoke<PersistedState>("fetch_m3u_playlist", { source, replace }),
  detectDrives: () => invoke<DriveInfo[]>("detect_drives"),
  getPlaylist: () => invoke<PlaylistPayload>("get_playlist"),
  addToPlaylist: (paths: string[]) => invoke<PlaylistPayload>("add_to_playlist", { paths }),
  removeFromPlaylist: (id: string) => invoke<PlaylistPayload>("remove_from_playlist", { id }),
  setRepeatMode: (mode: string) => invoke<string>("set_repeat_mode", { mode }),
  nextTrack: () => invoke<PlayerSnapshot>("next_track"),
  prevTrack: () => invoke<PlayerSnapshot>("prev_track"),
  startConvert: (request: ConvertRequest) => invoke<void>("start_convert", { request }),
  cancelConvert: () => invoke<void>("cancel_convert"),
  scanFolderMedia: (folderPath: string) => invoke<string[]>("scan_folder_media", { folderPath }),

  onPlayerState: (cb: (snap: PlayerSnapshot) => void): Promise<UnlistenFn> =>
    listen<PlayerSnapshot>("player-state", (e) => cb(e.payload)),

  onConvertProgress: (cb: (prog: ConvertProgress) => void): Promise<UnlistenFn> =>
    listen<ConvertProgress>("convert-progress", (e) => cb(e.payload)),
};

export function formatTimeMs(ms: number): string {
  if (!Number.isFinite(ms) || ms <= 0) return "0:00";
  const totalSecs = Math.floor(ms / 1000);
  const h = Math.floor(totalSecs / 3600);
  const m = Math.floor((totalSecs % 3600) / 60);
  const s = totalSecs % 60;
  if (h > 0) {
    return `${h}:${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}`;
  }
  return `${m}:${String(s).padStart(2, "0")}`;
}

export function formatDurationOrDash(ms: number): string {
  if (!Number.isFinite(ms) || ms <= 0) return "--:--";
  return formatTimeMs(ms);
}
