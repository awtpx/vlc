import React from "react";
import { ListMusic, Music, Play, Plus, Repeat, Repeat1, Trash2, Video, X } from "lucide-react";
import type { PlaylistPayload } from "../types/vlc";

interface PlaylistDrawerProps {
  open: boolean;
  playlist: PlaylistPayload;
  onClose: () => void;
  onAddFiles: () => void;
  onPlayEntry: (pathOrUrl: string, title: string, kind: string) => void;
  onRemoveEntry: (id: string) => void;
  onCycleRepeat: () => void;
}

export const PlaylistDrawer: React.FC<PlaylistDrawerProps> = ({
  open,
  playlist,
  onClose,
  onAddFiles,
  onPlayEntry,
  onRemoveEntry,
  onCycleRepeat,
}) => {
  if (!open) return null;

  return (
    <aside className="quick-controls playlist-drawer">
      <div className="qc-header">
        <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
          <ListMusic size={15} className="qc-icon" />
          <span>Queue ({playlist.items.length})</span>
        </div>
        <div style={{ display: "flex", alignItems: "center", gap: 4 }}>
          <button
            type="button"
            className={`qc-mini-btn ${playlist.repeatMode !== "off" ? "is-accent" : ""}`}
            title={`Repeat: ${playlist.repeatMode}`}
            onClick={onCycleRepeat}
          >
            {playlist.repeatMode === "one" ? <Repeat1 size={14} /> : <Repeat size={14} />}
          </button>
          <button type="button" className="qc-mini-btn" title="Add Files to Queue" onClick={onAddFiles}>
            <Plus size={14} />
          </button>
          <button type="button" className="qc-close-btn" title="Close Queue" onClick={onClose}>
            <X size={15} />
          </button>
        </div>
      </div>

      <div className="qc-scroll">
        {playlist.items.length === 0 ? (
          <div className="playlist-empty">
            <p>Queue is empty.</p>
            <button type="button" className="action-pill" onClick={onAddFiles}>
              <Plus size={14} />
              <span>Add Media Files</span>
            </button>
          </div>
        ) : (
          <div className="playlist-list">
            {playlist.items.map((item, idx) => {
              const active = playlist.currentIndex === idx;
              return (
                <div
                  key={item.id}
                  className={`playlist-row ${active ? "is-active" : ""}`}
                  onClick={() => onPlayEntry(item.pathOrUrl, item.title, item.mediaKind)}
                >
                  <div className="playlist-row-icon">
                    {active ? (
                      <Play size={13} fill="currentColor" />
                    ) : item.mediaKind === "audio" ? (
                      <Music size={13} />
                    ) : (
                      <Video size={13} />
                    )}
                  </div>
                  <div className="playlist-row-text">
                    <div className="playlist-row-title">{item.title}</div>
                    <div className="playlist-row-sub">{item.mediaKind.toUpperCase()}</div>
                  </div>
                  <button
                    type="button"
                    className="playlist-del-btn"
                    title="Remove"
                    onClick={(e) => {
                      e.stopPropagation();
                      onRemoveEntry(item.id);
                    }}
                  >
                    <Trash2 size={12} />
                  </button>
                </div>
              );
            })}
          </div>
        )}
      </div>
    </aside>
  );
};
