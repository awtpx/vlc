export interface TrackOption {
  id: number;
  name: string;
}

export interface AudioDeviceOption {
  id: string;
  name: string;
}

export interface TrackDetail {
  id: number;
  kind: string;
  codec: string;
  bitrateKbps: number;
  language: string;
  description: string;
  details: string;
}

export interface MediaStatsSnapshot {
  readBytes: number;
  inputBitrateKbps: number;
  demuxBitrateKbps: number;
  decodedVideo: number;
  decodedAudio: number;
  displayedPictures: number;
  lostPictures: number;
  playedAbuffers: number;
  lostAbuffers: number;
}

export interface PlayerSnapshot {
  state: "idle" | "opening" | "buffering" | "playing" | "paused" | "stopped" | "ended" | "error";
  title: string;
  artist: string;
  album: string;
  pathOrUrl: string;
  mediaKind: string;
  hasVideo: boolean;
  timeMs: number;
  durationMs: number;
  position: number;
  rate: number;
  volume: number;
  muted: boolean;
  audioDelayMs: number;
  subtitleDelayMs: number;
  aspectRatio: string;
  videoWidth: number;
  videoHeight: number;
  codecSummary: string;
  currentAudioTrack: number;
  currentVideoTrack: number;
  currentSubtitleTrack: number;
  audioTracks: TrackOption[];
  videoTracks: TrackOption[];
  subtitleTracks: TrackOption[];
  audioDevices: AudioDeviceOption[];
  currentAudioDevice: string;
  chaptersCount: number;
  currentChapter: number;
  stats: MediaStatsSnapshot;
  tracksDetail: TrackDetail[];
  eqEnabled: boolean;
  eqBands: number[];
  eqPresets: string[];
  vlcVersion: string;
  vlcDir: string;
  errorMessage: string | null;
}

export interface RecentMediaItem {
  id: string;
  title: string;
  subtitle: string;
  pathOrUrl: string;
  mediaKind: string;
  badge: string;
  positionMs: number;
  durationMs: number;
  isLive: boolean;
  thumbnailPath: string | null;
  gradient: string;
  lastPlayedEpoch: number;
}

export interface PlaylistEntry {
  id: string;
  title: string;
  pathOrUrl: string;
  durationMs: number;
  mediaKind: string;
}

export interface PlaylistPayload {
  items: PlaylistEntry[];
  currentIndex: number | null;
  repeatMode: "off" | "one" | "all";
  shuffle: boolean;
}

export interface IptvChannel {
  id: string;
  name: string;
  group: string;
  url: string;
  logo: string | null;
  isRadio: boolean;
}

export interface AppSettings {
  hardwareAcceleration: boolean;
  defaultVolume: number;
  maxVolumeBoost: number;
  skipSeconds: number;
  autoLoadSubtitles: boolean;
  resumePlayback: boolean;
  networkCachingMs: number;
}

export interface PersistedState {
  recents: RecentMediaItem[];
  recentUrls: string[];
  iptvChannels: IptvChannel[];
  settings: AppSettings;
  eqBands: number[];
  eqEnabled: boolean;
}

export interface DriveInfo {
  letter: string;
  label: string;
  driveType: string;
  mrl: string;
}

export interface ConvertRequest {
  inputPath: string;
  outputPath: string;
  profile: "mp4_h264" | "mkv_hevc" | "webm_vp9" | "mp3_320" | "flac";
}

export interface ConvertProgress {
  active: boolean;
  progress: number;
  status: string;
  outputPath: string;
  error: string | null;
}

export type ActiveModal =
  | null
  | "network"
  | "disc"
  | "iptv"
  | "convert"
  | "mediaInfo"
  | "settings"
  | "profile";
