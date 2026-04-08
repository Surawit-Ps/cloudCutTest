import { useEffect, useCallback, useState } from 'react';
import { useNavigate, useParams } from 'react-router-dom';
import { ArrowLeft, Save, Download, Undo, Redo, Loader2 } from 'lucide-react';
import { Timeline } from './Timeline';
import { Preview } from './Preview';
import { AssetPanel } from './AssetPanel';
import { useEditorStore } from '../store/editorStore';
import * as api from '../api/client';
import type { Track, Asset } from '../types';

export function Editor() {
  const navigate = useNavigate();
  const { projectId } = useParams<{ projectId: string }>();
  const [isLoading, setIsLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const {
    currentProject,
    setCurrentProject,
    setTracks,
    setAssets,
    setTransitions,
    setTextOverlays,
    setExports,
    editorState,
    setCurrentTime,
    setDuration,
    addExport,
  } = useEditorStore();

  const { currentTime, isPlaying } = editorState;

  // Load project data with all related entities
  useEffect(() => {
    if (!projectId) return;

    const loadProject = async () => {
      setIsLoading(true);
      setError(null);

      try {
        const project = await api.getProject(parseInt(projectId));
        setCurrentProject(project);

        // Load all related data in parallel
        const [assets, tracksData, transitions, textOverlays, exports] = await Promise.all([
          api.listAssets(project.id).catch(() => [] as Asset[]),
          api.listTracks(project.id).catch(() => [] as Track[]),
          api.listTransitions(project.id).catch(() => []),
          api.listTextOverlays(project.id).catch(() => []),
          api.listExportJobs(project.id).catch(() => []),
        ]);

        setAssets(assets);
        setTransitions(transitions);
        setTextOverlays(textOverlays);
        setExports(exports);

        // Load clips for each track
        const tracksWithClips: Track[] = [];
        for (const track of tracksData) {
          try {
            const clips = await api.listClips(project.id, track.id);
            // Load asset data for each clip
            const clipsWithAssets = await Promise.all(
              clips.map(async (clip) => {
                const asset = assets.find((a) => a.id === clip.asset_id);
                // Load clip effects
                try {
                  const effects = await api.listClipEffects(project.id, clip.id);
                  return { ...clip, asset, effects };
                } catch {
                  return { ...clip, asset, effects: [] };
                }
              })
            );
            tracksWithClips.push({ ...track, clips: clipsWithAssets });
          } catch {
            tracksWithClips.push({ ...track, clips: [] });
          }
        }

        setTracks(tracksWithClips);

        // Calculate project duration from clips
        const allClips = tracksWithClips.flatMap((t) => t.clips || []);
        const maxDuration = allClips.length > 0
          ? Math.max(...allClips.map((c) => c.track_position_ms + c.duration_ms))
          : 60000;
        setDuration(maxDuration);

      } catch (err) {
        console.error('Failed to load project:', err);
        setError('Failed to load project. Using demo data.');

        // Fallback for demo
        setCurrentProject({
          id: parseInt(projectId),
          workspace_id: 1,
          name: `Project ${projectId}`,
          settings: { resolution: '1920x1080', fps: 30, aspect_ratio: '16:9' },
          created_by: 1,
          created_at: new Date().toISOString(),
        });

        // Demo assets
        const demoAssets: Asset[] = [
          {
            id: 1,
            project_id: parseInt(projectId),
            uploaded_by: 1,
            type: 'video',
            original_url: 'https://www.w3schools.com/html/mov_bbb.mp4',
            status: 'ready',
            metadata: { duration_ms: 10000, width: 1920, height: 1080 },
            created_at: new Date().toISOString(),
          },
          {
            id: 2,
            project_id: parseInt(projectId),
            uploaded_by: 1,
            type: 'video',
            original_url: 'https://interactive-examples.mdn.mozilla.net/media/cc0-videos/flower.mp4',
            status: 'ready',
            metadata: { duration_ms: 8000, width: 1920, height: 1080 },
            created_at: new Date().toISOString(),
          },
        ];
        setAssets(demoAssets);

        // Demo tracks with clips
        const demoTracks: Track[] = [
          {
            id: 1,
            project_id: parseInt(projectId),
            type: 'video',
            label: 'V1',
            order_index: 0,
            is_locked: false,
            is_muted: false,
            color: '#FF0000',
            clips: [
              {
                id: 1,
                track_id: 1,
                project_id: parseInt(projectId),
                asset_id: 1,
                track_position_ms: 0,
                in_point_ms: 0,
                out_point_ms: 5000,
                duration_ms: 5000,
                transform: { x: 0, y: 0, scale: 1, rotation: 0, opacity: 1 },
                asset: demoAssets[0],
                effects: [],
                created_at: new Date().toISOString(),
              },
              {
                id: 2,
                track_id: 1,
                project_id: parseInt(projectId),
                asset_id: 1,
                track_position_ms: 5000,
                in_point_ms: 5000,
                out_point_ms: 10000,
                duration_ms: 5000,
                transform: { x: 0, y: 0, scale: 1, rotation: 0, opacity: 1 },
                asset: demoAssets[0],
                effects: [],
                created_at: new Date().toISOString(),
              },
            ],
          },
          {
            id: 2,
            project_id: parseInt(projectId),
            type: 'video',
            label: 'V2',
            order_index: 1,
            is_locked: false,
            is_muted: false,
            color: '#00FF00',
            clips: [
              {
                id: 3,
                track_id: 2,
                project_id: parseInt(projectId),
                asset_id: 2,
                track_position_ms: 3000,
                in_point_ms: 0,
                out_point_ms: 5000,
                duration_ms: 5000,
                transform: { x: 0, y: 0, scale: 1, rotation: 0, opacity: 1 },
                asset: demoAssets[1],
                effects: [],
                created_at: new Date().toISOString(),
              },
            ],
          },
          {
            id: 3,
            project_id: parseInt(projectId),
            type: 'audio',
            label: 'A1',
            order_index: 2,
            is_locked: false,
            is_muted: false,
            color: '#0000FF',
            clips: [],
          },
        ];
        setTracks(demoTracks);
      } finally {
        setIsLoading(false);
      }
    };

    loadProject();
  }, [projectId, setCurrentProject, setTracks, setAssets, setTransitions, setTextOverlays, setExports, setDuration]);

  // Keyboard shortcuts
  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      if ((e.metaKey || e.ctrlKey) && e.key === 's') {
        e.preventDefault();
        handleSave();
      }
      if (e.key === 'Escape') {
        navigate('/dashboard');
      }
    };

    window.addEventListener('keydown', handleKeyDown);
    return () => window.removeEventListener('keydown', handleKeyDown);
  }, [navigate]);

  // Playback loop - sync with RAF for smooth playback
  useEffect(() => {
    if (!isPlaying) return;

    let lastTime = performance.now();
    let rafId: number;

    const tick = () => {
      const now = performance.now();
      const delta = now - lastTime;
      lastTime = now;

      setCurrentTime(currentTime + delta);

      rafId = requestAnimationFrame(tick);
    };

    rafId = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(rafId);
  }, [isPlaying, currentTime, setCurrentTime]);

  const handleSave = useCallback(async () => {
    if (!currentProject) return;
    try {
      await api.updateProject(currentProject.id, {
        name: currentProject.name,
        description: currentProject.description,
        settings: currentProject.settings,
      });
      console.log('Project saved');
    } catch (err) {
      console.error('Failed to save:', err);
    }
  }, [currentProject]);

  const handleExport = useCallback(async () => {
    if (!currentProject) return;
    try {
      const job = await api.createExportJob(currentProject.id, {
        requested_by: 1, // TODO: use actual user ID
        format: 'mp4',
        resolution: '1080p',
        quality: 'high',
      });
      addExport(job);
      console.log('Export started:', job.id);
    } catch (err) {
      console.error('Export failed:', err);
    }
  }, [currentProject, addExport]);

  if (isLoading) {
    return (
      <div className="flex flex-col h-screen bg-gray-950 items-center justify-center">
        <Loader2 size={48} className="animate-spin text-primary-500 mb-4" />
        <p className="text-gray-400">Loading project...</p>
      </div>
    );
  }

  return (
    <div className="flex flex-col h-screen bg-gray-950">
      {/* Header */}
      <header className="flex items-center justify-between px-4 py-2 bg-gray-900 border-b border-gray-800">
        <div className="flex items-center gap-4">
          <button
            onClick={() => navigate('/dashboard')}
            className="p-2 rounded hover:bg-gray-800 transition-colors text-gray-400 hover:text-white"
          >
            <ArrowLeft size={20} />
          </button>
          <div>
            <h1 className="text-sm font-semibold text-gray-200">
              {currentProject?.name || 'Untitled Project'}
            </h1>
            <p className="text-xs text-gray-500">
              {currentProject?.settings?.resolution || '1920x1080'} •{' '}
              {currentProject?.settings?.fps || 30}fps •{' '}
              {currentProject?.settings?.aspect_ratio || '16:9'}
            </p>
          </div>
        </div>

        {error && (
          <div className="text-xs text-yellow-500 bg-yellow-500/10 px-3 py-1 rounded">
            {error}
          </div>
        )}

        <div className="flex items-center gap-2">
          <button className="p-2 rounded hover:bg-gray-800 text-gray-400 hover:text-white transition-colors">
            <Undo size={18} />
          </button>
          <button className="p-2 rounded hover:bg-gray-800 text-gray-400 hover:text-white transition-colors">
            <Redo size={18} />
          </button>
          <div className="w-px h-6 bg-gray-700 mx-2" />
          <button
            onClick={handleSave}
            className="flex items-center gap-2 px-3 py-1.5 rounded bg-gray-800 hover:bg-gray-700 text-gray-300 text-sm font-medium transition-colors"
          >
            <Save size={16} />
            Save
          </button>
          <button
            onClick={handleExport}
            className="flex items-center gap-2 px-3 py-1.5 rounded bg-primary-600 hover:bg-primary-700 text-white text-sm font-medium transition-colors"
          >
            <Download size={16} />
            Export
          </button>
        </div>
      </header>

      {/* Main Content */}
      <div className="flex-1 flex overflow-hidden">
        {/* Left: Preview */}
        <div className="flex-1 flex flex-col">
          <div className="flex-1 bg-black">
            <Preview />
          </div>
          <div className="h-64">
            <Timeline />
          </div>
        </div>

        {/* Right: Asset Panel */}
        <AssetPanel />
      </div>
    </div>
  );
}
