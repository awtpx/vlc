import React, { useEffect, useRef, useState } from "react";
import { Loader2, Music, Pause, Play, Square, Volume2 } from "lucide-react";
import { vlcApi } from "../services/vlcApi";
import { VlcConeSvg } from "./VlcConeSvg";
import type { PlayerSnapshot } from "../types/vlc";

interface VideoStageProps {
  player: PlayerSnapshot;
  fullscreen: boolean;
  quickControlsOpen: boolean;
  playlistOpen: boolean;
  onTogglePlayPause: () => void;
  onToggleFullscreen: () => void;
  onAdjustVolume: (delta: number) => void;
  onStop: () => void;
}

export const VideoStage: React.FC<VideoStageProps> = ({
  player,
  fullscreen,
  quickControlsOpen,
  playlistOpen,
  onTogglePlayPause,
  onToggleFullscreen,
  onAdjustVolume,
  onStop,
}) => {
  const stageRef = useRef<HTMLDivElement>(null);
  const [osd, setOsd] = useState<string | null>(null);
  const osdTimerRef = useRef<number | null>(null);
  const lastStateRef = useRef<string>(player.state);

  const showVideoSurface =
    player.state !== "idle" &&
    player.state !== "stopped" &&
    player.state !== "ended" &&
    player.state !== "error" &&
    player.hasVideo;

  const isPlaying = player.state === "playing";
  const isBuffering = player.state === "opening" || player.state === "buffering";

  const triggerOsd = (text: string) => {
    setOsd(text);
    if (osdTimerRef.current) window.clearTimeout(osdTimerRef.current);
    osdTimerRef.current = window.setTimeout(() => setOsd(null), 950);
  };

  useEffect(() => {
    if (lastStateRef.current !== player.state) {
      if (player.state === "paused") triggerOsd("Paused");
      else if (player.state === "playing" && lastStateRef.current === "paused") triggerOsd("Playing");
      lastStateRef.current = player.state;
    }
  }, [player.state]);

  // Synchronize exact screen viewport rectangle with native Win32 video_hwnd
  useEffect(() => {
    const syncRect = () => {
      const el = stageRef.current;
      if (!el || !showVideoSurface) {
        void vlcApi.setVideoViewport(0, 0, 0, 0, false, fullscreen);
        return;
      }
      const rect = el.getBoundingClientRect();
      const dpr = window.devicePixelRatio || 1;
      void vlcApi.setVideoViewport(
        rect.left * dpr,
        rect.top * dpr,
        rect.width * dpr,
        rect.height * dpr,
        true,
        fullscreen
      );
    };

    syncRect();
    const ro = new ResizeObserver(syncRect);
    if (stageRef.current) ro.observe(stageRef.current);
    window.addEventListener("resize", syncRect);

    return () => {
      ro.disconnect();
      window.removeEventListener("resize", syncRect);
    };
  }, [showVideoSurface, fullscreen, quickControlsOpen, playlistOpen]);

  useEffect(() => {
    return () => {
      void vlcApi.setVideoViewport(0, 0, 0, 0, false, false);
    };
  }, []);

  const handleWheel = (e: React.WheelEvent) => {
    const delta = e.deltaY < 0 ? 5 : -5;
    onAdjustVolume(delta);
    const nextVol = Math.max(0, Math.min(200, player.volume + delta));
    triggerOsd(`Volume ${nextVol}%`);
  };

  return (
    <div
      ref={stageRef}
      className={`video-stage ${showVideoSurface ? "is-transparent-video" : "is-audio-stage"}`}
      onClick={onTogglePlayPause}
      onDoubleClick={onToggleFullscreen}
      onWheel={handleWheel}
    >
      {/* Audio-only visualization stage */}
      {!showVideoSurface && player.state !== "error" && (
        <div className="audio-now-playing" onClick={(e) => e.stopPropagation()}>
          <div className={`audio-disc ${isPlaying ? "is-spinning" : ""}`}>
            <VlcConeSvg size={72} glow />
          </div>
          <h2 className="audio-np-title">{player.title}</h2>
          <p className="audio-np-sub">
            {player.artist || player.album || player.codecSummary || "Audio Playback"}
          </p>

          <div className={`audio-eq-bars ${isPlaying ? "is-animating" : ""}`}>
            {Array.from({ length: 18 }).map((_, i) => (
              <span
                key={i}
                style={{
                  animationDelay: `${(i % 7) * 0.11}s`,
                  height: `${24 + ((i * 19) % 60)}%`,
                }}
              />
            ))}
          </div>

          <div className="audio-np-actions">
            <button type="button" className="action-pill" onClick={onTogglePlayPause}>
              {isPlaying ? <Pause size={14} /> : <Play size={14} />}
              <span>{isPlaying ? "Pause" : "Resume"}</span>
            </button>
            <button type="button" className="action-pill" onClick={onStop}>
              <Square size={13} />
              <span>Return Home</span>
            </button>
          </div>
        </div>
      )}

      {/* Error state */}
      {player.state === "error" && (
        <div className="error-stage" onClick={(e) => e.stopPropagation()}>
          <VlcConeSvg size={64} glow={false} />
          <h3>Unable to play media</h3>
          <p>{player.errorMessage || "Unsupported source or unreachable stream."}</p>
          <button type="button" className="action-pill" onClick={onStop}>
            Return to Home
          </button>
        </div>
      )}

      {/* Buffering / Opening indicator */}
      {isBuffering && (
        <div className="stage-buffering">
          <Loader2 size={24} className="spin" />
          <span>{player.state === "opening" ? "Opening media..." : "Buffering..."}</span>
        </div>
      )}

      {/* OSD Feedback */}
      {osd && (
        <div className="stage-osd">
          {osd.startsWith("Volume") ? <Volume2 size={16} /> : <Music size={15} />}
          <span>{osd}</span>
        </div>
      )}

      {/* Subtle return-home chip when playing video */}
      {showVideoSurface && !fullscreen && (
        <button
          type="button"
          className="stage-stop-chip"
          title="Stop & Return to Home (S)"
          onClick={(e) => {
            e.stopPropagation();
            onStop();
          }}
        >
          <Square size={11} fill="currentColor" />
          <span>Stop</span>
        </button>
      )}
    </div>
  );
};
