import React, { useRef, useState } from "react";
import {
  AudioLines,
  Captions,
  ChevronRight,
  FolderPlus,
  RotateCcw,
  SlidersHorizontal,
  X,
} from "lucide-react";
import type { PlayerSnapshot } from "../types/vlc";

interface QuickControlsProps {
  player: PlayerSnapshot;
  open: boolean;
  onClose: () => void;
  onSetEqualizer: (enabled: boolean, bands: number[]) => void;
  onApplyPreset: (presetIdx: number) => void;
  onSetAudioDelay: (delayMs: number) => void;
  onSetSubtitleDelay: (delayMs: number) => void;
  onSetSubtitleTrack: (trackId: number) => void;
  onLoadSubtitleFile: () => void;
}

const BAND_FREQS = ["60", "170", "310", "600", "1k", "3k", "6k", "12k", "14k", "16k"];

export const QuickControls: React.FC<QuickControlsProps> = ({
  player,
  open,
  onClose,
  onSetEqualizer,
  onApplyPreset,
  onSetAudioDelay,
  onSetSubtitleDelay,
  onSetSubtitleTrack,
  onLoadSubtitleFile,
}) => {
  const [spatialExpanded, setSpatialExpanded] = useState(true);
  const [delayExpanded, setDelayExpanded] = useState(true);
  const [subsExpanded, setSubsExpanded] = useState(false);

  if (!open) return null;

  const updateBand = (index: number, dbValue: number) => {
    const next = [...player.eqBands];
    next[index] = Math.max(-20, Math.min(20, Number(dbValue.toFixed(1))));
    onSetEqualizer(true, next);
  };

  return (
    <aside className="quick-controls">
      <div className="qc-header">
        <span>Quick Controls</span>
        <button type="button" className="qc-close-btn" onClick={onClose} title="Close Quick Controls">
          <X size={15} />
        </button>
      </div>

      <div className="qc-scroll">
        {/* Spatial Audio / 10-Band EQ */}
        <div className="qc-card">
          <div className="qc-card-head">
            <button
              type="button"
              className="qc-card-title-btn"
              onClick={() => setSpatialExpanded((v) => !v)}
            >
              <AudioLines size={15} className="qc-icon" />
              <span>Spatial Audio</span>
            </button>
            <div className="qc-head-actions">
              <button
                type="button"
                className={`qc-toggle-pill ${player.eqEnabled ? "is-on" : ""}`}
                onClick={() => onSetEqualizer(!player.eqEnabled, player.eqBands)}
                title="Toggle Equalizer"
              >
                {player.eqEnabled ? "ON" : "OFF"}
              </button>
              <button
                type="button"
                className="qc-mini-btn"
                title="Reset Flat"
                onClick={() => onSetEqualizer(false, new Array(10).fill(0))}
              >
                <RotateCcw size={12} />
              </button>
            </div>
          </div>

          {spatialExpanded && (
            <>
              <div className="eq-grid">
                {player.eqBands.map((amp, idx) => (
                  <EqSlider
                    key={idx}
                    index={idx}
                    freq={BAND_FREQS[idx]}
                    value={amp}
                    enabled={player.eqEnabled}
                    onChange={(val) => updateBand(idx, val)}
                  />
                ))}
              </div>

              {player.eqPresets.length > 0 && (
                <div className="qc-preset-row">
                  <select
                    className="qc-select"
                    defaultValue=""
                    onChange={(e) => {
                      const val = Number(e.target.value);
                      if (!Number.isNaN(val)) onApplyPreset(val);
                    }}
                  >
                    <option value="" disabled>
                      Apply Preset...
                    </option>
                    {player.eqPresets.map((name, idx) => (
                      <option key={name} value={idx}>
                        {name}
                      </option>
                    ))}
                  </select>
                </div>
              )}
            </>
          )}
        </div>

        {/* Audio Track Delay */}
        <div className="qc-card">
          <button
            type="button"
            className="qc-card-head qc-accordion-btn"
            onClick={() => setDelayExpanded((v) => !v)}
          >
            <div className="qc-card-title">
              <SlidersHorizontal size={14} className="qc-icon" />
              <span>Audio Track Delay</span>
            </div>
            <ChevronRight
              size={14}
              className={`qc-chevron ${delayExpanded ? "is-open" : ""}`}
            />
          </button>

          {delayExpanded && (
            <div className="qc-delay-body">
              <div className="qc-delay-slider-wrap">
                <input
                  type="range"
                  min={-50}
                  max={50}
                  step={5}
                  value={Math.max(-50, Math.min(50, player.audioDelayMs))}
                  onChange={(e) => onSetAudioDelay(Number(e.target.value))}
                  className="qc-range"
                />
                <div className="qc-delay-ticks">
                  <span>-50ms</span>
                  <button
                    type="button"
                    className="qc-delay-val"
                    onClick={() => onSetAudioDelay(0)}
                    title="Click to reset to 0ms"
                  >
                    {player.audioDelayMs > 0 ? `+${player.audioDelayMs}` : player.audioDelayMs}ms
                  </button>
                  <span>+50ms</span>
                </div>
              </div>
            </div>
          )}
        </div>

        {/* Subtitles Sync */}
        <div className="qc-card">
          <button
            type="button"
            className="qc-card-head qc-accordion-btn"
            onClick={() => setSubsExpanded((v) => !v)}
          >
            <div className="qc-card-title">
              <Captions size={14} className="qc-icon" />
              <span>Subtitles Sync</span>
            </div>
            <ChevronRight
              size={14}
              className={`qc-chevron ${subsExpanded ? "is-open" : ""}`}
            />
          </button>

          {subsExpanded && (
            <div className="qc-delay-body">
              <div className="qc-delay-slider-wrap">
                <input
                  type="range"
                  min={-500}
                  max={500}
                  step={25}
                  value={Math.max(-500, Math.min(500, player.subtitleDelayMs))}
                  onChange={(e) => onSetSubtitleDelay(Number(e.target.value))}
                  className="qc-range"
                />
                <div className="qc-delay-ticks">
                  <span>-500ms</span>
                  <button
                    type="button"
                    className="qc-delay-val"
                    onClick={() => onSetSubtitleDelay(0)}
                    title="Reset subtitle sync"
                  >
                    {player.subtitleDelayMs > 0
                      ? `+${player.subtitleDelayMs}`
                      : player.subtitleDelayMs}
                    ms
                  </button>
                  <span>+500ms</span>
                </div>
              </div>

              {player.subtitleTracks.length > 0 && (
                <select
                  className="qc-select"
                  value={player.currentSubtitleTrack}
                  onChange={(e) => onSetSubtitleTrack(Number(e.target.value))}
                >
                  {player.subtitleTracks.map((t) => (
                    <option key={t.id} value={t.id}>
                      {t.name}
                    </option>
                  ))}
                </select>
              )}

              <button
                type="button"
                className="qc-load-sub-btn"
                onClick={onLoadSubtitleFile}
              >
                <FolderPlus size={13} />
                <span>Load .SRT / .ASS / .VTT</span>
              </button>
            </div>
          )}
        </div>
      </div>
    </aside>
  );
};

interface EqSliderProps {
  index: number;
  freq: string;
  value: number;
  enabled: boolean;
  onChange: (db: number) => void;
}

const EqSlider: React.FC<EqSliderProps> = ({ index, freq, value, onChange }) => {
  const trackRef = useRef<HTMLDivElement>(null);
  const pct = ((value + 20) / 40) * 100;

  const updateFromPointer = (clientY: number) => {
    const el = trackRef.current;
    if (!el) return;
    const rect = el.getBoundingClientRect();
    const ratio = 1 - Math.max(0, Math.min(1, (clientY - rect.top) / rect.height));
    const db = ratio * 40 - 20;
    onChange(db);
  };

  const handlePointerDown = (e: React.PointerEvent<HTMLDivElement>) => {
    e.currentTarget.setPointerCapture(e.pointerId);
    updateFromPointer(e.clientY);
  };

  const handlePointerMove = (e: React.PointerEvent<HTMLDivElement>) => {
    if (e.buttons !== 1) return;
    updateFromPointer(e.clientY);
  };

  return (
    <div className="eq-band" title={`${freq} Hz: ${value > 0 ? `+${value}` : value} dB`}>
      <div
        ref={trackRef}
        className="eq-track"
        onPointerDown={handlePointerDown}
        onPointerMove={handlePointerMove}
      >
        <div className="eq-track-bg" />
        <div className="eq-track-fill" style={{ height: `${pct}%` }} />
        <div className="eq-thumb" style={{ bottom: `calc(${pct}% - 5px)` }} />
      </div>
      <span className="eq-label">{index + 1}</span>
    </div>
  );
};
