import React, { useCallback, useEffect, useRef, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { open as openDialog } from "@tauri-apps/plugin-dialog";
import { BottomControlBar } from "./components/BottomControlBar";
import { HomeStage } from "./components/HomeStage";
import { MenuBar } from "./components/MenuBar";
import { Modals } from "./components/Modals";
import { PlaylistDrawer } from "./components/PlaylistDrawer";
import { QuickControls } from "./components/QuickControls";
import { TitleBar } from "./components/TitleBar";
import { VideoStage } from "./components/VideoStage";
import { vlcApi } from "./services/vlcApi";
import type {
  ActiveModal,
  ConvertProgress,
  PersistedState,
  PlayerSnapshot,
  PlaylistPayload,
} from "./types/vlc";

const INITIAL_PLAYER: PlayerSnapshot = {
  state: "idle",
  title: "VLC Media Player",
  artist: "",
  album: "",
  pathOrUrl: "",
  mediaKind: "video",
  hasVideo: false,
  timeMs: 0,
  durationMs: 0,
  position: 0,
  rate: 1.0,
  volume: 100,
  muted: false,
  audioDelayMs: 0,
  subtitleDelayMs: 0,
  aspectRatio: "Default",
  videoWidth: 0,
  videoHeight: 0,
  codecSummary: "4K · HDR10+ · AV1 · Dolby Atmos",
  currentAudioTrack: -1,
  currentVideoTrack: -1,
  currentSubtitleTrack: -1,
  audioTracks: [],
  videoTracks: [],
  subtitleTracks: [],
  audioDevices: [],
  currentAudioDevice: "",
  chaptersCount: 0,
  currentChapter: 0,
  stats: {
    readBytes: 0,
    inputBitrateKbps: 0,
    demuxBitrateKbps: 0,
    decodedVideo: 0,
    decodedAudio: 0,
    displayedPictures: 0,
    lostPictures: 0,
    playedAbuffers: 0,
    lostAbuffers: 0,
  },
  tracksDetail: [],
  eqEnabled: false,
  eqBands: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
  eqPresets: [],
  vlcVersion: "",
  vlcDir: "",
  errorMessage: null,
};

const INITIAL_PERSISTED: PersistedState = {
  recents: [],
  recentUrls: [],
  iptvChannels: [],
  settings: {
    hardwareAcceleration: true,
    defaultVolume: 100,
    maxVolumeBoost: 200,
    skipSeconds: 10,
    autoLoadSubtitles: true,
    resumePlayback: true,
    networkCachingMs: 1000,
  },
  eqBands: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
  eqEnabled: false,
};

const SUB_EXTENSIONS = [".srt", ".ass", ".ssa", ".vtt", ".sub", ".smi"];

export const App: React.FC = () => {
  const [player, setPlayer] = useState<PlayerSnapshot>(INITIAL_PLAYER);
  const [persisted, setPersisted] = useState<PersistedState>(INITIAL_PERSISTED);
  const [playlist, setPlaylist] = useState<PlaylistPayload>({
    items: [],
    currentIndex: null,
    repeatMode: "off",
    shuffle: false,
  });
  const [quickControlsOpen, setQuickControlsOpen] = useState(true);
  const [playlistOpen, setPlaylistOpen] = useState(false);
  const [activeModal, setActiveModal] = useState<ActiveModal>(null);
  const [fullscreen, setFullscreen] = useState(false);
  const [alwaysOnTop, setAlwaysOnTop] = useState(false);
  const [isDraggingFile, setIsDraggingFile] = useState(false);
  const [convertProgress, setConvertProgress] = useState<ConvertProgress | null>(null);
  const [toast, setToast] = useState<string | null>(null);
  const [fsHudHidden, setFsHudHidden] = useState(false);

  const toastTimerRef = useRef<number | null>(null);
  const fsTimerRef = useRef<number | null>(null);

  const notify = useCallback((msg: string) => {
    setToast(msg);
    if (toastTimerRef.current) window.clearTimeout(toastTimerRef.current);
    toastTimerRef.current = window.setTimeout(() => setToast(null), 2800);
  }, []);

  const refreshPersisted = useCallback(async () => {
    try {
      const [p, pl] = await Promise.all([vlcApi.getPersistedState(), vlcApi.getPlaylist()]);
      setPersisted(p);
      setPlaylist(pl);
    } catch {
      // ignore during startup
    }
  }, []);

  useEffect(() => {
    let unlistenState: (() => void) | null = null;
    let unlistenConvert: (() => void) | null = null;
    let unlistenDrop: (() => void) | null = null;

    const init = async () => {
      try {
        const [snap, pers, pl] = await Promise.all([
          vlcApi.getPlayerState(),
          vlcApi.getPersistedState(),
          vlcApi.getPlaylist(),
        ]);
        setPlayer(snap);
        setPersisted(pers);
        setPlaylist(pl);
      } catch (err) {
        notify(String(err));
      }

      unlistenState = await vlcApi.onPlayerState((snap) => {
        setPlayer(snap);
      });

      unlistenConvert = await vlcApi.onConvertProgress((prog) => {
        setConvertProgress(prog);
        if (prog.status === "completed") {
          notify("Conversion completed!");
        }
      });

      unlistenDrop = await getCurrentWindow().onDragDropEvent(async (event) => {
        if (event.payload.type === "enter" || event.payload.type === "over") {
          setIsDraggingFile(true);
        } else if (event.payload.type === "leave") {
          setIsDraggingFile(false);
        } else if (event.payload.type === "drop") {
          setIsDraggingFile(false);
          const paths = event.payload.paths;
          if (!paths || paths.length === 0) return;

          const first = paths[0];
          const lower = first.toLowerCase();

          if (SUB_EXTENSIONS.some((ext) => lower.endsWith(ext))) {
            try {
              const snap = await vlcApi.addSubtitleFile(first);
              setPlayer(snap);
              notify("Subtitle loaded");
            } catch (e) {
              notify(String(e));
            }
            return;
          }

          if (lower.endsWith(".m3u") || lower.endsWith(".m3u8")) {
            try {
              const nextP = await vlcApi.fetchM3uPlaylist(first, false);
              setPersisted(nextP);
              setActiveModal("iptv");
              notify("M3U playlist loaded");
            } catch {
              const snap = await vlcApi.openMedia(first);
              setPlayer(snap);
            }
            return;
          }

          if (paths.length > 1) {
            const nextPl = await vlcApi.addToPlaylist(paths);
            setPlaylist(nextPl);
          }
          try {
            const snap = await vlcApi.openMedia(first);
            setPlayer(snap);
            void refreshPersisted();
          } catch (e) {
            notify(String(e));
          }
        }
      });
    };

    void init();

    return () => {
      unlistenState?.();
      unlistenConvert?.();
      unlistenDrop?.();
    };
  }, [notify, refreshPersisted]);

  const playTarget = useCallback(
    async (target: string, title?: string, kind?: string, startMs?: number) => {
      try {
        const resumeMs = persisted.settings.resumePlayback ? startMs : 0;
        const snap = await vlcApi.openMedia(target, title, kind, resumeMs);
        setPlayer(snap);
        await refreshPersisted();
      } catch (err) {
        notify(String(err));
      }
    },
    [notify, persisted.settings.resumePlayback, refreshPersisted]
  );

  const handleOpenFile = useCallback(async () => {
    const selected = await openDialog({
      multiple: true,
      filters: [
        {
          name: "Media Files",
          extensions: [
            "mp4", "mkv", "avi", "mov", "webm", "wmv", "flv", "m4v", "ts", "mts", "m2ts",
            "mpg", "mpeg", "vob", "ogv", "3gp", "mp3", "flac", "wav", "ogg", "opus", "aac",
            "m4a", "wma", "alac", "aiff", "m3u", "m3u8",
          ],
        },
        { name: "All Files", extensions: ["*"] },
      ],
    });
    if (!selected) return;
    const files = Array.isArray(selected) ? selected : [selected];
    if (files.length === 0) return;
    if (files.length > 1) {
      const pl = await vlcApi.addToPlaylist(files);
      setPlaylist(pl);
    }
    await playTarget(files[0]);
  }, [playTarget]);

  const handleOpenFolder = useCallback(async () => {
    const folder = await openDialog({ directory: true, multiple: false });
    if (typeof folder !== "string") return;
    const files = await vlcApi.scanFolderMedia(folder);
    if (files.length === 0) {
      notify("No media files found in selected folder");
      return;
    }
    const pl = await vlcApi.addToPlaylist(files);
    setPlaylist(pl);
    await playTarget(files[0]);
  }, [notify, playTarget]);

  const handleLoadSubtitleFile = useCallback(async () => {
    const selected = await openDialog({
      multiple: false,
      filters: [
        { name: "Subtitles", extensions: ["srt", "ass", "ssa", "vtt", "sub", "smi"] },
      ],
    });
    if (typeof selected !== "string") return;
    try {
      const snap = await vlcApi.addSubtitleFile(selected);
      setPlayer(snap);
      notify("Subtitle track loaded");
    } catch (err) {
      notify(String(err));
    }
  }, [notify]);

  const handleStop = useCallback(async () => {
    try {
      const snap = await vlcApi.stopPlayback();
      setPlayer(snap);
      if (fullscreen) {
        await getCurrentWindow().setFullscreen(false);
        setFullscreen(false);
      }
      await refreshPersisted();
    } catch (err) {
      notify(String(err));
    }
  }, [fullscreen, notify, refreshPersisted]);

  const handleToggleFullscreen = useCallback(async () => {
    const win = getCurrentWindow();
    const next = !fullscreen;
    await win.setFullscreen(next);
    setFullscreen(next);
    setFsHudHidden(false);
  }, [fullscreen]);

  const handleToggleAlwaysOnTop = useCallback(async () => {
    const win = getCurrentWindow();
    const next = !alwaysOnTop;
    await win.setAlwaysOnTop(next);
    setAlwaysOnTop(next);
    notify(next ? "Always on Top enabled" : "Always on Top disabled");
  }, [alwaysOnTop, notify]);

  const handleTakeSnapshot = useCallback(async () => {
    try {
      const saved = await vlcApi.takeSnapshot();
      notify(`Snapshot saved: ${saved.split(/[\\/]/).pop()}`);
    } catch (err) {
      notify(String(err));
    }
  }, [notify]);

  // Fullscreen HUD auto-hide
  useEffect(() => {
    if (!fullscreen) {
      setFsHudHidden(false);
      return;
    }
    const bump = () => {
      setFsHudHidden(false);
      if (fsTimerRef.current) window.clearTimeout(fsTimerRef.current);
      if (player.state === "playing") {
        fsTimerRef.current = window.setTimeout(() => setFsHudHidden(true), 2400);
      }
    };
    bump();
    window.addEventListener("mousemove", bump);
    return () => {
      window.removeEventListener("mousemove", bump);
      if (fsTimerRef.current) window.clearTimeout(fsTimerRef.current);
    };
  }, [fullscreen, player.state]);

  // Global keyboard shortcuts
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      const target = e.target as HTMLElement | null;
      const isInput =
        target &&
        (target.tagName === "INPUT" ||
          target.tagName === "TEXTAREA" ||
          target.tagName === "SELECT");

      if (e.ctrlKey || e.metaKey) {
        switch (e.key.toLowerCase()) {
          case "o":
            e.preventDefault();
            void handleOpenFile();
            return;
          case "n":
            e.preventDefault();
            setActiveModal("network");
            return;
          case "d":
            e.preventDefault();
            setActiveModal("disc");
            return;
          case "r":
            e.preventDefault();
            setActiveModal("convert");
            return;
          case "e":
            e.preventDefault();
            setPlaylistOpen(false);
            setQuickControlsOpen((v) => !v);
            return;
          case "l":
            e.preventDefault();
            setQuickControlsOpen(false);
            setPlaylistOpen((v) => !v);
            return;
          case "i":
            e.preventDefault();
            setActiveModal("mediaInfo");
            return;
          case ",":
            e.preventDefault();
            setActiveModal("settings");
            return;
          case "q":
            e.preventDefault();
            void getCurrentWindow().close();
            return;
        }
      }

      if (isInput) return;

      if (e.key === " " || e.code === "Space") {
        e.preventDefault();
        void vlcApi.togglePlayPause().then(setPlayer);
      } else if (e.key.toLowerCase() === "f" || e.key === "F11") {
        e.preventDefault();
        void handleToggleFullscreen();
      } else if (e.key === "Escape") {
        if (activeModal) setActiveModal(null);
        else if (fullscreen) void handleToggleFullscreen();
      } else if (e.key.toLowerCase() === "m") {
        void vlcApi.toggleMute().then(setPlayer);
      } else if (e.key.toLowerCase() === "s" && e.shiftKey) {
        void handleTakeSnapshot();
      } else if (e.key.toLowerCase() === "s") {
        void handleStop();
      } else if (e.key === "ArrowRight") {
        e.preventDefault();
        void vlcApi.seekRelative(persisted.settings.skipSeconds * 1000).then(setPlayer);
      } else if (e.key === "ArrowLeft") {
        e.preventDefault();
        void vlcApi.seekRelative(-persisted.settings.skipSeconds * 1000).then(setPlayer);
      } else if (e.key === "ArrowUp") {
        e.preventDefault();
        void vlcApi.setVolume(Math.min(200, player.volume + 5)).then(setPlayer);
      } else if (e.key === "ArrowDown") {
        e.preventDefault();
        void vlcApi.setVolume(Math.max(0, player.volume - 5)).then(setPlayer);
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [
    activeModal,
    fullscreen,
    handleOpenFile,
    handleStop,
    handleTakeSnapshot,
    handleToggleFullscreen,
    persisted.settings.skipSeconds,
    player.volume,
  ]);

  const isHome = player.state === "idle" || player.state === "stopped" || player.state === "ended";
  const isTransparentVideoStage = !isHome && player.hasVideo && player.state !== "error";

  const cycleRepeat = async () => {
    const order: Array<"off" | "all" | "one"> = ["off", "all", "one"];
    const next = order[(order.indexOf(playlist.repeatMode) + 1) % order.length];
    await vlcApi.setRepeatMode(next);
    setPlaylist((p) => ({ ...p, repeatMode: next }));
    notify(`Repeat: ${next.toUpperCase()}`);
  };

  return (
    <div
      className={`app-frame ${fullscreen ? "is-fullscreen" : ""} ${
        isTransparentVideoStage ? "is-video-active" : ""
      }`}
    >
      {!(fullscreen && fsHudHidden) && (
        <div className="top-chrome">
          <TitleBar
            player={player}
            recents={persisted.recents}
            iptvChannels={persisted.iptvChannels}
            miniPlayer={alwaysOnTop}
            onToggleMiniPlayer={() => void handleToggleAlwaysOnTop()}
            onOpenModal={setActiveModal}
            onPlayTarget={(t, title, kind, startMs) => void playTarget(t, title, kind, startMs)}
          />

          {!fullscreen && (
            <MenuBar
              player={player}
              recents={persisted.recents}
              quickControlsOpen={quickControlsOpen}
              playlistOpen={playlistOpen}
              fullscreen={fullscreen}
              alwaysOnTop={alwaysOnTop}
              onOpenFile={() => void handleOpenFile()}
              onOpenFolder={() => void handleOpenFolder()}
              onLoadSubtitleFile={() => void handleLoadSubtitleFile()}
              onOpenModal={setActiveModal}
              onTogglePlayPause={() => void vlcApi.togglePlayPause().then(setPlayer)}
              onStop={() => void handleStop()}
              onPrev={() => void vlcApi.prevTrack().then(setPlayer).catch((e) => notify(String(e)))}
              onNext={() => void vlcApi.nextTrack().then(setPlayer).catch((e) => notify(String(e)))}
              onSeekRelative={(ms) => void vlcApi.seekRelative(ms).then(setPlayer)}
              onSetRate={(r) => void vlcApi.setRate(r).then(setPlayer)}
              onToggleMute={() => void vlcApi.toggleMute().then(setPlayer)}
              onSetVolume={(v) => void vlcApi.setVolume(v).then(setPlayer)}
              onSetAudioTrack={(id) => void vlcApi.setAudioTrack(id).then(setPlayer)}
              onSetVideoTrack={(id) => void vlcApi.setVideoTrack(id).then(setPlayer)}
              onSetSubtitleTrack={(id) => void vlcApi.setSubtitleTrack(id).then(setPlayer)}
              onSetAspectRatio={(ar) => void vlcApi.setAspectRatio(ar).then(setPlayer)}
              onSetAudioDelay={(ms) => void vlcApi.setAudioDelay(ms).then(setPlayer)}
              onSetSubtitleDelay={(ms) => void vlcApi.setSubtitleDelay(ms).then(setPlayer)}
              onTakeSnapshot={() => void handleTakeSnapshot()}
              onToggleFullscreen={() => void handleToggleFullscreen()}
              onToggleAlwaysOnTop={() => void handleToggleAlwaysOnTop()}
              onToggleQuickControls={() => {
                setPlaylistOpen(false);
                setQuickControlsOpen((v) => !v);
              }}
              onTogglePlaylist={() => {
                setQuickControlsOpen(false);
                setPlaylistOpen((v) => !v);
              }}
              onPlayTarget={(t, title, kind, startMs) => void playTarget(t, title, kind, startMs)}
            />
          )}
        </div>
      )}

      <div className="workspace-body">
        <main className={`main-stage ${isTransparentVideoStage ? "is-transparent-bg" : ""}`}>
          {isHome ? (
            <HomeStage
              recents={persisted.recents}
              isDraggingFile={isDraggingFile}
              onOpenFile={() => void handleOpenFile()}
              onOpenModal={setActiveModal}
              onPlayTarget={(t, title, kind, startMs) => void playTarget(t, title, kind, startMs)}
              onRemoveRecent={async (id) => {
                const next = await vlcApi.removeRecent(id);
                setPersisted(next);
              }}
              onClearRecents={async () => {
                const next = await vlcApi.clearRecents();
                setPersisted(next);
              }}
            />
          ) : (
            <VideoStage
              player={player}
              fullscreen={fullscreen}
              quickControlsOpen={quickControlsOpen}
              playlistOpen={playlistOpen}
              onTogglePlayPause={() => void vlcApi.togglePlayPause().then(setPlayer)}
              onToggleFullscreen={() => void handleToggleFullscreen()}
              onAdjustVolume={(delta) =>
                void vlcApi
                  .setVolume(Math.max(0, Math.min(200, player.volume + delta)))
                  .then(setPlayer)
              }
              onStop={() => void handleStop()}
            />
          )}
        </main>

        {!fullscreen && (
          <>
            <QuickControls
              player={player}
              open={quickControlsOpen}
              onClose={() => setQuickControlsOpen(false)}
              onSetEqualizer={(enabled, bands) =>
                void vlcApi.setEqualizer(enabled, bands).then(setPlayer)
              }
              onApplyPreset={(idx) =>
                void vlcApi.applyEqualizerPreset(idx).then(setPlayer)
              }
              onSetAudioDelay={(ms) => void vlcApi.setAudioDelay(ms).then(setPlayer)}
              onSetSubtitleDelay={(ms) => void vlcApi.setSubtitleDelay(ms).then(setPlayer)}
              onSetSubtitleTrack={(id) => void vlcApi.setSubtitleTrack(id).then(setPlayer)}
              onLoadSubtitleFile={() => void handleLoadSubtitleFile()}
            />

            <PlaylistDrawer
              open={playlistOpen}
              playlist={playlist}
              onClose={() => setPlaylistOpen(false)}
              onAddFiles={() => void handleOpenFile()}
              onPlayEntry={(path, title, kind) => void playTarget(path, title, kind, 0)}
              onRemoveEntry={async (id) => {
                const pl = await vlcApi.removeFromPlaylist(id);
                setPlaylist(pl);
              }}
              onCycleRepeat={() => void cycleRepeat()}
            />
          </>
        )}
      </div>

      <BottomControlBar
        player={player}
        quickControlsOpen={quickControlsOpen}
        playlistOpen={playlistOpen}
        miniPlayer={alwaysOnTop}
        fullscreen={fullscreen}
        hiddenInFullscreen={fullscreen && fsHudHidden}
        skipSeconds={persisted.settings.skipSeconds}
        onTogglePlayPause={() => void vlcApi.togglePlayPause().then(setPlayer)}
        onPrev={() => void vlcApi.prevTrack().then(setPlayer).catch((e) => notify(String(e)))}
        onNext={() => void vlcApi.nextTrack().then(setPlayer).catch((e) => notify(String(e)))}
        onSeekRelative={(ms) => void vlcApi.seekRelative(ms).then(setPlayer)}
        onSeekPosition={(pos) => void vlcApi.seekPosition(pos).then(setPlayer)}
        onSetRate={(r) => void vlcApi.setRate(r).then(setPlayer)}
        onSetVolume={(v) => void vlcApi.setVolume(v).then(setPlayer)}
        onToggleMute={() => void vlcApi.toggleMute().then(setPlayer)}
        onSetAudioTrack={(id) => void vlcApi.setAudioTrack(id).then(setPlayer)}
        onSetAudioDevice={(id) => void vlcApi.setAudioDevice(id).then(setPlayer)}
        onSetSubtitleTrack={(id) => void vlcApi.setSubtitleTrack(id).then(setPlayer)}
        onLoadSubtitleFile={() => void handleLoadSubtitleFile()}
        onToggleQuickControls={() => {
          setPlaylistOpen(false);
          setQuickControlsOpen((v) => !v);
        }}
        onTogglePlaylist={() => {
          setQuickControlsOpen(false);
          setPlaylistOpen((v) => !v);
        }}
        onToggleMiniPlayer={() => void handleToggleAlwaysOnTop()}
        onToggleFullscreen={() => void handleToggleFullscreen()}
      />

      <Modals
        activeModal={activeModal}
        player={player}
        persisted={persisted}
        convertProgress={convertProgress}
        onClose={() => setActiveModal(null)}
        onPlayTarget={(t, title, kind, startMs) => void playTarget(t, title, kind, startMs)}
        onPersistedUpdate={setPersisted}
        onNotify={notify}
        onOpenFolder={() => void handleOpenFolder()}
      />

      {toast && <div className="toast-pill">{toast}</div>}
    </div>
  );
};

export default App;
