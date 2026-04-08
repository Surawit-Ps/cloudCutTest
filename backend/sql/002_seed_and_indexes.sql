-- Add indexes (idempotent)
CREATE INDEX IF NOT EXISTS idx_users_email ON users(email);
CREATE INDEX IF NOT EXISTS idx_workspace_members_user_id ON workspace_members(user_id);
CREATE INDEX IF NOT EXISTS idx_projects_workspace_id ON projects(workspace_id);
CREATE INDEX IF NOT EXISTS idx_assets_project_id ON assets(project_id);
CREATE INDEX IF NOT EXISTS idx_tracks_project_id ON tracks(project_id);
CREATE INDEX IF NOT EXISTS idx_clips_project_id ON clips(project_id);
CREATE INDEX IF NOT EXISTS idx_clips_track_id ON clips(track_id);
CREATE INDEX IF NOT EXISTS idx_clip_effects_clip_id ON clip_effects(clip_id);
CREATE INDEX IF NOT EXISTS idx_operation_logs_project_id ON operation_logs(project_id);

-- Seed data: users, workspace, projects, assets, tracks, clips, effects
-- Users
INSERT INTO users (id, email, name, avatar_url, oauth_provider, created_at)
VALUES
(1, 'alice@example.com', 'Alice', 'https://example.com/alice.jpg', NULL, now()),
(2, 'bob@example.com', 'Bob', 'https://example.com/bob.jpg', NULL, now())
ON CONFLICT DO NOTHING;

-- Workspace
INSERT INTO workspaces (id, name, slug, plan, owner_id, created_at)
VALUES
(1, 'Video Team', 'video-team', 'pro', 1, now())
ON CONFLICT DO NOTHING;

-- Membership
INSERT INTO workspace_members (workspace_id, user_id, role, created_at)
VALUES (1, 1, 'owner', now()), (1, 2, 'editor', now())
ON CONFLICT DO NOTHING;

-- Projects
INSERT INTO projects (id, workspace_id, name, description, settings, created_by, created_at)
VALUES
(1, 1, 'Intro Video', 'Marketing intro', '{"resolution":"1080p","fps":30,"aspect_ratio":"16:9"}', 1, now()),
(2, 1, 'Tutorial Video', 'How-to tutorial', '{"resolution":"720p","fps":30,"aspect_ratio":"16:9"}', 2, now())
ON CONFLICT DO NOTHING;

-- Assets
INSERT INTO assets (id, project_id, uploaded_by, type, original_url, status, metadata, created_at)
VALUES
(1, 1, 1, 'video', 'https://www.w3schools.com/html/mov_bbb.mp4', 'ready', '{"duration_ms":10000,"width":1920,"height":1080}', now()),
(2, 1, 2, 'video', 'https://interactive-examples.mdn.mozilla.net/media/cc0-videos/flower.mp4', 'ready', '{"duration_ms":8000,"width":1920,"height":1080}', now()),
(3, 1, 1, 'audio', 'https://www.soundhelix.com/examples/mp3/SoundHelix-Song-1.mp3', 'ready', '{"duration_ms":15000}', now())
ON CONFLICT DO NOTHING;


-- Asset variants
INSERT INTO asset_variants (asset_id, type, url, metadata, created_at)
VALUES
(1, 'proxy', 'r2://proxies/intro_proxy.mp4', '{"resolution":"640x360"}', now()),
(1, 'thumbnail_strip', 'r2://thumbs/intro_strip.jpg', '{"interval_ms":1000}', now())
ON CONFLICT DO NOTHING;

-- Tracks
INSERT INTO tracks (id, project_id, type, label, order_index, is_locked, is_muted, color, created_at)
VALUES
(1, 1, 'video', 'V1', 1, FALSE, FALSE, '#FF0000', now()),
(2, 1, 'video', 'V2', 2, FALSE, FALSE, '#00FF00', now()),
(3, 1, 'audio', 'A1', 3, FALSE, FALSE, '#0000FF', now())
ON CONFLICT DO NOTHING;

-- Clips (5+)
INSERT INTO clips (id, track_id, project_id, asset_id, track_position_ms, in_point_ms, out_point_ms, transform, created_at)
VALUES
(1, 1, 1, 1, 0, 0, 3000, '{"x":0,"y":0,"scale":1,"rotation":0,"opacity":1}', now()),
(2, 1, 1, 1, 3000, 3000, 6000, '{"x":10,"y":0,"scale":1.1,"rotation":0,"opacity":1}', now()),
(3, 2, 1, 2, 0, 0, 4000, '{"x":0,"y":0,"scale":1,"rotation":0,"opacity":1}', now()),
(4, 2, 1, 2, 4000, 4000, 8000, '{"x":0,"y":10,"scale":1,"rotation":0,"opacity":0.8}', now()),
(5, 3, 1, 3, 0, 0, 10000, '{"x":0,"y":0,"scale":1,"rotation":0,"opacity":1}', now()),
(6, 1, 2, 1, 0, 0, 2000, '{"x":5,"y":5,"scale":0.9,"rotation":0,"opacity":1}', now())
ON CONFLICT DO NOTHING;

-- Clip effects
INSERT INTO clip_effects (clip_id, type, order_index, params, enabled, created_at)
VALUES
(1, 'brightness', 1, '{"value":1.2}', TRUE, now()),
(1, 'contrast', 2, '{"value":1.1}', TRUE, now()),
(2, 'blur', 1, '{"radius":5}', TRUE, now()),
(3, 'saturation', 1, '{"value":1.5}', TRUE, now()),
(4, 'brightness', 1, '{"value":0.8}', TRUE, now()),
(5, 'contrast', 1, '{"value":1.05}', TRUE, now())
ON CONFLICT DO NOTHING;

-- Transitions
INSERT INTO transitions (project_id, from_clip_id, to_clip_id, type, duration_ms, params, created_at)
VALUES
(1, 1, 2, 'fade', 500, '{"easing":"linear"}', now()),
(1, 2, 3, 'dissolve', 700, '{}', now())
ON CONFLICT DO NOTHING;

-- Text overlays
INSERT INTO text_overlays (project_id, track_position_ms, duration_ms, content, font_family, font_size, font_color, position, alignment, background_color, background_opacity, animation, created_at)
VALUES
(1, 1000, 3000, 'Welcome!', 'Arial', 48, '#FFFFFF', '{"x":100,"y":200}', 'center', '#000000', 0.5, 'fade_in', now())
ON CONFLICT DO NOTHING;

-- Export job
INSERT INTO export_jobs (project_id, requested_by, format, resolution, quality, status, progress_percent, created_at)
VALUES
(1, 1, 'mp4', '1080p', 'high', 'processing', 45, now())
ON CONFLICT DO NOTHING;

-- Operation logs
INSERT INTO operation_logs (id, project_id, user_id, operation_type, payload, created_at, client_seq)
VALUES
(gen_random_uuid(), 1, 1, 'clip.add', '{"clip_id":1}'::jsonb, now(), 1),
(gen_random_uuid(), 1, 2, 'clip.move', '{"clip_id":2,"to":3000}'::jsonb, now(), 2)
ON CONFLICT DO NOTHING;

-- Reset all sequences to prevent duplicate key violations
SELECT setval('users_id_seq', (SELECT COALESCE(MAX(id), 1) FROM users) + 1);
SELECT setval('workspaces_id_seq', (SELECT COALESCE(MAX(id), 1) FROM workspaces) + 1);
SELECT setval('workspace_members_id_seq', (SELECT COALESCE(MAX(id), 1) FROM workspace_members) + 1);
SELECT setval('projects_id_seq', (SELECT COALESCE(MAX(id), 1) FROM projects) + 1);
SELECT setval('assets_id_seq', (SELECT COALESCE(MAX(id), 1) FROM assets) + 1);
SELECT setval('asset_variants_id_seq', (SELECT COALESCE(MAX(id), 1) FROM asset_variants) + 1);
SELECT setval('tracks_id_seq', (SELECT COALESCE(MAX(id), 1) FROM tracks) + 1);
SELECT setval('clips_id_seq', (SELECT COALESCE(MAX(id), 1) FROM clips) + 1);
SELECT setval('clip_effects_id_seq', (SELECT COALESCE(MAX(id), 1) FROM clip_effects) + 1);
SELECT setval('transitions_id_seq', (SELECT COALESCE(MAX(id), 1) FROM transitions) + 1);
SELECT setval('text_overlays_id_seq', (SELECT COALESCE(MAX(id), 1) FROM text_overlays) + 1);
SELECT setval('export_jobs_id_seq', (SELECT COALESCE(MAX(id), 1) FROM export_jobs) + 1);

