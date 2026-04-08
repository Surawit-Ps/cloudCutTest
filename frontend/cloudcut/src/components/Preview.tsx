import { useRef, useEffect, useCallback, useState } from 'react';
import {
  Play,
  Pause,
  SkipBack,
  SkipForward,
  Volume2,
  Maximize,
  Settings,
  Film,
} from 'lucide-react';
import { useEditorStore } from '../store/editorStore';
import { formatTime } from '../utils/time';
import type { Clip } from '../types';

export function Preview() {
  const {
    editorState,
    tracks,
    assets,
    textOverlays,
    getActiveClipsAtTime,
    setCurrentTime,
    togglePlayback,
    goToStart,
    goToEnd,
  } = useEditorStore();

  const { currentTime, duration, isPlaying, selectedClipId } = editorState;
  const videoRef = useRef<HTMLVideoElement>(null);
  const progressRef = useRef<HTMLDivElement>(null);
  const [volume, setVolume] = useState(100);

  // Get active clips at current time
  const activeClips = getActiveClipsAtTime(currentTime);

  // Find the first video clip
  const activeVideoClip = activeClips.find((clip) => {
    const track = tracks.find((t) => t.id === clip.track_id);
    return track?.type === 'video' && !track.is_muted;
  });

  // Get asset for the active clip
  const activeAsset = activeVideoClip
    ? assets.find((a) => a.id === activeVideoClip.asset_id)
    : undefined;

  // Get active text overlays
  const activeTextOverlays = textOverlays.filter(
    (o) =>
      currentTime >= o.track_position_ms &&
      currentTime < o.track_position_ms + o.duration_ms
  );

  const handleProgressClick = useCallback(
    (e: React.MouseEvent) => {
      if (!progressRef.current) return;
      const rect = progressRef.current.getBoundingClientRect();
      const percent = (e.clientX - rect.left) / rect.width;
      setCurrentTime(Math.max(0, Math.min(duration, percent * duration)));
    },
    [duration, setCurrentTime]
  );

  const handleKeyDown = useCallback(
    (e: KeyboardEvent) => {
      if (e.code === 'Space') {
        e.preventDefault();
        togglePlayback();
      }
      if (e.code === 'ArrowLeft') {
        setCurrentTime(Math.max(0, currentTime - 1000));
      }
      if (e.code === 'ArrowRight') {
        setCurrentTime(Math.min(duration, currentTime + 1000));
      }
    },
    [togglePlayback, setCurrentTime, currentTime, duration]
  );

  useEffect(() => {
    window.addEventListener('keydown', handleKeyDown);
    return () => window.removeEventListener('keydown', handleKeyDown);
  }, [handleKeyDown]);

  // Update video element time when currentTime changes
  useEffect(() => {
    if (videoRef.current && activeVideoClip) {
      const clipTime =
        currentTime - activeVideoClip.track_position_ms + activeVideoClip.in_point_ms;
      if (Math.abs(videoRef.current.currentTime * 1000 - clipTime) > 100) {
        videoRef.current.currentTime = clipTime / 1000;
      }
    }
  }, [currentTime, activeVideoClip]);

  const progressPercent = duration > 0 ? (currentTime / duration) * 100 : 0;

  // Calculate transform styles for clip
  const getClipTransform = (clip: Clip): React.CSSProperties => {
    const { x = 0, y = 0, scale = 1, rotation = 0, opacity = 1 } = clip.transform || {};
    return {
      transform: `translate(${x}px, ${y}px) scale(${scale}) rotate(${rotation}deg)`,
      opacity,
    };
  };

  // Get selected clip for transform overlay
  const selectedClip = selectedClipId
    ? tracks.flatMap((t) => t.clips || []).find((c) => c.id === selectedClipId)
    : undefined;

  return (
    <div className="flex flex-col h-full bg-gray-950">
      {/* Video Display */}
      <div className="flex-1 flex items-center justify-center bg-black relative overflow-hidden">
        <div className="relative max-w-full max-h-full">
          {activeAsset && activeAsset.type === 'video' ? (
            <video
              ref={videoRef}
              src={activeAsset.original_url}
              className="max-w-full max-h-full object-contain"
              style={activeVideoClip ? getClipTransform(activeVideoClip) : undefined}
              muted
              playsInline
            />
          ) : (
            <div className="flex flex-col items-center justify-center text-gray-600">
              <div className="w-32 h-32 rounded-lg border-2 border-dashed border-gray-700 flex items-center justify-center mb-4">
                <Film size={48} className="opacity-50" />
              </div>
              <p className="text-sm">No video at current position</p>
              <p className="text-xs text-gray-700 mt-1">
                Add video clips to the timeline to preview
              </p>
            </div>
          )}

          {/* Text Overlays */}
          {activeTextOverlays.map((overlay) => (
            <div
              key={overlay.id}
              className="absolute pointer-events-none"
              style={{
                left: `${overlay.position.x}px`,
                top: `${overlay.position.y}px`,
                fontFamily: overlay.font_family,
                fontSize: `${overlay.font_size}px`,
                color: overlay.font_color,
                backgroundColor: overlay.background_color
                  ? `${overlay.background_color}${Math.round(
                      overlay.background_opacity * 255
                    )
                      .toString(16)
                      .padStart(2, '0')}`
                  : 'transparent',
                textAlign: overlay.alignment as 'left' | 'center' | 'right',
              }}
            >
              {overlay.content}
            </div>
          ))}
        </div>

        {/* Overlay info */}
        <div className="absolute top-4 left-4 bg-black/50 backdrop-blur rounded px-3 py-1.5 text-xs text-white/80">
          {activeVideoClip && activeAsset ? (
            <>
              <span className="font-mono">Clip: {activeVideoClip.id}</span>
              <span className="mx-2">|</span>
              <span>
                {formatTime(activeVideoClip.duration_ms)}
              </span>
            </>
          ) : (
            <span>No active clip</span>
          )}
        </div>

        {/* Selected clip transform info */}
        {selectedClip && (
          <div className="absolute bottom-16 left-4 bg-gray-900/80 backdrop-blur rounded px-3 py-2 text-xs text-white/80">
            <div className="font-medium mb-1">Clip {selectedClip.id} Transform</div>
            <div className="grid grid-cols-2 gap-x-4 gap-y-1 text-gray-400">
              <span>x: {selectedClip.transform.x.toFixed(1)}</span>
              <span>y: {selectedClip.transform.y.toFixed(1)}</span>
              <span>scale: {selectedClip.transform.scale.toFixed(2)}</span>
              <span>rotate: {selectedClip.transform.rotation.toFixed(1)}°</span>
              <span>opacity: {selectedClip.transform.opacity.toFixed(2)}</span>
            </div>
          </div>
        )}
      </div>

      {/* Preview Controls */}
      <div className="bg-gray-900 border-t border-gray-800">
        {/* Progress Bar */}
        <div
          ref={progressRef}
          className="h-6 bg-gray-800 cursor-pointer relative group"
          onClick={handleProgressClick}
        >
          <div
            className="h-full bg-primary-600/50 group-hover:bg-primary-600 transition-colors"
            style={{ width: `${progressPercent}%` }}
          />
          <div
            className="absolute top-0 h-full w-1 bg-white shadow-lg"
            style={{ left: `${progressPercent}%` }}
          />
        </div>

        {/* Control Bar */}
        <div className="flex items-center justify-between px-4 py-3">
          <div className="flex items-center gap-4">
            <div className="flex items-center gap-1">
              <button
                onClick={goToStart}
                className="p-2 rounded hover:bg-gray-700 transition-colors text-gray-400 hover:text-white"
                title="Go to start (Home)"
              >
                <SkipBack size={18} />
              </button>
              <button
                onClick={togglePlayback}
                className="p-2.5 rounded-full bg-white text-gray-900 hover:bg-gray-200 transition-colors"
                title={isPlaying ? 'Pause (Space)' : 'Play (Space)'}
              >
                {isPlaying ? <Pause size={20} /> : <Play size={20} className="ml-0.5" />}
              </button>
              <button
                onClick={goToEnd}
                className="p-2 rounded hover:bg-gray-700 transition-colors text-gray-400 hover:text-white"
                title="Go to end (End)"
              >
                <SkipForward size={18} />
              </button>
            </div>

            <div className="flex items-center gap-2 text-sm text-gray-400">
              <span className="font-mono text-white">{formatTime(currentTime)}</span>
              <span>/</span>
              <span className="font-mono">{formatTime(duration)}</span>
            </div>
          </div>

          <div className="flex items-center gap-3">
            <div className="flex items-center gap-2">
              <Volume2 size={18} className="text-gray-400" />
              <input
                type="range"
                min="0"
                max="100"
                value={volume}
                onChange={(e) => setVolume(parseInt(e.target.value))}
                className="w-20"
              />
            </div>
            <div className="w-px h-6 bg-gray-700" />
            <button className="p-2 rounded hover:bg-gray-700 transition-colors text-gray-400 hover:text-white">
              <Settings size={18} />
            </button>
            <button className="p-2 rounded hover:bg-gray-700 transition-colors text-gray-400 hover:text-white">
              <Maximize size={18} />
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}
