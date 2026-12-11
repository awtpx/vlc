import React, { useEffect, useMemo, useRef, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import {
  MonitorPlay,
  Play,
  Puzzle,
  Radio,
  Search,
  Settings,
  User,
  X,
} from "lucide-react";
import { VlcConeSvg } from "./VlcConeSvg";
import type {
  ActiveModal,
  IptvChannel,
  PlayerSnapshot,
  RecentMediaItem,
} from "../types/vlc";

interface TitleBarProps {
  player: PlayerSnapshot;
  recents: RecentMediaItem[];
  iptvChannels: IptvChannel[];
  miniPlayer: boolean;
  onToggleMiniPlayer: () => void;
  onOpenModal: (modal: ActiveModal) => void;
  onPlayTarget: (target: string, title?: string, kind?: string, startMs?: number) => void;
}

export const TitleBar: React.FC<TitleBarProps> = ({
  player,
  recents,
  iptvChannels,
  miniPlayer,
  onToggleMiniPlayer,
  onOpenModal,
  onPlayTarget,
}) => {
  const [query, setQuery] = useState("");
  const [focused, setFocused] = useState(false);
  const inputRef = useRef<HTMLInputElement>(null);
  const wrapRef = useRef<HTMLDivElement>(null);

  const isPlaying = player.state !== "idle" && Boolean(player.pathOrUrl);

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        inputRef.current?.focus();
        inputRef.current?.select();
        setFocused(true);
      } else if (e.key === "Escape" && focused) {
        setFocused(false);
        inputRef.current?.blur();
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [focused]);

  useEffect(() => {
    const onDocClick = (e: MouseEvent) => {
      if (wrapRef.current && !wrapRef.current.contains(e.target as Node)) {
        setFocused(false);
      }
    };
    document.addEventListener("mousedown", onDocClick);
    return () => document.removeEventListener("mousedown", onDocClick);
  }, []);

  const looksLikeUrlOrPath = useMemo(() => {
    const q = query.trim();
    return (
      q.includes("://") ||
      /^[a-zA-Z]:[\\/]/.test(q) ||
      q.startsWith("\\\\") ||
      q.startsWith("/")
    );
  }, [query]);

  const matches = useMemo(() => {
    const q = query.trim().toLowerCase();
    const recMatches = recents
      .filter(
        (r) =>
          !q ||
          r.title.toLowerCase().includes(q) ||
          r.pathOrUrl.toLowerCase().includes(q)
      )
      .slice(0, 4);
    const chMatches = iptvChannels
      .filter(
        (c) =>
          !q ||
          c.name.toLowerCase().includes(q) ||
          c.group.toLowerCase().includes(q)
      )
      .slice(0, 4);
    return { recMatches, chMatches };
  }, [query, recents, iptvChannels]);

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    const q = query.trim();
    if (!q) return;
    if (looksLikeUrlOrPath) {
      onPlayTarget(q);
      setFocused(false);
      inputRef.current?.blur();
      return;
    }
    if (matches.recMatches[0]) {
      const r = matches.recMatches[0];
      onPlayTarget(r.pathOrUrl, r.title, r.mediaKind, r.positionMs);
      setFocused(false);
      return;
    }
    if (matches.chMatches[0]) {
      const c = matches.chMatches[0];
      onPlayTarget(c.url, c.name, c.isRadio ? "audio" : "stream", 0);
      setFocused(false);
    }
  };

  const win = getCurrentWindow();

  return (
    <header className="titlebar" data-tauri-drag-region>
      <div className="titlebar-left" data-tauri-drag-region>
        <div className="traffic-lights">
          <button
            type="button"
            className="traffic-btn traffic-close"
            title="Close"
            onClick={() => win.close()}
          >
            <span>×</span>
          </button>
          <button
            type="button"
            className="traffic-btn traffic-min"
            title="Minimize"
            onClick={() => win.minimize()}
          >
            <span>−</span>
          </button>
          <button
            type="button"
            className="traffic-btn traffic-max"
            title="Maximize / Restore"
            onClick={() => win.toggleMaximize()}
          >
            <span>+</span>
          </button>
        </div>

        <div className="brand-block" data-tauri-drag-region>
          <VlcConeSvg size={28} glow />
          <div className="brand-text" data-tauri-drag-region>
            <div className="brand-title" data-tauri-drag-region>
              {isPlaying ? player.title : "VLC Media Player"}
            </div>
            <div className="brand-subtitle" data-tauri-drag-region>
              {player.codecSummary || "4K · HDR10+ · AV1 · Dolby Atmos"}
            </div>
          </div>
        </div>
      </div>

      <div className="titlebar-center" ref={wrapRef}>
        <form className={`search-pill ${focused ? "is-focused" : ""}`} onSubmit={handleSubmit}>
          <Search size={14} className="search-icon" />
          <input
            ref={inputRef}
            type="text"
            value={query}
            onFocus={() => setFocused(true)}
            onChange={(e) => {
              setQuery(e.target.value);
              setFocused(true);
            }}
            placeholder="Search media, enter stream URL, or press ⌘K..."
          />
          {query && (
            <button
              type="button"
              className="search-clear"
              onClick={() => setQuery("")}
              title="Clear"
            >
              <X size={13} />
            </button>
          )}
        </form>

        {focused && (
          <div className="command-popover">
            {looksLikeUrlOrPath && (
              <button
                type="button"
                className="command-item is-primary"
                onClick={() => {
                  onPlayTarget(query.trim());
                  setFocused(false);
                }}
              >
                <Play size={14} />
                <div className="command-item-text">
                  <div className="command-item-title">Play stream or media path</div>
                  <div className="command-item-sub">{query.trim()}</div>
                </div>
                <span className="command-kbd">Enter</span>
              </button>
            )}

            {matches.recMatches.length > 0 && (
              <div className="command-group">
                <div className="command-group-label">Recent Media</div>
                {matches.recMatches.map((item) => (
                  <button
                    key={item.id}
                    type="button"
                    className="command-item"
                    onClick={() => {
                      onPlayTarget(item.pathOrUrl, item.title, item.mediaKind, item.positionMs);
                      setFocused(false);
                    }}
                  >
                    <Play size={13} />
                    <div className="command-item-text">
                      <div className="command-item-title">{item.title}</div>
                      <div className="command-item-sub">{item.subtitle}</div>
                    </div>
                  </button>
                ))}
              </div>
            )}

            {matches.chMatches.length > 0 && (
              <div className="command-group">
                <div className="command-group-label">IPTV &amp; Radio</div>
                {matches.chMatches.map((ch) => (
                  <button
                    key={ch.id}
                    type="button"
                    className="command-item"
                    onClick={() => {
                      onPlayTarget(ch.url, ch.name, ch.isRadio ? "audio" : "stream", 0);
                      setFocused(false);
                    }}
                  >
                    <Radio size={13} />
                    <div className="command-item-text">
                      <div className="command-item-title">{ch.name}</div>
                      <div className="command-item-sub">{ch.group}</div>
                    </div>
                  </button>
                ))}
              </div>
            )}

            {!looksLikeUrlOrPath &&
              matches.recMatches.length === 0 &&
              matches.chMatches.length === 0 && (
                <div className="command-empty">
                  Paste any HTTP/RTSP/HLS stream URL or local file path and press Enter.
                </div>
              )}
          </div>
        )}
      </div>

      <div className="titlebar-right">
        <button
          type="button"
          className={`header-icon-btn ${miniPlayer ? "is-active" : ""}`}
          title="Always on Top / Mini Player"
          onClick={onToggleMiniPlayer}
        >
          <MonitorPlay size={16} />
        </button>
        <button
          type="button"
          className="header-icon-btn"
          title="Codec & Media Information (Ctrl+I)"
          onClick={() => onOpenModal("mediaInfo")}
        >
          <Puzzle size={16} />
        </button>
        <button
          type="button"
          className="header-icon-btn"
          title="Preferences (Ctrl+,)"
          onClick={() => onOpenModal("settings")}
        >
          <Settings size={16} />
        </button>
        <button
          type="button"
          className="header-icon-btn"
          title="Library & History"
          onClick={() => onOpenModal("profile")}
        >
          <User size={16} />
        </button>
      </div>
    </header>
  );
};
