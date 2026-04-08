import { useRef, useState, useCallback, useEffect } from 'react';
import { Play, Pause, SkipBack, SkipForward, Plus, Trash2 } from 'lucide-react';
import { useEditorStore } from '../store/editorStore';
import * as api from '../api/client';
import { formatTime, msToPixels, pixelsToMs } from '../utils/time';
import type { Asset, Clip, Track } from '../types';

const TRACK_HEIGHT = 56;
const HEADER_WIDTH = 160;

export function Timeline() {
  const {
    tracks,
    editorState,
    setTracks,
    setCurrentTime,
    togglePlayback,
    goToStart,
    goToEnd,
    zoomIn,
    zoomOut,
    setSelectedClip,
    deleteClip,
    addClip,
    addTrack,
  } = useEditorStore();

  const { currentTime, duration, isPlaying, zoom, selectedClipId } = editorState;
  const timelineRef = useRef<HTMLDivElement>(null);
  const [resizingClip, setResizingClip] = useState<{ clipId: number; edge: 'left' | 'right' } | null>(null);
  const [draggingClip, setDraggingClip] = useState<{ clipId: number; offsetX: number } | null>(null);
  const [dropTargetTrackId, setDropTargetTrackId] = useState<number | null>(null);

  const totalWidth = Math.max(2000, msToPixels(duration + 10000, zoom));

  const handleTimelineClick = useCallback(
    (e: React.MouseEvent) => {
      if (!timelineRef.current || resizingClip || draggingClip) return;
      const rect = timelineRef.current.getBoundingClientRect();
      const x = e.clientX - rect.left - HEADER_WIDTH + timelineRef.current.scrollLeft;
      const newTime = Math.max(0, pixelsToMs(x, zoom));
      setCurrentTime(newTime);
    },
    [setCurrentTime, zoom, resizingClip, draggingClip]
  );

  const commitClipUpdate = useCallback(async (clip: Clip) => {
    const projectId = useEditorStore.getState().currentProject?.id;
    if (!projectId) return;
    try {
      await api.updateClip(projectId, clip.id, {
        track_id: clip.track_id,
        track_position_ms: clip.track_position_ms,
        in_point_ms: clip.in_point_ms,
        out_point_ms: clip.out_point_ms,
      });
    } catch (err) {
      console.error('Failed to persist clip update:', err);
    }
  }, []);

  const handleTrackDragOver = useCallback((e: React.DragEvent, trackId: number) => {
    e.preventDefault();
    e.dataTransfer.dropEffect = 'copy';
    setDropTargetTrackId(trackId);
  }, []);

  const handleTrackDragLeave = useCallback(() => {
    setDropTargetTrackId(null);
  }, []);

  const handleTrackDrop = useCallback(
    async (track: Track, e: React.DragEvent) => {
      e.preventDefault();
      setDropTargetTrackId(null);
      if (!timelineRef.current) return;

      const data = e.dataTransfer.getData('application/json');
      if (!data) return;

      let asset: Asset;
      try {
        asset = JSON.parse(data) as Asset;
      } catch {
        return;
      }

      if (!asset || !asset.id) return;
      const projectId = useEditorStore.getState().currentProject?.id;
      if (!projectId) return;

      const rect = timelineRef.current.getBoundingClientRect();
      const x = e.clientX - rect.left - HEADER_WIDTH + timelineRef.current.scrollLeft;
      const trackPositionMs = Math.max(0, pixelsToMs(x, zoom));
      const assetDuration = asset.metadata?.duration_ms ?? 5000;
      const outPointMs = Math.min(assetDuration, assetDuration >= 3000 ? 3000 : assetDuration);

      try {
        const clip = await api.createClip(projectId, {
          track_id: track.id,
          asset_id: asset.id,
          track_position_ms: trackPositionMs,
          in_point_ms: 0,
          out_point_ms: outPointMs,
        });
        addClip(clip);
      } catch (err) {
        console.error('Failed to create clip:', err);
      }
    },
    [addClip, zoom]
  );

  const handleClipMouseDown = useCallback(
    (e: React.MouseEvent, clip: Clip) => {
      e.stopPropagation();
      setSelectedClip(clip.id);

      const rect = (e.currentTarget as HTMLElement).getBoundingClientRect();
      const offsetX = e.clientX - rect.left;
      setDraggingClip({ clipId: clip.id, offsetX });
    },
    [setSelectedClip]
  );

  const handleResizeStart = useCallback(
    (e: React.MouseEvent, clipId: number, edge: 'left' | 'right') => {
      e.stopPropagation();
      e.preventDefault();
      setResizingClip({ clipId, edge });
    },
    []
  );

  useEffect(() => {
    if (!resizingClip && !draggingClip) return;

    const handleMouseMove = (e: MouseEvent) => {
      if (!timelineRef.current) return;

      const rect = timelineRef.current.getBoundingClientRect();
      const scrollLeft = timelineRef.current.scrollLeft;
      const x = e.clientX - rect.left - HEADER_WIDTH + scrollLeft;

      if (resizingClip) {
        const clip = tracks
          .flatMap((t) => t.clips)
          .find((c) => c.id === resizingClip.clipId);
        if (!clip) return;

        const newTime = pixelsToMs(x, zoom);
        const { updateClip } = useEditorStore.getState();

        if (resizingClip.edge === 'left') {
          const newInPoint = Math.max(0, Math.min(newTime - clip.track_position_ms + clip.in_point_ms, clip.out_point_ms - 100));
          updateClip(clip.id, {
            in_point_ms: newInPoint,
            track_position_ms: clip.track_position_ms + (clip.in_point_ms - newInPoint),
          });
        } else {
          const newOutPoint = Math.max(clip.in_point_ms + 100, newTime - clip.track_position_ms + clip.in_point_ms);
          updateClip(clip.id, { out_point_ms: newOutPoint });
        }
      }

      if (draggingClip) {
        const clip = tracks.flatMap((t) => t.clips).find((c) => c.id === draggingClip.clipId);
        if (!clip) return;

        const rawX = x - draggingClip.offsetX;
        const newTrackPosition = Math.max(0, pixelsToMs(rawX, zoom));
        const { moveClip } = useEditorStore.getState();
        moveClip(clip.id, clip.track_id, Math.round(newTrackPosition / 100) * 100);
      }
    };

    const handleMouseUp = async () => {
      if (resizingClip) {
        const clip = useEditorStore.getState().tracks
          .flatMap((t) => t.clips)
          .find((c) => c.id === resizingClip.clipId);
        if (clip) {
          await commitClipUpdate(clip);
        }
      }
      if (draggingClip) {
        const clip = useEditorStore.getState().tracks
          .flatMap((t) => t.clips)
          .find((c) => c.id === draggingClip.clipId);
        if (clip) {
          await commitClipUpdate(clip);
        }
      }
      setResizingClip(null);
      setDraggingClip(null);
    };

    window.addEventListener('mousemove', handleMouseMove);
    window.addEventListener('mouseup', handleMouseUp);
    return () => {
      window.removeEventListener('mousemove', handleMouseMove);
      window.removeEventListener('mouseup', handleMouseUp);
    };
  }, [resizingClip, draggingClip, zoom, tracks]);

  const handleDeleteSelectedClip = useCallback(async () => {
    if (!selectedClipId) return;
    const projectId = useEditorStore.getState().currentProject?.id;
    if (!projectId) return;
    try {
      await api.deleteClip(projectId, selectedClipId);
      deleteClip(selectedClipId);
    } catch (err) {
      console.error('Failed to delete clip:', err);
    }
  }, [selectedClipId, deleteClip]);

  const handleSplitSelectedClip = useCallback(async () => {
    if (!selectedClipId) return;
    const projectId = useEditorStore.getState().currentProject?.id;
    if (!projectId) return;

    try {
      const { left, right } = await api.splitClip(projectId, selectedClipId, currentTime);
      const currentTracks = useEditorStore.getState().tracks;
      setTracks(
        currentTracks.map((track) => ({
          ...track,
          clips: (track.clips || []).flatMap((c) =>
            c.id === selectedClipId ? [left, right] : [c]
          ),
        }))
      );
    } catch (err) {
      console.error('Failed to split clip:', err);
    }
  }, [currentTime, selectedClipId, setTracks]);

  const handleKeyDown = useCallback(
    (e: KeyboardEvent) => {
      if (e.key === 'Delete' || e.key === 'Backspace') {
        handleDeleteSelectedClip();
      }
      if (e.key === 's' && (e.metaKey || e.ctrlKey)) {
        e.preventDefault();
        handleSplitSelectedClip();
      }
    },
    [handleDeleteSelectedClip, handleSplitSelectedClip]
  );

  useEffect(() => {
    window.addEventListener('keydown', handleKeyDown);
    return () => window.removeEventListener('keydown', handleKeyDown);
  }, [handleKeyDown]);

  const handleAddTrack = () => {
    const projectId = useEditorStore.getState().currentProject?.id;
    if (!projectId) return;
    addTrack({
      id: Date.now(),
      project_id: projectId,
      type: 'video',
      label: `Track ${tracks.length + 1}`,
      order_index: tracks.length,
      is_locked: false,
      is_muted: false,
      clips: [],
    });
  };

  return (
    <div className="flex flex-col h-full bg-gray-900 border-t border-gray-800">
      {/* Timeline Controls */}
      <div className="flex items-center justify-between px-4 py-2 bg-gray-800 border-b border-gray-700">
        <div className="flex items-center gap-2">
          <button
            onClick={goToStart}
            className="p-2 rounded hover:bg-gray-700 transition-colors"
            title="Go to start"
          >
            <SkipBack size={18} />
          </button>
          <button
            onClick={togglePlayback}
            className="p-2 rounded bg-primary-600 hover:bg-primary-700 transition-colors"
            title={isPlaying ? 'Pause' : 'Play'}
          >
            {isPlaying ? <Pause size={18} /> : <Play size={18} />}
          </button>
          <button
            onClick={goToEnd}
            className="p-2 rounded hover:bg-gray-700 transition-colors"
            title="Go to end"
          >
            <SkipForward size={18} />
          </button>
          <div className="w-px h-6 bg-gray-600 mx-2" />
          <span className="font-mono text-sm text-gray-300">
            {formatTime(currentTime)} / {formatTime(duration)}
          </span>
        </div>

        <div className="flex items-center gap-2">
          <button
            onClick={zoomOut}
            className="p-2 rounded hover:bg-gray-700 transition-colors text-sm"
          >
            -
          </button>
          <span className="text-sm text-gray-400">{Math.round(zoom * 100)}%</span>
          <button
            onClick={zoomIn}
            className="p-2 rounded hover:bg-gray-700 transition-colors text-sm"
          >
            +
          </button>
          <div className="w-px h-6 bg-gray-600 mx-2" />
          <button
            onClick={handleAddTrack}
            className="flex items-center gap-1 px-3 py-1.5 rounded bg-gray-700 hover:bg-gray-600 transition-colors text-sm"
          >
            <Plus size={14} />
            Add Track
          </button>
        </div>
      </div>

      {/* Timeline Content */}
      <div
        ref={timelineRef}
        className="flex-1 overflow-auto relative"
        onClick={handleTimelineClick}
      >
        <div
          className="relative"
          style={{ width: `${totalWidth}px`, minHeight: '100%' }}
        >
          {/* Time ruler */}
          <div className="sticky top-0 z-10 flex h-8 bg-gray-800 border-b border-gray-700">
            <div className="w-40 flex-shrink-0 border-r border-gray-700 bg-gray-800" />
            <div className="flex-1 relative timeline-track">
              {Array.from({ length: Math.ceil(duration / 1000) + 10 }).map((_, i) => (
                <div
                  key={i}
                  className="absolute top-0 h-full flex items-center text-xs text-gray-500"
                  style={{ left: `${msToPixels(i * 1000, zoom)}px` }}
                >
                  <span className="ml-1">{i}s</span>
                </div>
              ))}
            </div>
          </div>

          {/* Playhead */}
          <div
            className="absolute top-8 bottom-0 z-20 playhead pointer-events-none"
            style={{ left: `${HEADER_WIDTH + msToPixels(currentTime, zoom)}px` }}
          >
            <div className="playhead-line" />
          </div>

          {/* Tracks */}
          <div className="flex flex-col">
            {tracks.map((track) => (
              <TrackRow
                key={track.id}
                track={track}
                zoom={zoom}
                selectedClipId={selectedClipId}
                onClipMouseDown={handleClipMouseDown}
                onResizeStart={handleResizeStart}
                onTrackDrop={handleTrackDrop}
                onTrackDragOver={handleTrackDragOver}
                onTrackDragLeave={handleTrackDragLeave}
                isDropTarget={dropTargetTrackId === track.id}
              />
            ))}
          </div>
        </div>
      </div>
    </div>
  );
}

function TrackRow({
  track,
  zoom,
  selectedClipId,
  onClipMouseDown,
  onResizeStart,
  onTrackDrop,
  onTrackDragOver,
  onTrackDragLeave,
  isDropTarget,
}: {
  track: Track;
  zoom: number;
  selectedClipId: number | null;
  onClipMouseDown: (e: React.MouseEvent, clip: Clip) => void;
  onResizeStart: (e: React.MouseEvent, clipId: number, edge: 'left' | 'right') => void;
  onTrackDrop: (track: Track, e: React.DragEvent) => void;
  onTrackDragOver: (e: React.DragEvent, trackId: number) => void;
  onTrackDragLeave: () => void;
  isDropTarget: boolean;
}) {
  const { updateTrack, deleteTrack } = useEditorStore();
  const [isHovered, setIsHovered] = useState(false);

  const trackColors = {
    video: 'bg-blue-900/30 border-blue-700',
    audio: 'bg-green-900/30 border-green-700',
  };

  const clipColors = {
    video: 'bg-gradient-to-b from-blue-600 to-blue-700',
    audio: 'bg-gradient-to-b from-green-600 to-green-700',
  };

  return (
    <div
      className={`flex border-b border-gray-800 ${isDropTarget ? 'bg-primary-900/20' : ''}`}
      style={{ height: `${TRACK_HEIGHT}px` }}
      onMouseEnter={() => setIsHovered(true)}
      onMouseLeave={() => setIsHovered(false)}
      onDragOver={(e) => onTrackDragOver(e, track.id)}
      onDragLeave={onTrackDragLeave}
      onDrop={(e) => onTrackDrop(track, e)}
    >
      {/* Track Header */}
      <div
        className={`w-40 flex-shrink-0 border-r border-gray-700 p-2 flex flex-col justify-center ${
          track.type === 'video' ? 'bg-blue-950/20' : 'bg-green-950/20'
        }`}
      >
        <div className="flex items-center justify-between">
          <span className="text-sm font-medium text-gray-300 truncate">
            {track.label}
          </span>
          {isHovered && (
            <button
              onClick={() => deleteTrack(track.id)}
              className="p-1 rounded hover:bg-red-600/50 text-gray-400 hover:text-white transition-colors"
            >
              <Trash2 size={12} />
            </button>
          )}
        </div>
        <div className="flex items-center gap-2 mt-1">
          <button
            onClick={() => updateTrack(track.id, { is_muted: !track.is_muted })}
            className={`text-xs px-2 py-0.5 rounded ${
              track.is_muted ? 'bg-red-600 text-white' : 'bg-gray-700 text-gray-400'
            }`}
          >
            M
          </button>
          <button
            onClick={() => updateTrack(track.id, { is_locked: !track.is_locked })}
            className={`text-xs px-2 py-0.5 rounded ${
              track.is_locked ? 'bg-yellow-600 text-white' : 'bg-gray-700 text-gray-400'
            }`}
          >
            L
          </button>
        </div>
      </div>

      {/* Track Clips */}
      <div className={`flex-1 relative ${trackColors[track.type]}`}>
        {track.clips.map((clip) => (
          <div
            key={clip.id}
            className={`absolute top-1 h-12 rounded cursor-move overflow-hidden clip ${
              clip.id === selectedClipId ? 'selected' : ''
            } ${track.is_locked ? 'opacity-50 cursor-not-allowed' : ''}`}
            style={{
              left: `${msToPixels(clip.track_position_ms, zoom)}px`,
              width: `${msToPixels(clip.out_point_ms - clip.in_point_ms, zoom)}px`,
            }}
            onMouseDown={(e) => !track.is_locked && onClipMouseDown(e, clip)}
          >
            <div className={`h-full ${clipColors[track.type]} relative`}>
              {/* Clip content */}
              <div className="px-2 py-1 h-full flex flex-col justify-center">
                <span className="text-xs text-white font-medium truncate">
                  {clip.asset?.type || 'Clip'} {clip.id}
                </span>
                <span className="text-[10px] text-white/70">
                  {formatTime(clip.duration_ms)}
                </span>
              </div>

              {/* Resize handles */}
              {!track.is_locked && (
                <>
                  <div
                    className="clip-resize-handle left bg-white/50 hover:bg-white"
                    onMouseDown={(e) => onResizeStart(e, clip.id, 'left')}
                  />
                  <div
                    className="clip-resize-handle right bg-white/50 hover:bg-white"
                    onMouseDown={(e) => onResizeStart(e, clip.id, 'right')}
                  />
                </>
              )}
            </div>
          </div>
        ))}
      </div>
    </div>
  );
}
