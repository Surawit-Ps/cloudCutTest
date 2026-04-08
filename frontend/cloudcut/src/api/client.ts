import type {
  User, Workspace, Invitation,
  Project, ProjectSettings, Asset, AssetVariant,
  Track, Clip, ClipEffect, Transition, TextOverlay,
  ExportJob, OperationLog,
  CreateProjectInput, CreateClipInput, UpdateClipInput,
  CreateTrackInput, CreateAssetInput, CreateExportJobInput,
  CreateClipEffectInput, UpdateClipEffectInput,
  CreateTransitionInput, CreateTextOverlayInput,
  CreateOperationLogInput
} from '../types';

const API_BASE = 'http://127.0.0.1:3000';

async function request<T>(path: string, options?: RequestInit): Promise<T> {
  const response = await fetch(`${API_BASE}${path}`, {
    ...options,
    headers: {
      'Content-Type': 'application/json',
      ...options?.headers,
    },
  });

  if (!response.ok) {
    const error = await response.text();
    throw new Error(error || `HTTP ${response.status}`);
  }

  return response.json() as Promise<T>;
}

// ===== Health =====
export const healthCheck = () => request<{ status: string }>('/health');

// ===== Users =====
export const listUsers = () => request<User[]>('/users');

// ===== Workspaces =====
export const listWorkspaces = () => request<Workspace[]>('/workspaces');

export const createWorkspace = (data: {
  name: string;
  slug?: string;
  plan?: string;
  owner_id: number;
}) => request<Workspace>('/workspaces', {
  method: 'POST',
  body: JSON.stringify(data),
});

export const getWorkspace = (id: number) =>
  request<Workspace>(`/workspaces/${id}`);

export const inviteToWorkspace = (
  workspaceId: number,
  data: { email: string; role: string; token: string; expires_at: string }
) =>
  request<Invitation>(`/workspaces/${workspaceId}/invite`, {
    method: 'POST',
    body: JSON.stringify(data),
  });

export const updateWorkspaceMember = (
  workspaceId: number,
  userId: number,
  data: { role: string }
) =>
  request<void>(`/workspaces/${workspaceId}/members/${userId}`, {
    method: 'PATCH',
    body: JSON.stringify(data),
  });

export const deleteWorkspaceMember = (workspaceId: number, userId: number) =>
  request<void>(`/workspaces/${workspaceId}/members/${userId}`, {
    method: 'DELETE',
  });

// ===== Projects =====
export const createProject = (data: CreateProjectInput) =>
  request<Project>('/projects', {
    method: 'POST',
    body: JSON.stringify(data),
  });

export const listProjects = (workspaceId?: number) => {
  const params = workspaceId ? `?workspace_id=${workspaceId}` : '';
  return request<Project[]>(`/projects${params}`);
};

export const getProject = (id: number) => request<Project>(`/projects/${id}`);

export const updateProject = (
  id: number,
  data: { name?: string; description?: string; settings?: Partial<ProjectSettings> }
) =>
  request<Project>(`/projects/${id}`, {
    method: 'PATCH',
    body: JSON.stringify(data),
  });

export const deleteProject = (id: number) =>
  request<void>(`/projects/${id}`, { method: 'DELETE' });

export const duplicateProject = (id: number) =>
  request<Project>(`/projects/${id}/duplicate`, { method: 'POST' });

// ===== Assets =====
export const getPresignedUrl = (data: {
  filename: string;
  contentType: string;
}) =>
  request<{ url: string; key: string }>('/assets/presigned-url', {
    method: 'POST',
    body: JSON.stringify(data),
  });

export const confirmAssetUpload = (data: CreateAssetInput) =>
  request<Asset>('/assets/confirm-upload', {
    method: 'POST',
    body: JSON.stringify(data),
  });

export const listAssets = (projectId?: number) => {
  const params = projectId ? `?project_id=${projectId}` : '';
  return request<Asset[]>(`/assets${params}`);
};

export const getAsset = (id: number) => request<Asset>(`/assets/${id}`);

export const getAssetWithVariants = (id: number) =>
  request<{ asset: Asset; variants: AssetVariant[] }>(`/assets/${id}`);

export const deleteAsset = (id: number) =>
  request<void>(`/assets/${id}`, { method: 'DELETE' });

// ===== Tracks =====
export const createTrack = (projectId: number, data: CreateTrackInput) =>
  request<Track>(`/projects/${projectId}/tracks`, {
    method: 'POST',
    body: JSON.stringify(data),
  });

export const listTracks = (projectId: number) => request<Track[]>(`/projects/${projectId}/tracks`);

export const updateTrack = (
  projectId: number,
  trackId: number,
  data: Partial<{
    label: string;
    order_index: number;
    is_locked: boolean;
    is_muted: boolean;
    color: string;
  }>
) =>
  request<Track>(`/projects/${projectId}/tracks/${trackId}`, {
    method: 'PATCH',
    body: JSON.stringify(data),
  });

export const deleteTrack = (projectId: number, trackId: number) =>
  request<void>(`/projects/${projectId}/tracks/${trackId}`, { method: 'DELETE' });

// ===== Clips =====
export const createClip = (projectId: number, data: CreateClipInput) =>
  request<Clip>(`/projects/${projectId}/clips`, {
    method: 'POST',
    body: JSON.stringify(data),
  });

export const listClips = (projectId: number, trackId?: number) => {
  const params = trackId ? `?track_id=${trackId}` : '';
  return request<Clip[]>(`/projects/${projectId}/clips${params}`);
};

export const getClip = (projectId: number, clipId: number) => request<Clip>(`/projects/${projectId}/clips/${clipId}`);

export const updateClip = (
  projectId: number,
  clipId: number,
  data: UpdateClipInput
) =>
  request<Clip>(`/projects/${projectId}/clips/${clipId}`, {
    method: 'PATCH',
    body: JSON.stringify(data),
  });

export const deleteClip = (projectId: number, clipId: number) =>
  request<void>(`/projects/${projectId}/clips/${clipId}`, { method: 'DELETE' });

export const splitClip = (projectId: number, clipId: number, splitTimeMs: number) =>
  request<{ left: Clip; right: Clip }>(`/projects/${projectId}/clips/${clipId}/split`, {
    method: 'POST',
    body: JSON.stringify({ split_time_ms: splitTimeMs }),
  });

export const batchUpdateClips = (
  projectId: number,
  data: { clip_ids: number[]; updates: UpdateClipInput }
) =>
  request<void>(`/projects/${projectId}/clips/batch`, {
    method: 'POST',
    body: JSON.stringify(data),
  });

// ===== Clip Effects =====
export const createClipEffect = (
  projectId: number,
  clipId: number,
  data: CreateClipEffectInput
) =>
  request<ClipEffect>(`/projects/${projectId}/clips/${clipId}/effects`, {
    method: 'POST',
    body: JSON.stringify(data),
  });

export const listClipEffects = (projectId: number, clipId: number) =>
  request<ClipEffect[]>(`/projects/${projectId}/clips/${clipId}/effects`);

export const updateClipEffect = (
  projectId: number,
  clipId: number,
  effectId: number,
  data: UpdateClipEffectInput
) =>
  request<ClipEffect>(`/projects/${projectId}/clips/${clipId}/effects/${effectId}`, {
    method: 'PATCH',
    body: JSON.stringify(data),
  });

export const deleteClipEffect = (
  projectId: number,
  clipId: number,
  effectId: number
) =>
  request<void>(`/projects/${projectId}/clips/${clipId}/effects/${effectId}`, {
    method: 'DELETE',
  });

export const reorderClipEffects = (
  projectId: number,
  clipId: number,
  data: { effect_ids: number[] }
) =>
  request<void>(`/projects/${projectId}/clips/${clipId}/effects/reorder`, {
    method: 'PATCH',
    body: JSON.stringify(data),
  });

// ===== Transitions =====
export const createTransition = (projectId: number, data: CreateTransitionInput) =>
  request<Transition>(`/projects/${projectId}/transitions`, {
    method: 'POST',
    body: JSON.stringify(data),
  });

export const listTransitions = (projectId: number) => request<Transition[]>(`/projects/${projectId}/transitions`);

export const updateTransition = (
  projectId: number,
  transitionId: number,
  data: Partial<Omit<CreateTransitionInput, 'from_clip_id' | 'to_clip_id'>>
) =>
  request<Transition>(`/projects/${projectId}/transitions/${transitionId}`, {
    method: 'PATCH',
    body: JSON.stringify(data),
  });

export const deleteTransition = (projectId: number, transitionId: number) =>
  request<void>(`/projects/${projectId}/transitions/${transitionId}`, {
    method: 'DELETE',
  });

// ===== Text Overlays =====
export const createTextOverlay = (projectId: number, data: CreateTextOverlayInput) =>
  request<TextOverlay>(`/projects/${projectId}/text-overlays`, {
    method: 'POST',
    body: JSON.stringify(data),
  });

export const listTextOverlays = (projectId: number) => request<TextOverlay[]>(`/projects/${projectId}/text-overlays`);

export const updateTextOverlay = (
  projectId: number,
  overlayId: number,
  data: Partial<CreateTextOverlayInput>
) =>
  request<TextOverlay>(`/projects/${projectId}/text-overlays/${overlayId}`, {
    method: 'PATCH',
    body: JSON.stringify(data),
  });

export const deleteTextOverlay = (projectId: number, overlayId: number) =>
  request<void>(`/projects/${projectId}/text-overlays/${overlayId}`, {
    method: 'DELETE',
  });

// ===== Export Jobs =====
export const createExportJob = (projectId: number, data: CreateExportJobInput) =>
  request<ExportJob>(`/projects/${projectId}/exports`, {
    method: 'POST',
    body: JSON.stringify(data),
  });

export const listExportJobs = (projectId: number) => request<ExportJob[]>(`/projects/${projectId}/exports`);

export const getExportJob = (id: number) => request<ExportJob>(`/exports/${id}`);

export const cancelExportJob = (id: number) =>
  request<void>(`/exports/${id}`, { method: 'DELETE' });

// ===== Operation Logs (Collaboration) =====
export const createOperationLog = (data: CreateOperationLogInput) =>
  request<OperationLog>('/operation-logs', {
    method: 'POST',
    body: JSON.stringify(data),
  });

export const listOperationLogs = (
  projectId: number,
  options?: { since?: string; limit?: number; after_seq?: number }
) => {
  const params = new URLSearchParams();
  if (options?.since) params.append('since', options.since);
  if (options?.limit) params.append('limit', options.limit.toString());
  if (options?.after_seq) params.append('after_seq', options.after_seq.toString());
  const query = params.toString() ? `?${params.toString()}` : '';
  return request<OperationLog[]>(`/projects/${projectId}/operation-logs${query}`);
};
