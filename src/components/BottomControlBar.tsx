import React, { useMemo, useRef, useState } from "react";
import {
  Captions,
  ListMusic,
  Maximize2,
  Minimize2,
  Music,
  Pause,
  PictureInPicture2,
  Play,
  RotateCcw,
  RotateCw,
  SkipBack,
  SkipForward,
  SlidersHorizontal,
  Volume2,
  VolumeX,
} from "lucide-react";
import { formatDurationOrDash, formatTimeMs } from "../services/vlcApi";
import type { PlayerSnapshot } from "../types/vlc";

interface BottomControlBarProps {
  player: PlayerSnapshot;
  quickControlsOpen: boolean;
  playlistOpen: boolean;
  miniPlayer: boolean;
  fullscreen: boolean;
  hiddenInFullscreen: boolean;
  onTogglePlayPause: () => void;
  onPrev: () => void;
  onNext: () => void;
  onSeekRelative: (deltaMs: number) => void;
  onSeekPosition: (pos: number) => void;
  onSetRate: (rate: number) => void;
  onSetVolume: (vol: number) => void;
  onToggleMute: () => void;
  onSetAudioTrack: (id: number) => void;
  onSetAudioDevice: (id: string) => void;
  onSetSubtitleTrack: (id: number) => void;
  onLoadSubtitleFile: () => void;
  onToggleQuickControls: () => void;
  onTogglePlaylist: () => void;
  onToggleMiniPlayer: () => void;
  onToggleFullscreen: () => void;
  skipSeconds: number;
}

const RATES = [0.5, 0.75, 1.0, 1.25, 1.5, 2.0];
const WAVE_BARS = [
  24, 42, 65, 38, 52, 84, 70, 32, 48, 92, 64, 40, 76, 54, 30, 62, 86, 46, 58, 72,
  36, 48, 90, 66, 42, 74, 52, 34, 68, 82, 46, 58, 40, 72, 54, 32,
];

export const BottomControlBar: React.FC<BottomControlBarProps> = ({
  player,
  quickControlsOpen,
  playlistOpen,
  miniPlayer,
  fullscreen,
  hiddenInFullscreen,
  onTogglePlayPause,
  onPrev,
  onNext,
  onSeekRelative,
  onSeekPosition,
  onSetRate,
  onSetVolume,
  onToggleMute,
  onSetAudioTrack,
  onSetAudioDevice,
  onSetSubtitleTrack,
  onLoadSubtitleFile,
  onToggleQuickControls,
  onTogglePlaylist,
  onToggleMiniPlayer,
  onToggleFullscreen,
  skipSeconds,
}) => {
  const [popover, setPopover] = useState<"speed" | "subs" | "audio" | null>(null);
  const [hoverPos, setHoverPos] = useState<number | null>(null);
  const seekRef = useRef<HTMLDivElement>(null);

  const isPlaying = player.state === "playing";
  const progressPct = useMemo(() => {
    if (player.durationMs > 0) {
      return Math.min(100, Math.max(0, (player.timeMs / player.durationMs) * 100));
    }
    return Math.min(100, Math.max(0, player.position * 100));
  }, [player.durationMs, player.timeMs, player.position]);

  const seekAtClientX = (clientX: number) => {
    const el = seekRef.current;
    if (!el) return;
    const rect = el.getBoundingClientRect();
    const ratio = Math.max(0, Math.min(1, (clientX - rect.left) / rect.width));
    onSeekPosition(ratio);
  };

  const hoverTime =
    hoverPos !== null && player.durationMs > 0
      ? formatTimeMs(hoverPos * player.durationMs)
      : null;

  return (
    <div
      className={`bottom-bar-wrap ${hiddenInFullscreen ? "is-hidden-fs" : ""}`}
      onMouseLeave={() => setPopover(null)}
    >
      <div className="bottom-pill">
        {/* Time readout */}
        <div className="time-readout">
          <span className="time-cur">{formatTimeMs(player.timeMs)}</span>
          <span className="time-sep">/</span>
          <span className="time-dur">{formatDurationOrDash(player.durationMs)}</span>
        </div>

        {/* Transport buttons */}
        <div className="transport-cluster">
          <button type="button" className="ctrl-icon-btn" title="Previous (P)" onClick={onPrev}>
            <SkipBack size={16} />
          </button>
          <button
            type="button"
            className="ctrl-skip-btn"
            title={`Rewind ${skipSeconds}s`}
            onClick={() => onSeekRelative(-skipSeconds * 1000)}
          >
            <RotateCcw size={16} />
            <span className="skip-num">{skipSeconds}</span>
          </button>

          <button
            type="button"
            className="play-main-btn"
            title={isPlaying ? "Pause (Space)" : "Play (Space)"}
            onClick={onTogglePlayPause}
          >
            {isPlaying ? (
              <Pause size={18} fill="currentColor" />
            ) : (
              <Play size={18} fill="currentColor" style={{ marginLeft: 2 }} />
            )}
          </button>

          <button
            type="button"
            className="ctrl-skip-btn"
            title={`Forward ${skipSeconds}s`}
            onClick={() => onSeekRelative(skipSeconds * 1000)}
          >
            <RotateCw size={16} />
            <span className="skip-num">{skipSeconds}</span>
          </button>
          <button type="button" className="ctrl-icon-btn" title="Next (N)" onClick={onNext}>
            <SkipForward size={16} />
          </button>
        </div>

        {/* Waveform + chapter timeline scrubber */}
        <div
          ref={seekRef}
          className="timeline-wrap"
          onPointerDown={(e) => {
            e.currentTarget.setPointerCapture(e.pointerId);
            seekAtClientX(e.clientX);
          }}
          onPointerMove={(e) => {
            const rect = e.currentTarget.getBoundingClientRect();
            const ratio = Math.max(0, Math.min(1, (e.clientX - rect.left) / rect.width));
            setHoverPos(ratio);
            if (e.buttons === 1) {
              onSeekPosition(ratio);
            }
          }}
          onPointerLeave={() => setHoverPos(null)}
        >
          {hoverTime && hoverPos !== null && (
            <div className="seek-tooltip" style={{ left: `${hoverPos * 100}%` }}>
              {hoverTime}
            </div>
          )}

          <div className="waveform-backdrop" aria-hidden="true">
            {WAVE_BARS.map((h, i) => (
              <span
                key={i}
                className={`wave-bar ${(i / WAVE_BARS.length) * 100 <= progressPct ? "is-played" : ""}`}
                style={{ height: `${h}%` }}
              />
            ))}
          </div>

          <div className="timeline-track">
            <div className="timeline-fill" style={{ width: `${progressPct}%` }} />
            <div className="chapter-ticks" aria-hidden="true">
              {[15, 32, 50, 68, 84].map((p) => (
                <span key={p} className="chapter-tick" style={{ left: `${p}%` }} />
              ))}
            </div>
            <div className="timeline-thumb" style={{ left: `${progressPct}%` }} />
          </div>
        </div>

        {/* Speed pill */}
        <div className="popover-anchor">
          <button
            type="button"
            className="speed-pill"
            title="Playback Speed"
            onClick={() => setPopover((p) => (p === "speed" ? null : "speed"))}
          >
            {player.rate.toFixed(1)}x
          </button>
          {popover === "speed" && (
            <div className="mini-popover">
              <div className="mini-popover-title">Playback Speed</div>
              {RATES.map((r) => (
                <button
                  key={r}
                  type="button"
                  className={`mini-popover-item ${Math.abs(player.rate - r) < 0.05 ? "is-active" : ""}`}
                  onClick={() => {
                    onSetRate(r);
                    setPopover(null);
                  }}
                >
                  {r.toFixed(2).replace(/\.00$/, ".0")}x
                </button>
              ))}
            </div>
          )}
        </div>

        {/* CC & Audio popovers */}
        <div className="popover-anchor">
          <button
            type="button"
            className={`ctrl-icon-btn ${player.currentSubtitleTrack > -1 ? "is-accent" : ""}`}
            title="Subtitles (CC)"
            onClick={() => setPopover((p) => (p === "subs" ? null : "subs"))}
          >
            <Captions size={16} />
          </button>
          {popover === "subs" && (
            <div className="mini-popover is-wide">
              <div className="mini-popover-title">Subtitles</div>
              {player.subtitleTracks.map((t) => (
                <button
                  key={t.id}
                  type="button"
                  className={`mini-popover-item ${player.currentSubtitleTrack === t.id ? "is-active" : ""}`}
                  onClick={() => {
                    onSetSubtitleTrack(t.id);
                    setPopover(null);
                  }}
                >
                  {t.name}
                </button>
              ))}
              <button
                type="button"
                className="mini-popover-item is-action"
                onClick={() => {
                  setPopover(null);
                  onLoadSubtitleFile();
                }}
              >
                + Load Subtitle File...
              </button>
            </div>
          )}
        </div>

        <div className="popover-anchor">
          <button
            type="button"
            className="ctrl-icon-btn"
            title="Audio Track & Output Device"
            onClick={() => setPopover((p) => (p === "audio" ? null : "audio"))}
          >
            <Music size={15} />
          </button>
          {popover === "audio" && (
            <div className="mini-popover is-wide">
              <div className="mini-popover-title">Audio Tracks</div>
              {player.audioTracks.length === 0 ? (
                <div className="mini-popover-empty">No audio tracks</div>
              ) : (
                player.audioTracks.map((t) => (
                  <button
                    key={t.id}
                    type="button"
                    className={`mini-popover-item ${player.currentAudioTrack === t.id ? "is-active" : ""}`}
                    onClick={() => {
                      onSetAudioTrack(t.id);
                      setPopover(null);
                    }}
                  >
                    {t.name}
                  </button>
                ))
              )}
              {player.audioDevices.length > 0 && (
                <>
                  <div className="mini-popover-title" style={{ marginTop: 6 }}>
                    Output Device
                  </div>
                  {player.audioDevices.map((d) => (
                    <button
                      key={d.id}
                      type="button"
                      className={`mini-popover-item ${player.currentAudioDevice === d.id ? "is-active" : ""}`}
                      onClick={() => {
                        onSetAudioDevice(d.id);
                        setPopover(null);
                      }}
                    >
                      {d.name}
                    </button>
                  ))}
                </>
              )}
            </div>
          )}
        </div>

        {/* Volume up to 200% */}
        <div className="volume-cluster">
          <button
            type="button"
            className="ctrl-icon-btn"
            title={player.muted ? "Unmute (M)" : "Mute (M)"}
            onClick={onToggleMute}
          >
            {player.muted || player.volume === 0 ? <VolumeX size={16} /> : <Volume2 size={16} />}
          </button>
          <span className="vol-pct">{player.muted ? "0%" : `${player.volume}%`}</span>
          <div className="vol-slider-box">
            <input
              type="range"
              min={0}
              max={200}
              value={player.muted ? 0 : player.volume}
              onChange={(e) => onSetVolume(Number(e.target.value))}
              className="vol-range"
              style={{
                background: `linear-gradient(to right, #ff7b1c 0%, #ff7b1c ${(player.muted ? 0 : player.volume) / 2}%, rgba(255,255,255,0.16) ${(player.muted ? 0 : player.volume) / 2}%, rgba(255,255,255,0.16) 100%)`,
              }}
            />
          </div>
          <span className="vol-max">200%</span>
        </div>

        {/* Right utility toggles */}
        <div className="bar-utilities">
          <button
            type="button"
            className={`ctrl-icon-btn ${quickControlsOpen ? "is-accent" : ""}`}
            title="Toggle Quick Controls (Ctrl+E)"
            onClick={onToggleQuickControls}
          >
            <SlidersHorizontal size={15} />
          </button>
          <button
            type="button"
            className={`ctrl-icon-btn ${playlistOpen ? "is-accent" : ""}`}
            title="Playlist & Queue (Ctrl+L)"
            onClick={onTogglePlaylist}
          >
            <ListMusic size={16} />
          </button>
          <button
            type="button"
            className={`ctrl-icon-btn ${miniPlayer ? "is-accent" : ""}`}
            title="Always on Top / Mini Player"
            onClick={onToggleMiniPlayer}
          >
            <PictureInPicture2 size={15} />
          </button>
          <button
            type="button"
            className={`ctrl-icon-btn ${fullscreen ? "is-accent" : ""}`}
            title="Fullscreen (F)"
            onClick={onToggleFullscreen}
          >
            {fullscreen ? <Minimize2 size={15} /> : <Maximize2 size={15} />}
          </button>
        </div>
      </div>
    </div>
  );
};
