import React from "react";
import { convertFileSrc } from "@tauri-apps/api/core";
import {
  Disc,
  FolderOpen,
  Globe,
  Play,
  Radio,
  RefreshCw,
  Trash2,
  X,
} from "lucide-react";
import { VlcConeSvg } from "./VlcConeSvg";
import type { ActiveModal, RecentMediaItem } from "../types/vlc";

interface HomeStageProps {
  recents: RecentMediaItem[];
  isDraggingFile: boolean;
  onOpenFile: () => void;
  onOpenModal: (modal: ActiveModal) => void;
  onPlayTarget: (target: string, title?: string, kind?: string, startMs?: number) => void;
  onRemoveRecent: (id: string) => void;
  onClearRecents: () => void;
}

const CURATED_STARTER_ITEMS: RecentMediaItem[] = [
  {
    id: "starter-bbb",
    title: "Big Buck Bunny — 4K Demo",
    subtitle: "HLS Stream · Sample Open Movie",
    pathOrUrl: "https://test-streams.mux.dev/x36xhzz/x36xhzz.m3u8",
    mediaKind: "stream",
    badge: "HLS · HD",
    positionMs: 0,
    durationMs: 0,
    isLive: false,
    thumbnailPath: null,
    gradient: "linear-gradient(135deg, #6b4322 0%, #241913 100%)",
    lastPlayedEpoch: 0,
  },
  {
    id: "starter-tears",
    title: "Tears of Steel — Open Sci-Fi",
    subtitle: "1080p · Blender Open Movie",
    pathOrUrl:
      "https://demo.unified-streaming.com/k8s/features/stable/video/tears-of-steel/tears-of-steel.ism/.m3u8",
    mediaKind: "stream",
    badge: "1080p · HLS",
    positionMs: 0,
    durationMs: 0,
    isLive: false,
    thumbnailPath: null,
    gradient: "linear-gradient(135deg, #273c4d 0%, #131b24 100%)",
    lastPlayedEpoch: 0,
  },
  {
    id: "starter-groovesalad",
    title: "SomaFM — Groove Salad",
    subtitle: "Internet Radio · Live Stream",
    pathOrUrl: "https://ice1.somafm.com/groovesalad-256-mp3",
    mediaKind: "audio",
    badge: "IPTV · Live",
    positionMs: 0,
    durationMs: 0,
    isLive: true,
    thumbnailPath: null,
    gradient: "linear-gradient(135deg, #25442b 0%, #121a15 100%)",
    lastPlayedEpoch: 0,
  },
  {
    id: "starter-swissjazz",
    title: "Radio Swiss Jazz",
    subtitle: "Audio Stream · Live Radio",
    pathOrUrl: "https://stream.srg-ssr.ch/m/rsj/mp3_128",
    mediaKind: "audio",
    badge: "Stereo · Radio",
    positionMs: 0,
    durationMs: 0,
    isLive: true,
    thumbnailPath: null,
    gradient: "linear-gradient(135deg, #3f2848 0%, #171420 100%)",
    lastPlayedEpoch: 0,
  },
];

export const HomeStage: React.FC<HomeStageProps> = ({
  recents,
  isDraggingFile,
  onOpenFile,
  onOpenModal,
  onPlayTarget,
  onRemoveRecent,
  onClearRecents,
}) => {
  const displayCards = recents.length > 0 ? recents.slice(0, 4) : CURATED_STARTER_ITEMS;
  const showingStarters = recents.length === 0;

  return (
    <div className="home-stage">
      <div className={`dropzone-hero ${isDraggingFile ? "is-dragover" : ""}`}>
        <div className="cone-ring">
          <div className="cone-ambient-glow" />
          <VlcConeSvg size={114} glow />
        </div>

        <h1 className="hero-title">Drop media here to play, or browse files</h1>
        <p className="hero-subtitle">
          Supports AV1, HEVC, ProRes, 4K/8K HDR, MKV, FLAC, IPTV streams
        </p>

        <div className="action-row">
          <button type="button" className="action-pill" onClick={onOpenFile}>
            <FolderOpen size={15} />
            <span>Open File</span>
          </button>
          <button
            type="button"
            className="action-pill"
            onClick={() => onOpenModal("network")}
          >
            <Globe size={15} />
            <span>Open Network Stream</span>
          </button>
          <button
            type="button"
            className="action-pill"
            onClick={() => onOpenModal("disc")}
          >
            <Disc size={15} />
            <span>Open Disc / Drive</span>
          </button>
          <button
            type="button"
            className="action-pill"
            onClick={() => onOpenModal("iptv")}
          >
            <Radio size={15} />
            <span>IPTV &amp; Radio</span>
          </button>
          <button
            type="button"
            className="action-pill"
            onClick={() => onOpenModal("convert")}
          >
            <RefreshCw size={15} />
            <span>Convert / Stream</span>
          </button>
        </div>
      </div>

      <section className="recents-section">
        <div className="recents-header">
          <h2>
            Continue Watching &amp; Recents
            {showingStarters && <span className="recents-tag">Sample Streams</span>}
          </h2>
          {!showingStarters && (
            <button
              type="button"
              className="recents-clear-btn"
              onClick={onClearRecents}
              title="Clear Recent History"
            >
              <Trash2 size={13} />
              <span>Clear</span>
            </button>
          )}
        </div>

        <div className="recents-grid">
          {displayCards.map((item) => {
            const pct =
              item.durationMs > 0
                ? Math.min(100, Math.max(4, (item.positionMs / item.durationMs) * 100))
                : item.isLive
                ? 100
                : 0;
            const thumbSrc = item.thumbnailPath ? convertFileSrc(item.thumbnailPath) : null;

            return (
              <div
                key={item.id}
                className="recent-card"
                onClick={() =>
                  onPlayTarget(
                    item.pathOrUrl,
                    item.title,
                    item.mediaKind,
                    item.positionMs
                  )
                }
              >
                <div
                  className="recent-thumb"
                  style={{ background: item.gradient }}
                >
                  {thumbSrc ? (
                    <img src={thumbSrc} alt={item.title} className="recent-thumb-img" />
                  ) : (
                    <div className="recent-thumb-art">
                      {item.mediaKind === "audio" ? (
                        <div className="album-square">
                          <VlcConeSvg size={38} glow={false} />
                        </div>
                      ) : (
                        <div className="film-preview-mark">
                          <span className="preview-badge">{item.badge}</span>
                        </div>
                      )}
                    </div>
                  )}

                  <div className="recent-play-overlay">
                    <div className="recent-play-circle">
                      <Play size={16} fill="currentColor" />
                    </div>
                  </div>

                  {!showingStarters && (
                    <button
                      type="button"
                      className="recent-remove-btn"
                      title="Remove from recents"
                      onClick={(e) => {
                        e.stopPropagation();
                        onRemoveRecent(item.id);
                      }}
                    >
                      <X size={12} />
                    </button>
                  )}

                  {pct > 0 && (
                    <div className="recent-progress-track">
                      <div
                        className={`recent-progress-fill ${item.isLive ? "is-live" : ""}`}
                        style={{ width: `${pct}%` }}
                      />
                    </div>
                  )}
                </div>

                <div className="recent-meta">
                  <div className="recent-title" title={item.title}>
                    {item.title}
                  </div>
                  <div className="recent-sub">
                    {item.isLive ? (
                      <>
                        <span>{item.badge.split("·")[0].trim()} · </span>
                        <span className="live-dot-text">Live Now</span>
                      </>
                    ) : (
                      item.subtitle
                    )}
                  </div>
                </div>
              </div>
            );
          })}
        </div>
      </section>
    </div>
  );
};
