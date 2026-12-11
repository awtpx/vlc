import React, { useEffect, useRef, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { Check } from "lucide-react";
import type { ActiveModal, PlayerSnapshot, RecentMediaItem } from "../types/vlc";

interface MenuBarProps {
  player: PlayerSnapshot;
  recents: RecentMediaItem[];
  quickControlsOpen: boolean;
  playlistOpen: boolean;
  fullscreen: boolean;
  alwaysOnTop: boolean;
  onOpenFile: () => void;
  onOpenFolder: () => void;
  onLoadSubtitleFile: () => void;
  onOpenModal: (modal: ActiveModal) => void;
  onTogglePlayPause: () => void;
  onStop: () => void;
  onPrev: () => void;
  onNext: () => void;
  onSeekRelative: (deltaMs: number) => void;
  onSetRate: (rate: number) => void;
  onToggleMute: () => void;
  onSetVolume: (vol: number) => void;
  onSetAudioTrack: (id: number) => void;
  onSetVideoTrack: (id: number) => void;
  onSetSubtitleTrack: (id: number) => void;
  onSetAspectRatio: (aspect: string) => void;
  onSetAudioDelay: (ms: number) => void;
  onSetSubtitleDelay: (ms: number) => void;
  onTakeSnapshot: () => void;
  onToggleFullscreen: () => void;
  onToggleAlwaysOnTop: () => void;
  onToggleQuickControls: () => void;
  onTogglePlaylist: () => void;
  onPlayTarget: (target: string, title?: string, kind?: string, startMs?: number) => void;
}

type MenuKey = "Media" | "Playback" | "Audio" | "Video" | "Subtitles" | "Tools" | "View";
const MENUS: MenuKey[] = ["Media", "Playback", "Audio", "Video", "Subtitles", "Tools", "View"];
const SPEEDS = [0.25, 0.5, 0.75, 1.0, 1.25, 1.5, 2.0];
const ASPECTS = ["Default", "16:9", "4:3", "21:9", "1:1", "16:10"];

export const MenuBar: React.FC<MenuBarProps> = (props) => {
  const [openMenu, setOpenMenu] = useState<MenuKey | null>(null);
  const barRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const onDocDown = (e: MouseEvent) => {
      if (barRef.current && !barRef.current.contains(e.target as Node)) {
        setOpenMenu(null);
      }
    };
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") setOpenMenu(null);
    };
    document.addEventListener("mousedown", onDocDown);
    window.addEventListener("keydown", onKey);
    return () => {
      document.removeEventListener("mousedown", onDocDown);
      window.removeEventListener("keydown", onKey);
    };
  }, []);

  const act = (fn: () => void) => {
    setOpenMenu(null);
    fn();
  };

  return (
    <nav className="menubar" ref={barRef}>
      {MENUS.map((menu) => (
        <div key={menu} className="menu-root">
          <button
            type="button"
            className={`menu-trigger ${openMenu === menu ? "is-open" : ""}`}
            onClick={() => setOpenMenu((cur) => (cur === menu ? null : menu))}
            onMouseEnter={() => {
              if (openMenu && openMenu !== menu) setOpenMenu(menu);
            }}
          >
            {menu}
          </button>

          {openMenu === menu && (
            <div className="menu-dropdown">
              {menu === "Media" && (
                <>
                  <MenuItem label="Open File..." shortcut="Ctrl+O" onClick={() => act(props.onOpenFile)} />
                  <MenuItem label="Open Folder..." onClick={() => act(props.onOpenFolder)} />
                  <MenuItem
                    label="Open Network Stream..."
                    shortcut="Ctrl+N"
                    onClick={() => act(() => props.onOpenModal("network"))}
                  />
                  <MenuItem
                    label="Open Disc / Drive..."
                    shortcut="Ctrl+D"
                    onClick={() => act(() => props.onOpenModal("disc"))}
                  />
                  <MenuItem
                    label="IPTV & Radio Channels..."
                    onClick={() => act(() => props.onOpenModal("iptv"))}
                  />
                  <MenuSep />
                  <MenuItem
                    label="Convert / Stream..."
                    shortcut="Ctrl+R"
                    onClick={() => act(() => props.onOpenModal("convert"))}
                  />
                  {props.recents.length > 0 && (
                    <>
                      <MenuSep />
                      <div className="menu-section-title">Recent Media</div>
                      {props.recents.slice(0, 4).map((r) => (
                        <MenuItem
                          key={r.id}
                          label={r.title}
                          onClick={() =>
                            act(() =>
                              props.onPlayTarget(r.pathOrUrl, r.title, r.mediaKind, r.positionMs)
                            )
                          }
                        />
                      ))}
                    </>
                  )}
                  <MenuSep />
                  <MenuItem
                    label="Quit"
                    shortcut="Ctrl+Q"
                    onClick={() => act(() => getCurrentWindow().close())}
                  />
                </>
              )}

              {menu === "Playback" && (
                <>
                  <MenuItem
                    label={props.player.state === "playing" ? "Pause" : "Play"}
                    shortcut="Space"
                    onClick={() => act(props.onTogglePlayPause)}
                  />
                  <MenuItem label="Stop" shortcut="S" onClick={() => act(props.onStop)} />
                  <MenuItem label="Previous" shortcut="P" onClick={() => act(props.onPrev)} />
                  <MenuItem label="Next" shortcut="N" onClick={() => act(props.onNext)} />
                  <MenuSep />
                  <MenuItem
                    label="Jump Forward +10s"
                    shortcut="→"
                    onClick={() => act(() => props.onSeekRelative(10000))}
                  />
                  <MenuItem
                    label="Jump Backward -10s"
                    shortcut="←"
                    onClick={() => act(() => props.onSeekRelative(-10000))}
                  />
                  <MenuSep />
                  <div className="menu-section-title">Playback Speed</div>
                  {SPEEDS.map((sp) => (
                    <MenuItem
                      key={sp}
                      label={`${sp.toFixed(2).replace(/\.00$/, ".0")}x`}
                      checked={Math.abs(props.player.rate - sp) < 0.05}
                      onClick={() => act(() => props.onSetRate(sp))}
                    />
                  ))}
                </>
              )}

              {menu === "Audio" && (
                <>
                  <MenuItem
                    label={props.player.muted ? "Unmute" : "Mute"}
                    shortcut="M"
                    checked={props.player.muted}
                    onClick={() => act(props.onToggleMute)}
                  />
                  <MenuItem
                    label="Volume Up (+10%)"
                    shortcut="↑"
                    onClick={() => act(() => props.onSetVolume(Math.min(200, props.player.volume + 10)))}
                  />
                  <MenuItem
                    label="Volume Down (-10%)"
                    shortcut="↓"
                    onClick={() => act(() => props.onSetVolume(Math.max(0, props.player.volume - 10)))}
                  />
                  <MenuItem
                    label="Audio Delay Reset (0ms)"
                    onClick={() => act(() => props.onSetAudioDelay(0))}
                  />
                  <MenuSep />
                  <div className="menu-section-title">Audio Tracks</div>
                  {props.player.audioTracks.length === 0 ? (
                    <div className="menu-muted">No active audio tracks</div>
                  ) : (
                    props.player.audioTracks.map((t) => (
                      <MenuItem
                        key={t.id}
                        label={t.name}
                        checked={props.player.currentAudioTrack === t.id}
                        onClick={() => act(() => props.onSetAudioTrack(t.id))}
                      />
                    ))
                  )}
                </>
              )}

              {menu === "Video" && (
                <>
                  <MenuItem
                    label={props.fullscreen ? "Exit Fullscreen" : "Fullscreen"}
                    shortcut="F"
                    checked={props.fullscreen}
                    onClick={() => act(props.onToggleFullscreen)}
                  />
                  <MenuItem
                    label="Always on Top"
                    checked={props.alwaysOnTop}
                    onClick={() => act(props.onToggleAlwaysOnTop)}
                  />
                  <MenuItem
                    label="Take Snapshot"
                    shortcut="Shift+S"
                    onClick={() => act(props.onTakeSnapshot)}
                  />
                  <MenuSep />
                  <div className="menu-section-title">Aspect Ratio</div>
                  {ASPECTS.map((ar) => (
                    <MenuItem
                      key={ar}
                      label={ar}
                      checked={props.player.aspectRatio === ar}
                      onClick={() => act(() => props.onSetAspectRatio(ar))}
                    />
                  ))}
                  {props.player.videoTracks.length > 0 && (
                    <>
                      <MenuSep />
                      <div className="menu-section-title">Video Tracks</div>
                      {props.player.videoTracks.map((t) => (
                        <MenuItem
                          key={t.id}
                          label={t.name}
                          checked={props.player.currentVideoTrack === t.id}
                          onClick={() => act(() => props.onSetVideoTrack(t.id))}
                        />
                      ))}
                    </>
                  )}
                </>
              )}

              {menu === "Subtitles" && (
                <>
                  <MenuItem
                    label="Add Subtitle File (.srt / .ass / .vtt)..."
                    onClick={() => act(props.onLoadSubtitleFile)}
                  />
                  <MenuItem
                    label="Subtitle Delay +50ms"
                    onClick={() => act(() => props.onSetSubtitleDelay(props.player.subtitleDelayMs + 50))}
                  />
                  <MenuItem
                    label="Subtitle Delay -50ms"
                    onClick={() => act(() => props.onSetSubtitleDelay(props.player.subtitleDelayMs - 50))}
                  />
                  <MenuItem
                    label="Reset Subtitle Sync"
                    onClick={() => act(() => props.onSetSubtitleDelay(0))}
                  />
                  <MenuSep />
                  <div className="menu-section-title">Subtitle Tracks</div>
                  {props.player.subtitleTracks.length === 0 ? (
                    <div className="menu-muted">No subtitle tracks loaded</div>
                  ) : (
                    props.player.subtitleTracks.map((t) => (
                      <MenuItem
                        key={t.id}
                        label={t.name}
                        checked={props.player.currentSubtitleTrack === t.id}
                        onClick={() => act(() => props.onSetSubtitleTrack(t.id))}
                      />
                    ))
                  )}
                </>
              )}

              {menu === "Tools" && (
                <>
                  <MenuItem
                    label="Quick Controls & Equalizer"
                    shortcut="Ctrl+E"
                    checked={props.quickControlsOpen}
                    onClick={() => act(props.onToggleQuickControls)}
                  />
                  <MenuItem
                    label="Media & Codec Information"
                    shortcut="Ctrl+I"
                    onClick={() => act(() => props.onOpenModal("mediaInfo"))}
                  />
                  <MenuItem
                    label="Convert / Transcode Media..."
                    shortcut="Ctrl+R"
                    onClick={() => act(() => props.onOpenModal("convert"))}
                  />
                  <MenuSep />
                  <MenuItem
                    label="Preferences..."
                    shortcut="Ctrl+,"
                    onClick={() => act(() => props.onOpenModal("settings"))}
                  />
                </>
              )}

              {menu === "View" && (
                <>
                  <MenuItem
                    label="Quick Controls Sidebar"
                    shortcut="Ctrl+E"
                    checked={props.quickControlsOpen}
                    onClick={() => act(props.onToggleQuickControls)}
                  />
                  <MenuItem
                    label="Playlist & Queue Drawer"
                    shortcut="Ctrl+L"
                    checked={props.playlistOpen}
                    onClick={() => act(props.onTogglePlaylist)}
                  />
                  <MenuItem
                    label="Always on Top"
                    checked={props.alwaysOnTop}
                    onClick={() => act(props.onToggleAlwaysOnTop)}
                  />
                  <MenuItem
                    label="Fullscreen"
                    shortcut="F"
                    checked={props.fullscreen}
                    onClick={() => act(props.onToggleFullscreen)}
                  />
                </>
              )}
            </div>
          )}
        </div>
      ))}
    </nav>
  );
};

interface MenuItemProps {
  label: string;
  shortcut?: string;
  checked?: boolean;
  onClick: () => void;
}

const MenuItem: React.FC<MenuItemProps> = ({ label, shortcut, checked, onClick }) => (
  <button type="button" className="menu-item" onClick={onClick}>
    <span className="menu-check">{checked ? <Check size={13} /> : null}</span>
    <span className="menu-label">{label}</span>
    {shortcut && <span className="menu-shortcut">{shortcut}</span>}
  </button>
);

const MenuSep: React.FC = () => <div className="menu-separator" />;
