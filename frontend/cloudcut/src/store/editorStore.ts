import { create } from 'zustand';
import { devtools } from 'zustand/middleware';
import type {
  Project, Track, Clip, ClipEffect, Asset, AssetVariant,
  Transition, TextOverlay, ExportJob, OperationLog,
  EditorState, ProjectSettings, Transform
} from '../types';

interface EditorStore {
  // Current project
  currentProject: Project | null;
  tracks: Track[];
  assets: Asset[];
  transitions: Transition[];
  textOverlays: TextOverlay[];
  exports: ExportJob[];
  operationLogs: OperationLog[];

  // Editor state
  editorState: EditorState;

  // Actions - Project
  setCurrentProject: (_project: Project | null) => void;
  updateProject: (_updates: Partial<Project>) => void;
  updateProjectSettings: (_settings: Partial<ProjectSettings>) => void;

  // Actions - Tracks
  setTracks: (_tracks: Track[]) => void;
  addTrack: (_track: Track) => void;
  updateTrack: (_trackId: number, _updates: Partial<Track>) => void;
  deleteTrack: (_trackId: number) => void;
  reorderTracks: (_trackIds: number[]) => void;

  // Actions - Clips
  addClip: (_clip: Clip) => void;
  updateClip: (_clipId: number, _updates: Partial<Clip>) => void;
  deleteClip: (_clipId: number) => void;
  moveClip: (_clipId: number, _trackId: number, _positionMs: number) => void;
  splitClip: (_clipId: number, _splitTimeMs: number) => void;
  setClipTransform: (_clipId: number, _transform: Partial<Transform>) => void;

  // Actions - Clip Effects
  addClipEffect: (_clipId: number, _effect: ClipEffect) => void;
  updateClipEffect: (_clipId: number, _effectId: number, _updates: Partial<ClipEffect>) => void;
  deleteClipEffect: (_clipId: number, _effectId: number) => void;

  // Actions - Transitions
  setTransitions: (_transitions: Transition[]) => void;
  addTransition: (_transition: Transition) => void;
  updateTransition: (_transitionId: number, _updates: Partial<Transition>) => void;
  deleteTransition: (_transitionId: number) => void;

  // Actions - Text Overlays
  setTextOverlays: (_overlays: TextOverlay[]) => void;
  addTextOverlay: (_overlay: TextOverlay) => void;
  updateTextOverlay: (_overlayId: number, _updates: Partial<TextOverlay>) => void;
  deleteTextOverlay: (_overlayId: number) => void;

  // Actions - Assets
  setAssets: (_assets: Asset[]) => void;
  addAsset: (_asset: Asset) => void;
  updateAsset: (_assetId: number, _updates: Partial<Asset>) => void;
  deleteAsset: (_assetId: number) => void;
  addAssetVariant: (_assetId: number, _variant: AssetVariant) => void;

  // Actions - Export Jobs
  setExports: (_exports: ExportJob[]) => void;
  addExport: (_job: ExportJob) => void;
  updateExportProgress: (_jobId: number, _progress: number) => void;
  updateExportStatus: (_jobId: number, _status: ExportJob['status'], _url?: string) => void;

  // Actions - Operation Logs
  setOperationLogs: (_logs: OperationLog[]) => void;
  addOperationLog: (_log: OperationLog) => void;

  // Actions - Selection
  setSelectedClip: (_clipId: number | null) => void;
  setSelectedTrack: (_trackId: number | null) => void;
  setSelectedTextOverlay: (_overlayId: number | null) => void;
  clearSelection: () => void;

  // Actions - Playback
  setCurrentTime: (_time: number) => void;
  setDuration: (_duration: number) => void;
  setIsPlaying: (_isPlaying: boolean) => void;
  togglePlayback: () => void;
  seek: (_deltaMs: number) => void;
  goToStart: () => void;
  goToEnd: () => void;

  // Actions - Zoom
  setZoom: (_zoom: number) => void;
  zoomIn: () => void;
  zoomOut: () => void;

  // Computed
  getClipById: (_clipId: number) => Clip | undefined;
  getTrackById: (_trackId: number) => Track | undefined;
  getAssetById: (_assetId: number) => Asset | undefined;
  getActiveClipsAtTime: (_timeMs: number) => Clip[];
  getProjectDuration: () => number;
}

const DEFAULT_EDITOR_STATE: EditorState = {
  currentTime: 0,
  duration: 60000, // Default 1 minute
  isPlaying: false,
  zoom: 1,
  selectedClipId: null,
  selectedTrackId: null,
};

export const useEditorStore = create<EditorStore>()(
  devtools(
    (set, get) => ({
      // State
      currentProject: null,
      tracks: [],
      assets: [],
      transitions: [],
      textOverlays: [],
      exports: [],
      operationLogs: [],
      editorState: DEFAULT_EDITOR_STATE,

      // ===== Project Actions =====
      setCurrentProject: (project) => set({ currentProject: project }),

      updateProject: (updates) =>
        set((state) => ({
          currentProject: state.currentProject
            ? { ...state.currentProject, ...updates }
            : null,
        })),

      updateProjectSettings: (settings) =>
        set((state) => ({
          currentProject: state.currentProject
            ? { ...state.currentProject, settings: { ...state.currentProject.settings, ...settings } }
            : null,
        })),

      // ===== Track Actions =====
      setTracks: (tracks) => set({ tracks }),

      addTrack: (track) => set((state) => ({ tracks: [...state.tracks, track] })),

      updateTrack: (trackId, updates) =>
        set((state) => ({
          tracks: state.tracks.map((t) =>
            t.id === trackId ? { ...t, ...updates } : t
          ),
        })),

      deleteTrack: (trackId) =>
        set((state) => ({
          tracks: state.tracks.filter((t) => t.id !== trackId),
          editorState: {
            ...state.editorState,
            selectedTrackId: state.editorState.selectedTrackId === trackId ? null : state.editorState.selectedTrackId,
          },
        })),

      reorderTracks: (trackIds) =>
        set((state) => {
          const trackMap = new Map(state.tracks.map((t) => [t.id, t]));
          const reordered = trackIds
            .map((id) => trackMap.get(id))
            .filter((t): t is Track => !!t)
            .map((t, index) => ({ ...t, order_index: index }));
          return { tracks: reordered };
        }),

      // ===== Clip Actions =====
      addClip: (clip) =>
        set((state) => ({
          tracks: state.tracks.map((t) =>
            t.id === clip.track_id ? { ...t, clips: [...(t.clips || []), clip] } : t
          ),
        })),

      updateClip: (clipId, updates) =>
        set((state) => ({
          tracks: state.tracks.map((t) => ({
            ...t,
            clips: (t.clips || []).map((c) =>
              c.id === clipId ? { ...c, ...updates } : c
            ),
          })),
        })),

      deleteClip: (clipId) =>
        set((state) => ({
          tracks: state.tracks.map((t) => ({
            ...t,
            clips: (t.clips || []).filter((c) => c.id !== clipId),
          })),
          editorState: {
            ...state.editorState,
            selectedClipId: state.editorState.selectedClipId === clipId ? null : state.editorState.selectedClipId,
          },
        })),

      moveClip: (clipId, trackId, positionMs) =>
        set((state) => {
          const allClips = state.tracks.flatMap((t) => t.clips || []);
          const clip = allClips.find((c) => c.id === clipId);
          if (!clip) return state;

          const sourceTrackId = clip.track_id;
          const duration = clip.out_point_ms - clip.in_point_ms;

          return {
            tracks: state.tracks.map((t) => {
              // Remove from source track if different
              if (t.id === sourceTrackId && t.id !== trackId) {
                return { ...t, clips: (t.clips || []).filter((c) => c.id !== clipId) };
              }
              // Add to target track
              if (t.id === trackId) {
                const existingClips =
                  sourceTrackId === trackId
                    ? (t.clips || []).filter((c) => c.id !== clipId)
                    : (t.clips || []);
                return {
                  ...t,
                  clips: [
                    ...existingClips,
                    {
                      ...clip,
                      track_id: trackId,
                      track_position_ms: positionMs,
                      out_point_ms: positionMs + duration,
                    },
                  ],
                };
              }
              return t;
            }),
          };
        }),

      splitClip: (clipId, splitTimeMs) =>
        set((state) => ({
          tracks: state.tracks.map((t) => ({
            ...t,
            clips: (t.clips || []).flatMap((c) => {
              if (c.id !== clipId) return [c];
              const splitPoint = splitTimeMs - c.track_position_ms + c.in_point_ms;
              if (splitPoint <= c.in_point_ms || splitPoint >= c.out_point_ms) {
                return [c];
              }
              const newClip: Clip = {
                ...c,
                id: Date.now(),
                in_point_ms: splitPoint,
                track_position_ms: c.track_position_ms + (splitPoint - c.in_point_ms),
              };
              return [
                { ...c, out_point_ms: splitPoint },
                newClip,
              ];
            }),
          })),
        })),

      setClipTransform: (clipId, transform) =>
        set((state) => ({
          tracks: state.tracks.map((t) => ({
            ...t,
            clips: (t.clips || []).map((c) =>
              c.id === clipId
                ? { ...c, transform: { ...c.transform, ...transform } }
                : c
            ),
          })),
        })),

      // ===== Clip Effect Actions =====
      addClipEffect: (clipId, effect) =>
        set((state) => ({
          tracks: state.tracks.map((t) => ({
            ...t,
            clips: (t.clips || []).map((c) =>
              c.id === clipId
                ? { ...c, effects: [...(c.effects || []), effect] }
                : c
            ),
          })),
        })),

      updateClipEffect: (clipId, effectId, updates) =>
        set((state) => ({
          tracks: state.tracks.map((t) => ({
            ...t,
            clips: (t.clips || []).map((c) =>
              c.id === clipId
                ? {
                    ...c,
                    effects: (c.effects || []).map((e) =>
                      e.id === effectId ? { ...e, ...updates } : e
                    ),
                  }
                : c
            ),
          })),
        })),

      deleteClipEffect: (clipId, effectId) =>
        set((state) => ({
          tracks: state.tracks.map((t) => ({
            ...t,
            clips: (t.clips || []).map((c) =>
              c.id === clipId
                ? { ...c, effects: (c.effects || []).filter((e) => e.id !== effectId) }
                : c
            ),
          })),
        })),

      // ===== Transition Actions =====
      setTransitions: (transitions) => set({ transitions }),

      addTransition: (transition) =>
        set((state) => ({ transitions: [...state.transitions, transition] })),

      updateTransition: (transitionId, updates) =>
        set((state) => ({
          transitions: state.transitions.map((t) =>
            t.id === transitionId ? { ...t, ...updates } : t
          ),
        })),

      deleteTransition: (transitionId) =>
        set((state) => ({
          transitions: state.transitions.filter((t) => t.id !== transitionId),
        })),

      // ===== Text Overlay Actions =====
      setTextOverlays: (overlays) => set({ textOverlays: overlays }),

      addTextOverlay: (overlay) =>
        set((state) => ({ textOverlays: [...state.textOverlays, overlay] })),

      updateTextOverlay: (overlayId, updates) =>
        set((state) => ({
          textOverlays: state.textOverlays.map((o) =>
            o.id === overlayId ? { ...o, ...updates } : o
          ),
        })),

      deleteTextOverlay: (overlayId) =>
        set((state) => ({
          textOverlays: state.textOverlays.filter((o) => o.id !== overlayId),
        })),

      // ===== Asset Actions =====
      setAssets: (assets) => set({ assets }),

      addAsset: (asset) => set((state) => ({ assets: [...state.assets, asset] })),

      updateAsset: (assetId, updates) =>
        set((state) => ({
          assets: state.assets.map((a) =>
            a.id === assetId ? { ...a, ...updates } : a
          ),
        })),

      deleteAsset: (assetId) =>
        set((state) => ({
          assets: state.assets.filter((a) => a.id !== assetId),
        })),

      addAssetVariant: (assetId, variant) =>
        set((state) => ({
          assets: state.assets.map((a) =>
            a.id === assetId
              ? { ...a, variants: [...(a.variants || []), variant] }
              : a
          ),
        })),

      // ===== Export Actions =====
      setExports: (exports) => set({ exports }),

      addExport: (job) => set((state) => ({ exports: [...state.exports, job] })),

      updateExportProgress: (jobId, progress) =>
        set((state) => ({
          exports: state.exports.map((e) =>
            e.id === jobId ? { ...e, progress_percent: progress } : e
          ),
        })),

      updateExportStatus: (jobId, status, url) =>
        set((state) => ({
          exports: state.exports.map((e) =>
            e.id === jobId ? { ...e, status, output_url: url || e.output_url } : e
          ),
        })),

      // ===== Operation Log Actions =====
      setOperationLogs: (logs) => set({ operationLogs: logs }),

      addOperationLog: (log) => set((state) => ({ operationLogs: [...state.operationLogs, log] })),

      // ===== Selection Actions =====
      setSelectedClip: (clipId) =>
        set((state) => ({
          editorState: { ...state.editorState, selectedClipId: clipId },
        })),

      setSelectedTrack: (trackId) =>
        set((state) => ({
          editorState: { ...state.editorState, selectedTrackId: trackId },
        })),

      setSelectedTextOverlay: (overlayId) =>
        set((state) => ({
          editorState: { ...state.editorState, selectedClipId: overlayId },
        })),

      clearSelection: () =>
        set((state) => ({
          editorState: {
            ...state.editorState,
            selectedClipId: null,
            selectedTrackId: null,
          },
        })),

      // ===== Playback Actions =====
      setCurrentTime: (time) =>
        set((state) => ({
          editorState: { ...state.editorState, currentTime: Math.max(0, time) },
        })),

      setDuration: (duration) =>
        set((state) => ({
          editorState: { ...state.editorState, duration: Math.max(0, duration) },
        })),

      setIsPlaying: (isPlaying) =>
        set((state) => ({
          editorState: { ...state.editorState, isPlaying },
        })),

      togglePlayback: () =>
        set((state) => ({
          editorState: {
            ...state.editorState,
            isPlaying: !state.editorState.isPlaying,
          },
        })),

      seek: (deltaMs) =>
        set((state) => ({
          editorState: {
            ...state.editorState,
            currentTime: Math.max(0, state.editorState.currentTime + deltaMs),
          },
        })),

      goToStart: () =>
        set((state) => ({
          editorState: { ...state.editorState, currentTime: 0 },
        })),

      goToEnd: () =>
        set((state) => {
          const maxTime = get().getProjectDuration();
          return {
            editorState: { ...state.editorState, currentTime: maxTime },
          };
        }),

      // ===== Zoom Actions =====
      setZoom: (zoom) =>
        set((state) => ({
          editorState: {
            ...state.editorState,
            zoom: Math.max(0.1, Math.min(10, zoom)),
          },
        })),

      zoomIn: () =>
        set((state) => ({
          editorState: {
            ...state.editorState,
            zoom: Math.min(10, state.editorState.zoom * 1.2),
          },
        })),

      zoomOut: () =>
        set((state) => ({
          editorState: {
            ...state.editorState,
            zoom: Math.max(0.1, state.editorState.zoom / 1.2),
          },
        })),

      // ===== Computed Getters =====
      getClipById: (clipId) => {
        return get().tracks.flatMap((t) => t.clips || []).find((c) => c.id === clipId);
      },

      getTrackById: (trackId) => {
        return get().tracks.find((t) => t.id === trackId);
      },

      getAssetById: (assetId) => {
        return get().assets.find((a) => a.id === assetId);
      },

      getActiveClipsAtTime: (timeMs) => {
        return get().tracks.flatMap((t) => t.clips || []).filter(
          (c) =>
            timeMs >= c.track_position_ms &&
            timeMs < c.track_position_ms + c.duration_ms
        );
      },

      getProjectDuration: () => {
        const clips = get().tracks.flatMap((t) => t.clips || []);
        if (clips.length === 0) return 60000; // Default 1 minute
        return Math.max(
          ...clips.map((c) => c.track_position_ms + c.duration_ms),
          get().editorState.duration
        );
      },
    }),
    { name: 'editor-store' }
  )
);
