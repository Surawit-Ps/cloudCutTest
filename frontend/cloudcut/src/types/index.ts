// User & Workspace
export interface User {
  id: number;
  email: string;
  name: string;
  avatar_url?: string;
  oauth_provider?: string;
  created_at: string;
  updated_at?: string;
  deleted_at?: string;
}

export interface Workspace {
  id: number;
  name: string;
  slug: string;
  plan: 'free' | 'pro' | 'team';
  owner_id: number;
  created_at: string;
  updated_at?: string;
  deleted_at?: string;
}

export interface WorkspaceMember {
  id: number;
  workspace_id: number;
  user_id: number;
  role: 'owner' | 'admin' | 'editor' | 'viewer';
  created_at: string;
}

export interface Invitation {
  id: number;
  workspace_id: number;
  email: string;
  role: 'owner' | 'admin' | 'editor' | 'viewer';
  status: 'pending' | 'accepted' | 'expired';
  token: string;
  expires_at: string;
  created_at: string;
}

// Projects & Assets
export interface ProjectSettings {
  resolution?: string;      // e.g., "1080p", "720p", "4k"
  fps?: number;             // e.g., 30, 60
  aspect_ratio?: string;    // e.g., "16:9", "4:3", "9:16"
}

export interface Project {
  id: number;
  workspace_id: number;
  name: string;
  description?: string;
  settings: ProjectSettings;
  created_by: number;
  created_at: string;
  updated_at?: string;
  deleted_at?: string;
}

export interface AssetMetadata {
  duration_ms?: number;
  width?: number;
  height?: number;
  codec?: string;
  file_size_bytes?: number;
}

export interface Asset {
  id: number;
  project_id: number;
  uploaded_by: number;
  type: 'video' | 'audio' | 'image';
  original_url: string;
  status: 'uploading' | 'processing' | 'ready' | 'failed';
  metadata: AssetMetadata;
  variants?: AssetVariant[];
  created_at: string;
  updated_at?: string;
}

export interface AssetVariantMetadata {
  resolution?: string;
  interval_ms?: number;
}

export interface AssetVariant {
  id: number;
  asset_id: number;
  type: 'proxy' | 'thumbnail_strip' | 'waveform_data';
  url: string;
  metadata: AssetVariantMetadata;
  created_at: string;
}

// Timeline Data
export interface Track {
  id: number;
  project_id: number;
  type: 'video' | 'audio';
  label: string;            // e.g., "V1", "A1"
  order_index: number;
  is_locked: boolean;
  is_muted: boolean;
  color?: string;
  clips: Clip[];
  created_at?: string;
}

export interface Transform {
  x: number;
  y: number;
  scale: number;
  rotation: number;
  opacity: number;
}

export interface Clip {
  id: number;
  track_id: number;
  project_id: number;
  asset_id: number;
  track_position_ms: number;    // Position on timeline (start point)
  in_point_ms: number;          // Start point in source asset
  out_point_ms: number;         // End point in source asset
  duration_ms: number;          // Computed: out_point_ms - in_point_ms
  transform: Transform;
  asset?: Asset;
  effects?: ClipEffect[];
  created_at?: string;
  updated_at?: string;
  deleted_at?: string;
}

export interface ClipEffect {
  id: number;
  clip_id: number;
  type: 'brightness' | 'contrast' | 'saturation' | 'blur' | string;
  order_index: number;
  params: Record<string, number>;  // e.g., { value: 1.2 }
  enabled: boolean;
  created_at?: string;
  updated_at?: string;
}

export interface Transition {
  id: number;
  project_id: number;
  from_clip_id: number;
  to_clip_id: number;
  type: 'dissolve' | 'wipe_left' | 'wipe_right' | 'fade' | string;
  duration_ms: number;
  params: Record<string, unknown>;  // e.g., { easing: "linear" }
  created_at?: string;
  updated_at?: string;
}

export interface TextOverlayPosition {
  x: number;
  y: number;
}

export interface TextOverlay {
  id: number;
  project_id: number;
  track_position_ms: number;
  duration_ms: number;
  content: string;
  font_family: string;
  font_size: number;
  font_color: string;
  position: TextOverlayPosition;
  alignment: 'left' | 'center' | 'right' | string;
  background_color?: string;
  background_opacity: number;
  animation: 'fade_in' | 'typewriter' | 'none' | string;
  created_at?: string;
  updated_at?: string;
}

// Exports & Jobs
export interface ExportJob {
  id: number;
  project_id: number;
  requested_by: number;
  format: 'mp4' | 'webm';
  resolution: '720p' | '1080p' | '4k';
  quality: 'draft' | 'standard' | 'high';
  status: 'queued' | 'processing' | 'uploading' | 'completed' | 'failed' | 'cancelled';
  progress_percent: number;
  output_url?: string;
  output_file_size?: number;
  started_at?: string;
  completed_at?: string;
  expires_at?: string;
  error_message?: string;
  idempotency_key?: string;
  created_at?: string;
  updated_at?: string;
}

// Operation Log (for collaboration sync)
export interface OperationLog {
  id: string;           // UUID v7
  project_id: number;
  user_id: number;
  operation_type: 'clip.add' | 'clip.move' | 'clip.trim' | 'clip.delete' |
                    'effect.update' | 'track.add' | 'track.delete' | string;
  payload: Record<string, unknown>;
  created_at: string;
  client_seq: number;   // Sequence number from client for ordering
}

// Editor State
export interface EditorState {
  currentTime: number;
  duration: number;
  isPlaying: boolean;
  zoom: number;
  selectedClipId: number | null;
  selectedTrackId: number | null;
}

// Input DTOs
export interface CreateProjectInput {
  workspace_id: number;
  name: string;
  description?: string;
  created_by: number;
  settings?: ProjectSettings;
}

export interface CreateClipInput {
  track_id: number;
  asset_id: number;
  track_position_ms: number;
  in_point_ms: number;
  out_point_ms: number;
  transform?: Partial<Transform>;
}

export interface UpdateClipInput {
  track_id?: number;
  track_position_ms?: number;
  in_point_ms?: number;
  out_point_ms?: number;
  transform?: Partial<Transform>;
}

export interface CreateTrackInput {
  type: 'video' | 'audio';
  label: string;
  order_index: number;
  color?: string;
}

export interface CreateAssetInput {
  project_id: number;
  uploaded_by: number;
  type: 'video' | 'audio' | 'image';
  original_url: string;
  metadata?: AssetMetadata;
}

export interface CreateExportJobInput {
  requested_by: number;
  format: 'mp4' | 'webm';
  resolution: '720p' | '1080p' | '4k';
  quality: 'draft' | 'standard' | 'high';
  idempotency_key?: string;
}

export interface CreateClipEffectInput {
  type: string;
  order_index: number;
  params: Record<string, number>;
  enabled?: boolean;
}

export interface UpdateClipEffectInput {
  order_index?: number;
  params?: Record<string, number>;
  enabled?: boolean;
}

export interface CreateTransitionInput {
  from_clip_id: number;
  to_clip_id: number;
  type: string;
  duration_ms: number;
  params?: Record<string, unknown>;
}

export interface CreateTextOverlayInput {
  track_position_ms: number;
  duration_ms: number;
  content: string;
  font_family?: string;
  font_size?: number;
  font_color?: string;
  position?: Partial<TextOverlayPosition>;
  alignment?: string;
  background_color?: string;
  background_opacity?: number;
  animation?: string;
}

export interface CreateOperationLogInput {
  project_id: number;
  user_id: number;
  operation_type: string;
  payload: Record<string, unknown>;
  client_seq: number;
}
