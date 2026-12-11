import React, { useEffect, useMemo, useState } from "react";
import { open as openDialog, save as saveDialog } from "@tauri-apps/plugin-dialog";
import {
  Activity,
  Disc,
  FolderOpen,
  Globe,
  HardDrive,
  Info,
  Play,
  Radio,
  RefreshCw,
  Settings,
  Trash2,
  User,
  X,
} from "lucide-react";
import { formatTimeMs, vlcApi } from "../services/vlcApi";
import type {
  ActiveModal,
  AppSettings,
  ConvertProgress,
  ConvertRequest,
  DriveInfo,
  IptvChannel,
  PersistedState,
  PlayerSnapshot,
} from "../types/vlc";

interface ModalsProps {
  activeModal: ActiveModal;
  player: PlayerSnapshot;
  persisted: PersistedState;
  convertProgress: ConvertProgress | null;
  onClose: () => void;
  onPlayTarget: (target: string, title?: string, kind?: string, startMs?: number) => void;
  onPersistedUpdate: (next: PersistedState) => void;
  onNotify: (msg: string) => void;
  onOpenFolder: () => void;
}

export const Modals: React.FC<ModalsProps> = ({
  activeModal,
  player,
  persisted,
  convertProgress,
  onClose,
  onPlayTarget,
  onPersistedUpdate,
  onNotify,
  onOpenFolder,
}) => {
  if (!activeModal) return null;

  return (
    <div className="modal-backdrop" onMouseDown={onClose}>
      <div className="modal-shell" onMouseDown={(e) => e.stopPropagation()}>
        {activeModal === "network" && (
          <NetworkModal
            recentUrls={persisted.recentUrls}
            onClose={onClose}
            onPlay={(url) => {
              onPlayTarget(url, undefined, "stream", 0);
              onClose();
            }}
          />
        )}

        {activeModal === "disc" && (
          <DiscModal
            onClose={onClose}
            onPlayMrl={(mrl, title) => {
              onPlayTarget(mrl, title, "disc", 0);
              onClose();
            }}
            onOpenFolder={() => {
              onClose();
              onOpenFolder();
            }}
          />
        )}

        {activeModal === "iptv" && (
          <IptvModal
            channels={persisted.iptvChannels}
            onClose={onClose}
            onPlayChannel={(ch) => {
              onPlayTarget(ch.url, ch.name, ch.isRadio ? "audio" : "stream", 0);
              onClose();
            }}
            onPersistedUpdate={onPersistedUpdate}
            onNotify={onNotify}
          />
        )}

        {activeModal === "convert" && (
          <ConvertModal
            currentSource={player.pathOrUrl}
            progress={convertProgress}
            onClose={onClose}
            onNotify={onNotify}
          />
        )}

        {activeModal === "mediaInfo" && <MediaInfoModal player={player} onClose={onClose} />}

        {activeModal === "settings" && (
          <SettingsModal
            player={player}
            settings={persisted.settings}
            onClose={onClose}
            onSave={async (nextSettings) => {
              const updated = await vlcApi.updateSettings(nextSettings);
              onPersistedUpdate(updated);
              onNotify("Preferences saved");
              onClose();
            }}
          />
        )}

        {activeModal === "profile" && (
          <ProfileHistoryModal
            persisted={persisted}
            onClose={onClose}
            onPlay={(r) => {
              onPlayTarget(r.pathOrUrl, r.title, r.mediaKind, r.positionMs);
              onClose();
            }}
            onPersistedUpdate={onPersistedUpdate}
          />
        )}
      </div>
    </div>
  );
};

const NetworkModal: React.FC<{
  recentUrls: string[];
  onClose: () => void;
  onPlay: (url: string) => void;
}> = ({ recentUrls, onClose, onPlay }) => {
  const [url, setUrl] = useState(recentUrls[0] || "https://");

  return (
    <div className="modal-card">
      <div className="modal-head">
        <div className="modal-title">
          <Globe size={16} className="qc-icon" />
          <span>Open Network Stream</span>
        </div>
        <button type="button" className="qc-close-btn" onClick={onClose}>
          <X size={15} />
        </button>
      </div>
      <form
        className="modal-body"
        onSubmit={(e) => {
          e.preventDefault();
          if (url.trim()) onPlay(url.trim());
        }}
      >
        <label className="field-label">
          Enter a network URL (HTTP, HTTPS, HLS .m3u8, RTSP, RTMP, UDP, MMS)
        </label>
        <input
          type="text"
          className="modal-input"
          value={url}
          onChange={(e) => setUrl(e.target.value)}
          placeholder="https://example.com/stream.m3u8"
          autoFocus
        />

        {recentUrls.length > 0 && (
          <div className="modal-section">
            <div className="field-label">Recent URLs</div>
            <div className="url-history-list">
              {recentUrls.slice(0, 5).map((u) => (
                <button
                  key={u}
                  type="button"
                  className="url-chip"
                  onClick={() => setUrl(u)}
                >
                  {u}
                </button>
              ))}
            </div>
          </div>
        )}

        <div className="modal-footer">
          <button type="button" className="btn-secondary" onClick={onClose}>
            Cancel
          </button>
          <button type="submit" className="btn-primary">
            <Play size={14} fill="currentColor" />
            <span>Play Stream</span>
          </button>
        </div>
      </form>
    </div>
  );
};

const DiscModal: React.FC<{
  onClose: () => void;
  onPlayMrl: (mrl: string, title: string) => void;
  onOpenFolder: () => void;
}> = ({ onClose, onPlayMrl, onOpenFolder }) => {
  const [drives, setDrives] = useState<DriveInfo[]>([]);
  const [discType, setDiscType] = useState<"dvd" | "bluray" | "cdda">("dvd");
  const [driveLetter, setDriveLetter] = useState("D:");

  useEffect(() => {
    void vlcApi.detectDrives().then((list) => {
      setDrives(list);
      if (list[0]) setDriveLetter(list[0].letter);
    });
  }, []);

  const buildMrl = () => {
    const clean = driveLetter.replace(/[\\/]+$/, "");
    return `${discType}:///${clean}/`;
  };

  return (
    <div className="modal-card">
      <div className="modal-head">
        <div className="modal-title">
          <Disc size={16} className="qc-icon" />
          <span>Open Disc / Drive</span>
        </div>
        <button type="button" className="qc-close-btn" onClick={onClose}>
          <X size={15} />
        </button>
      </div>
      <div className="modal-body">
        <div className="disc-tabs">
          {(["dvd", "bluray", "cdda"] as const).map((t) => (
            <button
              key={t}
              type="button"
              className={`disc-tab ${discType === t ? "is-active" : ""}`}
              onClick={() => setDiscType(t)}
            >
              {t === "dvd" ? "DVD" : t === "bluray" ? "Blu-ray" : "Audio CD"}
            </button>
          ))}
        </div>

        <label className="field-label">Detected Optical &amp; Removable Drives</label>
        {drives.length === 0 ? (
          <div className="modal-empty-box">
            No optical or removable drives detected. You can enter a drive letter manually or open a VIDEO_TS / media folder.
          </div>
        ) : (
          <div className="drive-list">
            {drives.map((d) => (
              <button
                key={d.letter}
                type="button"
                className={`drive-row ${driveLetter === d.letter ? "is-active" : ""}`}
                onClick={() => setDriveLetter(d.letter)}
              >
                <HardDrive size={15} />
                <div style={{ textAlign: "left" }}>
                  <div style={{ fontWeight: 600 }}>
                    {d.letter} — {d.label}
                  </div>
                  <div style={{ fontSize: 11, color: "#8a92a4" }}>{d.driveType}</div>
                </div>
              </button>
            ))}
          </div>
        )}

        <div className="modal-section">
          <label className="field-label">Drive Letter / Disc MRL</label>
          <input
            type="text"
            className="modal-input"
            value={driveLetter}
            onChange={(e) => setDriveLetter(e.target.value)}
            placeholder="D:"
          />
        </div>

        <div className="modal-footer" style={{ justifyContent: "space-between" }}>
          <button type="button" className="btn-secondary" onClick={onOpenFolder}>
            <FolderOpen size={14} />
            <span>Open Media Folder...</span>
          </button>
          <div style={{ display: "flex", gap: 8 }}>
            <button type="button" className="btn-secondary" onClick={onClose}>
              Cancel
            </button>
            <button
              type="button"
              className="btn-primary"
              onClick={() => onPlayMrl(buildMrl(), `${discType.toUpperCase()} (${driveLetter})`)}
            >
              <Play size={14} fill="currentColor" />
              <span>Play Disc</span>
            </button>
          </div>
        </div>
      </div>
    </div>
  );
};

const IptvModal: React.FC<{
  channels: IptvChannel[];
  onClose: () => void;
  onPlayChannel: (ch: IptvChannel) => void;
  onPersistedUpdate: (next: PersistedState) => void;
  onNotify: (msg: string) => void;
}> = ({ channels, onClose, onPlayChannel, onPersistedUpdate, onNotify }) => {
  const [m3uSource, setM3uSource] = useState("");
  const [filter, setFilter] = useState("");
  const [loading, setLoading] = useState(false);

  const filtered = useMemo(() => {
    const q = filter.trim().toLowerCase();
    if (!q) return channels;
    return channels.filter(
      (c) => c.name.toLowerCase().includes(q) || c.group.toLowerCase().includes(q)
    );
  }, [channels, filter]);

  const handleImport = async (source: string) => {
    if (!source.trim()) return;
    setLoading(true);
    try {
      const updated = await vlcApi.fetchM3uPlaylist(source.trim(), false);
      onPersistedUpdate(updated);
      onNotify("M3U playlist imported");
      setM3uSource("");
    } catch (err) {
      onNotify(String(err));
    } finally {
      setLoading(false);
    }
  };

  const handleBrowseM3u = async () => {
    const selected = await openDialog({
      multiple: false,
      filters: [{ name: "M3U Playlists", extensions: ["m3u", "m3u8"] }],
    });
    if (typeof selected === "string") {
      await handleImport(selected);
    }
  };

  return (
    <div className="modal-card modal-wide">
      <div className="modal-head">
        <div className="modal-title">
          <Radio size={16} className="qc-icon" />
          <span>IPTV &amp; Internet Radio</span>
        </div>
        <button type="button" className="qc-close-btn" onClick={onClose}>
          <X size={15} />
        </button>
      </div>
      <div className="modal-body">
        <div className="iptv-import-row">
          <input
            type="text"
            className="modal-input"
            value={m3uSource}
            onChange={(e) => setM3uSource(e.target.value)}
            placeholder="Paste M3U / M3U8 playlist URL..."
          />
          <button
            type="button"
            className="btn-primary"
            disabled={loading}
            onClick={() => void handleImport(m3uSource)}
          >
            {loading ? "Loading..." : "Import URL"}
          </button>
          <button type="button" className="btn-secondary" onClick={() => void handleBrowseM3u()}>
            <FolderOpen size={14} />
            <span>M3U File</span>
          </button>
        </div>

        <input
          type="text"
          className="modal-input"
          value={filter}
          onChange={(e) => setFilter(e.target.value)}
          placeholder="Filter channels or radio stations..."
          style={{ marginTop: 10 }}
        />

        <div className="iptv-list">
          {filtered.map((ch) => (
            <button
              key={ch.id}
              type="button"
              className="iptv-row"
              onClick={() => onPlayChannel(ch)}
            >
              <div className="iptv-badge">{ch.isRadio ? "RADIO" : "LIVE"}</div>
              <div className="iptv-info">
                <div className="iptv-name">{ch.name}</div>
                <div className="iptv-group">{ch.group}</div>
              </div>
              <Play size={14} className="iptv-play" />
            </button>
          ))}
        </div>
      </div>
    </div>
  );
};

const ConvertModal: React.FC<{
  currentSource: string;
  progress: ConvertProgress | null;
  onClose: () => void;
  onNotify: (msg: string) => void;
}> = ({ currentSource, progress, onClose, onNotify }) => {
  const [inputPath, setInputPath] = useState(currentSource || "");
  const [outputPath, setOutputPath] = useState("");
  const [profile, setProfile] = useState<ConvertRequest["profile"]>("mp4_h264");

  const extForProfile: Record<ConvertRequest["profile"], string> = {
    mp4_h264: "mp4",
    mkv_hevc: "mkv",
    webm_vp9: "webm",
    mp3_320: "mp3",
    flac: "flac",
  };

  const browseInput = async () => {
    const selected = await openDialog({ multiple: false });
    if (typeof selected === "string") {
      setInputPath(selected);
      if (!outputPath) {
        const base = selected.replace(/\.[^/.]+$/, "");
        setOutputPath(`${base}-converted.${extForProfile[profile]}`);
      }
    }
  };

  const browseOutput = async () => {
    const ext = extForProfile[profile];
    const selected = await saveDialog({
      defaultPath: outputPath || `converted.${ext}`,
      filters: [{ name: ext.toUpperCase(), extensions: [ext] }],
    });
    if (typeof selected === "string") setOutputPath(selected);
  };

  const start = async () => {
    if (!inputPath.trim() || !outputPath.trim()) {
      onNotify("Please choose both source and destination paths.");
      return;
    }
    try {
      await vlcApi.startConvert({
        inputPath: inputPath.trim(),
        outputPath: outputPath.trim(),
        profile,
      });
    } catch (err) {
      onNotify(String(err));
    }
  };

  return (
    <div className="modal-card">
      <div className="modal-head">
        <div className="modal-title">
          <RefreshCw size={16} className="qc-icon" />
          <span>Convert / Transcode Media</span>
        </div>
        <button type="button" className="qc-close-btn" onClick={onClose}>
          <X size={15} />
        </button>
      </div>
      <div className="modal-body">
        <label className="field-label">Source File or Stream</label>
        <div className="iptv-import-row">
          <input
            type="text"
            className="modal-input"
            value={inputPath}
            onChange={(e) => setInputPath(e.target.value)}
            placeholder="Select input video/audio file..."
          />
          <button type="button" className="btn-secondary" onClick={() => void browseInput()}>
            Browse
          </button>
        </div>

        <label className="field-label" style={{ marginTop: 12 }}>
          Target Format Profile
        </label>
        <select
          className="modal-input"
          value={profile}
          onChange={(e) => setProfile(e.target.value as ConvertRequest["profile"])}
        >
          <option value="mp4_h264">Video — MP4 (H.264 + AAC)</option>
          <option value="mkv_hevc">Video — MKV (HEVC H.265 + AAC)</option>
          <option value="webm_vp9">Video — WebM (VP9 + Vorbis)</option>
          <option value="mp3_320">Audio — MP3 (320 kbps)</option>
          <option value="flac">Audio — FLAC (Lossless)</option>
        </select>

        <label className="field-label" style={{ marginTop: 12 }}>
          Destination File
        </label>
        <div className="iptv-import-row">
          <input
            type="text"
            className="modal-input"
            value={outputPath}
            onChange={(e) => setOutputPath(e.target.value)}
            placeholder="C:\...\output.mp4"
          />
          <button type="button" className="btn-secondary" onClick={() => void browseOutput()}>
            Save As
          </button>
        </div>

        {progress && (
          <div className="convert-status-box">
            <div className="convert-status-row">
              <span>Status: {progress.status}</span>
              <span>{Math.round(progress.progress * 100)}%</span>
            </div>
            <div className="convert-bar-bg">
              <div
                className="convert-bar-fill"
                style={{ width: `${Math.round(progress.progress * 100)}%` }}
              />
            </div>
            {progress.error && <div className="convert-err">{progress.error}</div>}
          </div>
        )}

        <div className="modal-footer">
          {progress?.active ? (
            <button
              type="button"
              className="btn-secondary"
              onClick={() => void vlcApi.cancelConvert()}
            >
              Cancel Transcode
            </button>
          ) : (
            <button type="button" className="btn-secondary" onClick={onClose}>
              Close
            </button>
          )}
          <button
            type="button"
            className="btn-primary"
            disabled={Boolean(progress?.active)}
            onClick={() => void start()}
          >
            Start Convert
          </button>
        </div>
      </div>
    </div>
  );
};

const MediaInfoModal: React.FC<{ player: PlayerSnapshot; onClose: () => void }> = ({
  player,
  onClose,
}) => (
  <div className="modal-card modal-wide">
    <div className="modal-head">
      <div className="modal-title">
        <Activity size={16} className="qc-icon" />
        <span>Codec &amp; Media Information</span>
      </div>
      <button type="button" className="qc-close-btn" onClick={onClose}>
        <X size={15} />
      </button>
    </div>
    <div className="modal-body">
      <div className="info-grid">
        <div className="info-kv">
          <span>Engine</span>
          <strong>libvlc {player.vlcVersion}</strong>
        </div>
        <div className="info-kv">
          <span>State</span>
          <strong>{player.state.toUpperCase()}</strong>
        </div>
        <div className="info-kv">
          <span>Source</span>
          <strong title={player.pathOrUrl}>{player.pathOrUrl || "No media loaded"}</strong>
        </div>
        <div className="info-kv">
          <span>Resolution</span>
          <strong>
            {player.videoWidth > 0 ? `${player.videoWidth} × ${player.videoHeight}` : "N/A"}
          </strong>
        </div>
      </div>

      <div className="modal-section">
        <div className="field-label">Elementary Streams ({player.tracksDetail.length})</div>
        {player.tracksDetail.length === 0 ? (
          <div className="modal-empty-box">Play a media file or stream to inspect codec streams.</div>
        ) : (
          <div className="tracks-table">
            {player.tracksDetail.map((t) => (
              <div key={`${t.kind}-${t.id}`} className="track-detail-row">
                <span className="iptv-badge">{t.kind.toUpperCase()}</span>
                <span style={{ fontWeight: 600 }}>{t.codec}</span>
                <span>{t.details}</span>
                <span style={{ color: "#8d95a8" }}>{t.language}</span>
                <span style={{ color: "#8d95a8" }}>
                  {t.bitrateKbps > 0 ? `${t.bitrateKbps} kbps` : ""}
                </span>
              </div>
            ))}
          </div>
        )}
      </div>

      <div className="modal-section">
        <div className="field-label">Live Decoder &amp; Buffer Statistics</div>
        <div className="stats-grid">
          <div className="stat-box">
            <span>Input Bitrate</span>
            <strong>{player.stats.inputBitrateKbps.toFixed(0)} kbps</strong>
          </div>
          <div className="stat-box">
            <span>Decoded Video</span>
            <strong>{player.stats.decodedVideo} frames</strong>
          </div>
          <div className="stat-box">
            <span>Decoded Audio</span>
            <strong>{player.stats.decodedAudio} blocks</strong>
          </div>
          <div className="stat-box">
            <span>Dropped Frames</span>
            <strong>{player.stats.lostPictures}</strong>
          </div>
        </div>
      </div>
    </div>
  </div>
);

const SettingsModal: React.FC<{
  player: PlayerSnapshot;
  settings: AppSettings;
  onClose: () => void;
  onSave: (settings: AppSettings) => void;
}> = ({ player, settings, onClose, onSave }) => {
  const [form, setForm] = useState<AppSettings>({ ...settings });

  return (
    <div className="modal-card">
      <div className="modal-head">
        <div className="modal-title">
          <Settings size={16} className="qc-icon" />
          <span>Preferences</span>
        </div>
        <button type="button" className="qc-close-btn" onClick={onClose}>
          <X size={15} />
        </button>
      </div>
      <div className="modal-body">
        <label className="toggle-row">
          <div>
            <div className="toggle-title">Hardware-Accelerated Decoding (DXVA2 / D3D11VA)</div>
            <div className="toggle-sub">GPU decode for 4K/8K AV1, HEVC, and H.264</div>
          </div>
          <input
            type="checkbox"
            checked={form.hardwareAcceleration}
            onChange={(e) => setForm({ ...form, hardwareAcceleration: e.target.checked })}
          />
        </label>

        <label className="toggle-row">
          <div>
            <div className="toggle-title">Resume Playback from Last Position</div>
            <div className="toggle-sub">Continue Watching cards restore saved timestamps</div>
          </div>
          <input
            type="checkbox"
            checked={form.resumePlayback}
            onChange={(e) => setForm({ ...form, resumePlayback: e.target.checked })}
          />
        </label>

        <div className="setting-row">
          <span>Skip Step (seconds)</span>
          <input
            type="number"
            min={3}
            max={120}
            className="modal-input small-input"
            value={form.skipSeconds}
            onChange={(e) => setForm({ ...form, skipSeconds: Number(e.target.value) || 10 })}
          />
        </div>

        <div className="setting-row">
          <span>Network Caching (ms)</span>
          <input
            type="number"
            min={100}
            max={10000}
            step={100}
            className="modal-input small-input"
            value={form.networkCachingMs}
            onChange={(e) => setForm({ ...form, networkCachingMs: Number(e.target.value) || 1000 })}
          />
        </div>

        <div className="engine-diag-box">
          <Info size={14} />
          <div>
            <div>VLC Core: libvlc {player.vlcVersion}</div>
            <div style={{ fontSize: 11, opacity: 0.75 }}>{player.vlcDir}</div>
          </div>
        </div>

        <div className="modal-footer">
          <button type="button" className="btn-secondary" onClick={onClose}>
            Cancel
          </button>
          <button type="button" className="btn-primary" onClick={() => onSave(form)}>
            Save Preferences
          </button>
        </div>
      </div>
    </div>
  );
};

const ProfileHistoryModal: React.FC<{
  persisted: PersistedState;
  onClose: () => void;
  onPlay: (item: PersistedState["recents"][number]) => void;
  onPersistedUpdate: (next: PersistedState) => void;
}> = ({ persisted, onClose, onPlay, onPersistedUpdate }) => (
  <div className="modal-card modal-wide">
    <div className="modal-head">
      <div className="modal-title">
        <User size={16} className="qc-icon" />
        <span>Media Library &amp; Watch History ({persisted.recents.length})</span>
      </div>
      <button type="button" className="qc-close-btn" onClick={onClose}>
        <X size={15} />
      </button>
    </div>
    <div className="modal-body">
      {persisted.recents.length === 0 ? (
        <div className="modal-empty-box">
          No local watch history recorded yet. Play any file or stream to build your library.
        </div>
      ) : (
        <div className="iptv-list">
          {persisted.recents.map((item) => (
            <div key={item.id} className="iptv-row" onClick={() => onPlay(item)}>
              <div className="iptv-badge">{item.badge}</div>
              <div className="iptv-info">
                <div className="iptv-name">{item.title}</div>
                <div className="iptv-group">
                  {formatTimeMs(item.positionMs)} · {item.pathOrUrl}
                </div>
              </div>
              <button
                type="button"
                className="playlist-del-btn"
                onClick={async (e) => {
                  e.stopPropagation();
                  const next = await vlcApi.removeRecent(item.id);
                  onPersistedUpdate(next);
                }}
              >
                <Trash2 size={13} />
              </button>
            </div>
          ))}
        </div>
      )}
      {persisted.recents.length > 0 && (
        <div className="modal-footer">
          <button
            type="button"
            className="btn-secondary"
            onClick={async () => {
              const next = await vlcApi.clearRecents();
              onPersistedUpdate(next);
            }}
          >
            Clear All History
          </button>
          <button type="button" className="btn-primary" onClick={onClose}>
            Done
          </button>
        </div>
      )}
    </div>
  </div>
);
