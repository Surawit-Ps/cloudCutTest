import { useState, useCallback, useRef } from 'react';
import {
  Upload,
  Film,
  Music,
  Image,
  MoreVertical,
  Trash2,
  Search,
  FolderOpen,
  CheckCircle2,
  AlertCircle,
  Clock,
} from 'lucide-react';
import { useEditorStore } from '../store/editorStore';
import * as api from '../api/client';
import { formatDuration } from '../utils/time';
import type { Asset, AssetMetadata } from '../types';

export function AssetPanel() {
  const { assets, currentProject, addAsset, deleteAsset, updateAsset } = useEditorStore();
  const [activeTab, setActiveTab] = useState<'all' | 'video' | 'audio' | 'image'>('all');
  const [searchQuery, setSearchQuery] = useState('');
  const [isDragging, setIsDragging] = useState(false);
  const [uploadProgress, setUploadProgress] = useState<Record<number, number>>({});
  const fileInputRef = useRef<HTMLInputElement>(null);

  const filteredAssets = assets.filter((asset) => {
    const matchesTab = activeTab === 'all' || asset.type === activeTab;
    const matchesSearch =
      asset.id.toString().includes(searchQuery) ||
      asset.metadata?.codec?.toLowerCase().includes(searchQuery.toLowerCase());
    return matchesTab && matchesSearch;
  });

  const handleFileSelect = useCallback(
    async (e: React.ChangeEvent<HTMLInputElement>) => {
      const files = e.target.files;
      if (!files || !currentProject) return;

      for (const file of Array.from(files)) {
        const type = file.type.startsWith('video/')
          ? 'video'
          : file.type.startsWith('audio/')
          ? 'audio'
          : 'image';

        // Create temp ID for tracking
        const tempId = Date.now() + Math.random();

        // Create asset with uploading status
        const tempAsset: Asset = {
          id: tempId,
          project_id: currentProject.id,
          uploaded_by: 1,
          type: type as 'video' | 'audio' | 'image',
          original_url: URL.createObjectURL(file),
          status: 'uploading',
          metadata: {
            file_size_bytes: file.size,
            codec: file.type,
          },
          created_at: new Date().toISOString(),
        };

        addAsset(tempAsset);
        setUploadProgress((prev) => ({ ...prev, [tempId]: 0 }));

        // Simulate upload progress
        const progressInterval = setInterval(() => {
          setUploadProgress((prev) => {
            const current = prev[tempId] || 0;
            if (current >= 90) {
              clearInterval(progressInterval);
              return prev;
            }
            return { ...prev, [tempId]: current + 10 };
          });
        }, 200);

        try {
          // Get presigned URL
          const { url, key } = await api.getPresignedUrl({
            filename: file.name,
            contentType: file.type,
          });

          // Upload to storage
          await fetch(url, {
            method: 'PUT',
            body: file,
            headers: { 'Content-Type': file.type },
          });

          clearInterval(progressInterval);
          setUploadProgress((prev) => ({ ...prev, [tempId]: 100 }));

          // Confirm upload to backend
          const metadata: AssetMetadata = {
            duration_ms: type === 'video' || type === 'audio' ? 5000 : undefined,
            width: type === 'video' || type === 'image' ? 1920 : undefined,
            height: type === 'video' || type === 'image' ? 1080 : undefined,
            codec: file.type,
            file_size_bytes: file.size,
          };

          const confirmedAsset = await api.confirmAssetUpload({
            project_id: currentProject.id,
            uploaded_by: 1, // TODO: use actual user ID
            type: type as 'video' | 'audio' | 'image',
            original_url: key,
            metadata,
          });

          // Replace temp asset with confirmed one
          deleteAsset(tempId);
          addAsset(confirmedAsset);
        } catch (err) {
          console.error('Upload failed:', err);
          updateAsset(tempId, { status: 'failed' });
        } finally {
          setUploadProgress((prev) => {
            const next = { ...prev };
            delete next[tempId];
            return next;
          });
        }
      }

      e.target.value = '';
    },
    [currentProject, addAsset, deleteAsset, updateAsset]
  );

  const handleDrop = useCallback(
    async (e: React.DragEvent) => {
      e.preventDefault();
      setIsDragging(false);

      if (!currentProject) return;

      const files = Array.from(e.dataTransfer.files);
      for (const file of files) {
        const type = file.type.startsWith('video/')
          ? 'video'
          : file.type.startsWith('audio/')
          ? 'audio'
          : 'image';

        const tempAsset: Asset = {
          id: Date.now() + Math.random(),
          project_id: currentProject.id,
          uploaded_by: 1,
          type: type as 'video' | 'audio' | 'image',
          original_url: URL.createObjectURL(file),
          status: 'uploading',
          metadata: {
            file_size_bytes: file.size,
            codec: file.type,
          },
          created_at: new Date().toISOString(),
        };

        addAsset(tempAsset);
      }
    },
    [currentProject, addAsset]
  );

  const handleDragOver = useCallback((e: React.DragEvent) => {
    e.preventDefault();
    setIsDragging(true);
  }, []);

  const handleDragLeave = useCallback((e: React.DragEvent) => {
    e.preventDefault();
    setIsDragging(false);
  }, []);

  const handleAssetDragStart = (e: React.DragEvent, asset: Asset) => {
    e.dataTransfer.setData('application/json', JSON.stringify(asset));
    e.dataTransfer.effectAllowed = 'copy';
  };

  const tabs = [
    { id: 'all', label: 'All', icon: FolderOpen },
    { id: 'video', label: 'Video', icon: Film },
    { id: 'audio', label: 'Audio', icon: Music },
    { id: 'image', label: 'Images', icon: Image },
  ];

  return (
    <div className="flex flex-col h-full bg-gray-900 border-l border-gray-800 w-72">
      {/* Header */}
      <div className="flex items-center justify-between px-4 py-3 border-b border-gray-800">
        <h2 className="text-sm font-semibold text-gray-200">Assets</h2>
        <button
          onClick={() => fileInputRef.current?.click()}
          className="flex items-center gap-1 px-3 py-1.5 rounded bg-primary-600 hover:bg-primary-700 text-white text-xs font-medium transition-colors"
        >
          <Upload size={14} />
          Upload
        </button>
        <input
          ref={fileInputRef}
          type="file"
          multiple
          accept="video/*,audio/*,image/*"
          className="hidden"
          onChange={handleFileSelect}
        />
      </div>

      {/* Search */}
      <div className="px-4 py-2 border-b border-gray-800">
        <div className="relative">
          <Search size={14} className="absolute left-2.5 top-1/2 -translate-y-1/2 text-gray-500" />
          <input
            type="text"
            placeholder="Search assets..."
            value={searchQuery}
            onChange={(e) => setSearchQuery(e.target.value)}
            className="w-full pl-9 pr-3 py-1.5 bg-gray-800 border border-gray-700 rounded text-sm text-gray-200 placeholder-gray-500 focus:outline-none focus:border-primary-500"
          />
        </div>
      </div>

      {/* Tabs */}
      <div className="flex border-b border-gray-800">
        {tabs.map((tab) => (
          <button
            key={tab.id}
            onClick={() => setActiveTab(tab.id as typeof activeTab)}
            className={`flex-1 flex items-center justify-center gap-1.5 py-2 text-xs font-medium transition-colors ${
              activeTab === tab.id
                ? 'text-primary-400 border-b-2 border-primary-400 bg-primary-400/10'
                : 'text-gray-400 hover:text-gray-200 hover:bg-gray-800'
            }`}
          >
            <tab.icon size={14} />
            {tab.label}
          </button>
        ))}
      </div>

      {/* Asset List */}
      <div
        className={`flex-1 overflow-y-auto p-2 ${isDragging ? 'bg-primary-900/20' : ''}`}
        onDrop={handleDrop}
        onDragOver={handleDragOver}
        onDragLeave={handleDragLeave}
      >
        {filteredAssets.length === 0 ? (
          <div className="flex flex-col items-center justify-center h-32 text-center">
            <p className="text-gray-500 text-sm">No assets found</p>
            <p className="text-gray-600 text-xs mt-1">
              Drag and drop files here
              <br />
              or click Upload
            </p>
          </div>
        ) : (
          <div className="space-y-2">
            {filteredAssets.map((asset) => (
              <AssetItem
                key={asset.id}
                asset={asset}
                uploadProgress={uploadProgress[asset.id]}
                onDelete={() => deleteAsset(asset.id)}
                onDragStart={(e) => handleAssetDragStart(e, asset)}
              />
            ))}
          </div>
        )}
      </div>

      {/* Footer */}
      <div className="px-4 py-2 border-t border-gray-800 text-xs text-gray-500">
        {filteredAssets.length} of {assets.length} assets
      </div>
    </div>
  );
}

function AssetItem({
  asset,
  uploadProgress,
  onDelete,
  onDragStart,
}: {
  asset: Asset;
  uploadProgress?: number;
  onDelete: () => void;
  onDragStart: (e: React.DragEvent) => void;
}) {
  const [showMenu, setShowMenu] = useState(false);

  const iconMap = {
    video: Film,
    audio: Music,
    image: Image,
  };

  const colorMap = {
    video: 'text-blue-400 bg-blue-400/10',
    audio: 'text-green-400 bg-green-400/10',
    image: 'text-purple-400 bg-purple-400/10',
  };

  const Icon = iconMap[asset.type];

  const formatFileSize = (bytes?: number) => {
    if (!bytes) return '';
    const sizes = ['B', 'KB', 'MB', 'GB'];
    const i = Math.floor(Math.log(bytes) / Math.log(1024));
    return `${(bytes / Math.pow(1024, i)).toFixed(1)} ${sizes[i]}`;
  };

  const isUploading = asset.status === 'uploading' && uploadProgress !== undefined;

  return (
    <div
      draggable={asset.status === 'ready'}
      onDragStart={onDragStart}
      className={`group flex items-center gap-3 p-2 rounded transition-colors ${
        asset.status === 'ready'
          ? 'hover:bg-gray-800 cursor-move'
          : 'opacity-70 cursor-not-allowed'
      }`}
    >
      <div className={`p-2 rounded ${colorMap[asset.type]}`}>
        <Icon size={18} />
      </div>

      <div className="flex-1 min-w-0">
        <div className="flex items-center gap-1.5">
          <p className="text-sm text-gray-300 truncate">
            {asset.type} {asset.id}
          </p>
          {getStatusIcon(asset.status)}
        </div>
        <div className="flex items-center gap-2 text-xs text-gray-500">
          <span>{asset.metadata?.codec?.split('/')[1] || asset.type}</span>
          {asset.metadata?.duration_ms && (
            <>
              <span>•</span>
              <span>{formatDuration(asset.metadata.duration_ms / 1000)}</span>
            </>
          )}
          {asset.metadata?.file_size_bytes && (
            <>
              <span>•</span>
              <span>{formatFileSize(asset.metadata.file_size_bytes)}</span>
            </>
          )}
        </div>

        {/* Upload progress bar */}
        {isUploading && (
          <div className="mt-1.5">
            <div className="h-1 bg-gray-700 rounded-full overflow-hidden">
              <div
                className="h-full bg-primary-500 transition-all duration-200"
                style={{ width: `${uploadProgress}%` }}
              />
            </div>
            <span className="text-[10px] text-gray-500">{uploadProgress}%</span>
          </div>
        )}

        {/* Asset variants indicator */}
        {asset.variants && asset.variants.length > 0 && (
          <div className="flex items-center gap-1 mt-1">
            {asset.variants.map((v) => (
              <span
                key={v.id}
                className="text-[10px] px-1.5 py-0.5 rounded bg-gray-700 text-gray-400"
              >
                {v.type}
              </span>
            ))}
          </div>
        )}
      </div>

      <div className="relative">
        {asset.status === 'ready' && (
          <button
            onClick={() => setShowMenu(!showMenu)}
            className="p-1.5 rounded opacity-0 group-hover:opacity-100 hover:bg-gray-700 transition-all"
          >
            <MoreVertical size={14} className="text-gray-400" />
          </button>
        )}

        {showMenu && (
          <>
            <div className="fixed inset-0 z-40" onClick={() => setShowMenu(false)} />
            <div className="absolute right-0 bottom-full mb-1 w-32 bg-gray-800 rounded shadow-lg border border-gray-700 z-50">
              <button
                onClick={() => {
                  onDelete();
                  setShowMenu(false);
                }}
                className="flex items-center gap-2 w-full px-3 py-2 text-sm text-red-400 hover:bg-gray-700 rounded"
              >
                <Trash2 size={14} />
                Delete
              </button>
            </div>
          </>
        )}
      </div>
    </div>
  );
}

function getStatusIcon(status: Asset['status']) {
  switch (status) {
    case 'ready':
      return <CheckCircle2 size={12} className="text-green-400" />;
    case 'uploading':
    case 'processing':
      return <Clock size={12} className="text-yellow-400" />;
    case 'failed':
      return <AlertCircle size={12} className="text-red-400" />;
    default:
      return null;
  }
}
