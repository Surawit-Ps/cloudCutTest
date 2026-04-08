use sqlx::PgPool;

pub mod queries;

pub async fn init_db(pool: &PgPool) -> anyhow::Result<()> {
    // Create core tables; idempotent
    let sql = r#"
    CREATE EXTENSION IF NOT EXISTS "pgcrypto";

    CREATE TABLE IF NOT EXISTS users (
        id BIGSERIAL PRIMARY KEY,
        email VARCHAR(255) UNIQUE NOT NULL,
        name VARCHAR(255) NOT NULL,
        avatar_url TEXT,
        oauth_provider VARCHAR(50),
            created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
            updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
            deleted_at TIMESTAMP WITH TIME ZONE
    );

    CREATE TABLE IF NOT EXISTS workspaces (
        id BIGSERIAL PRIMARY KEY,
        name VARCHAR(255) NOT NULL,
        slug VARCHAR(255) UNIQUE NOT NULL,
        plan VARCHAR(50) DEFAULT 'free' CHECK (plan IN ('free', 'pro', 'team')),
        owner_id BIGINT NOT NULL,
            created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
            updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
            deleted_at TIMESTAMP WITH TIME ZONE
    );

    CREATE TABLE IF NOT EXISTS workspace_members (
        id BIGSERIAL PRIMARY KEY,
        workspace_id BIGINT NOT NULL,
        user_id BIGINT NOT NULL,
        role VARCHAR(50) NOT NULL CHECK (role IN ('owner', 'admin', 'editor', 'viewer')),
            created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
        UNIQUE(workspace_id, user_id)
    );

    CREATE TABLE IF NOT EXISTS invitations (
        id BIGSERIAL PRIMARY KEY,
        workspace_id BIGINT NOT NULL,
        email VARCHAR(255) NOT NULL,
        role VARCHAR(50) NOT NULL CHECK (role IN ('owner', 'admin', 'editor', 'viewer')),
        status VARCHAR(50) DEFAULT 'pending' CHECK (status IN ('pending', 'accepted', 'expired')),
        token VARCHAR(255) UNIQUE NOT NULL,
        expires_at TIMESTAMP NOT NULL,
            created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
        UNIQUE(workspace_id, email)
    );

    CREATE TABLE IF NOT EXISTS projects (
        id BIGSERIAL PRIMARY KEY,
        workspace_id BIGINT NOT NULL,
        name VARCHAR(255) NOT NULL,
        description TEXT,
        settings JSONB DEFAULT '{}',
        created_by BIGINT NOT NULL,
            created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
            updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
            deleted_at TIMESTAMP WITH TIME ZONE
    );

    CREATE TABLE IF NOT EXISTS assets (
        id BIGSERIAL PRIMARY KEY,
        project_id BIGINT NOT NULL,
        uploaded_by BIGINT NOT NULL,
        type VARCHAR(50) NOT NULL CHECK (type IN ('video', 'audio', 'image')),
        original_url TEXT NOT NULL,
        status VARCHAR(50) DEFAULT 'uploading' CHECK (status IN ('uploading', 'processing', 'ready', 'failed')),
        metadata JSONB DEFAULT '{}',
            created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
            updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
    );

    CREATE TABLE IF NOT EXISTS asset_variants (
        id BIGSERIAL PRIMARY KEY,
        asset_id BIGINT NOT NULL,
        type VARCHAR(50) NOT NULL CHECK (type IN ('proxy', 'thumbnail_strip', 'waveform_data')),
        url TEXT NOT NULL,
        metadata JSONB DEFAULT '{}',
            created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
    );

    CREATE TABLE IF NOT EXISTS tracks (
        id BIGSERIAL PRIMARY KEY,
        project_id BIGINT NOT NULL,
        type VARCHAR(50) NOT NULL CHECK (type IN ('video', 'audio')),
        label VARCHAR(50) NOT NULL,
        order_index INT NOT NULL,
        is_locked BOOLEAN DEFAULT FALSE,
        is_muted BOOLEAN DEFAULT FALSE,
        color VARCHAR(7),
            created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
    );

    CREATE TABLE IF NOT EXISTS clips (
        id BIGSERIAL PRIMARY KEY,
        track_id BIGINT NOT NULL,
        project_id BIGINT NOT NULL,
        asset_id BIGINT NOT NULL,
        track_position_ms BIGINT NOT NULL,
        in_point_ms BIGINT NOT NULL,
        out_point_ms BIGINT NOT NULL,
        duration_ms BIGINT GENERATED ALWAYS AS (out_point_ms - in_point_ms) STORED,
        transform JSONB DEFAULT '{}',
            created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
            updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
            deleted_at TIMESTAMP WITH TIME ZONE
    );

    CREATE TABLE IF NOT EXISTS clip_effects (
        id BIGSERIAL PRIMARY KEY,
        clip_id BIGINT NOT NULL,
        type VARCHAR(100) NOT NULL,
        order_index INT NOT NULL,
        params JSONB DEFAULT '{}',
        enabled BOOLEAN DEFAULT TRUE,
            created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
            updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
    );

    CREATE TABLE IF NOT EXISTS transitions (
        id BIGSERIAL PRIMARY KEY,
        project_id BIGINT NOT NULL,
        from_clip_id BIGINT NOT NULL,
        to_clip_id BIGINT NOT NULL,
        type VARCHAR(100) NOT NULL,
        duration_ms BIGINT NOT NULL,
        params JSONB DEFAULT '{}',
            created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
            updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
    );

    CREATE TABLE IF NOT EXISTS text_overlays (
        id BIGSERIAL PRIMARY KEY,
        project_id BIGINT NOT NULL,
        track_position_ms BIGINT NOT NULL,
        duration_ms BIGINT NOT NULL,
        content TEXT NOT NULL,
        font_family VARCHAR(255) DEFAULT 'Arial',
        font_size INT DEFAULT 16,
        font_color VARCHAR(7) DEFAULT '#FFFFFF',
        position JSONB DEFAULT '{}',
        alignment VARCHAR(50) DEFAULT 'center',
        background_color VARCHAR(7),
        background_opacity FLOAT8 DEFAULT 0,
        animation VARCHAR(50) DEFAULT 'none',
            created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
            updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
    );

    CREATE TABLE IF NOT EXISTS project_versions (
        id BIGSERIAL PRIMARY KEY,
        project_id BIGINT NOT NULL,
        data JSONB DEFAULT '{}',
            created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
    );

    CREATE TABLE IF NOT EXISTS export_jobs (
        id BIGSERIAL PRIMARY KEY,
        project_id BIGINT NOT NULL,
        requested_by BIGINT NOT NULL,
        format VARCHAR(50) NOT NULL CHECK (format IN ('mp4', 'webm')),
        resolution VARCHAR(50) NOT NULL CHECK (resolution IN ('720p', '1080p', '4k')),
        quality VARCHAR(50) NOT NULL CHECK (quality IN ('draft', 'standard', 'high')),
        status VARCHAR(50) DEFAULT 'queued' CHECK (status IN ('queued', 'processing', 'uploading', 'completed', 'failed', 'cancelled')),
        progress_percent FLOAT8 DEFAULT 0,
        output_url TEXT,
        output_file_size BIGINT,
        started_at TIMESTAMP WITH TIME ZONE,
        completed_at TIMESTAMP WITH TIME ZONE,
        expires_at TIMESTAMP WITH TIME ZONE,
        error_message TEXT,
        idempotency_key VARCHAR(255) UNIQUE,
            created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
            updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
    );

    CREATE TABLE IF NOT EXISTS operation_logs (
        id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
        project_id BIGINT NOT NULL,
        user_id BIGINT NOT NULL,
        operation_type VARCHAR(100) NOT NULL,
        payload JSONB DEFAULT '{}',
        created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
        client_seq BIGINT NOT NULL
    );
    "#;

    for stmt in sql.split(';') {
        let s = stmt.trim();
        if s.is_empty() { continue; }
        sqlx::query(s).execute(pool).await?;
    }

    // Load seed data and indexes
    let seed_sql = include_str!("../sql/002_seed_and_indexes.sql");
    for stmt in seed_sql.split(';') {
        let s = stmt.trim();
        if s.is_empty() { continue; }
        match sqlx::query(s).execute(pool).await {
            Ok(_) => {},
            Err(e) => {
                // Some seed statements might fail due to conflicts; log and continue
                tracing::debug!("seed statement result: {}", e);
            }
        }
    }

    // Reset all sequences after seed data is loaded
    let seq_sql = r#"
    SELECT setval('users_id_seq', COALESCE((SELECT MAX(id) FROM users), 0) + 1, false);
    SELECT setval('workspaces_id_seq', COALESCE((SELECT MAX(id) FROM workspaces), 0) + 1, false);
    SELECT setval('workspace_members_id_seq', COALESCE((SELECT MAX(id) FROM workspace_members), 0) + 1, false);
    SELECT setval('invitations_id_seq', COALESCE((SELECT MAX(id) FROM invitations), 0) + 1, false);
    SELECT setval('projects_id_seq', COALESCE((SELECT MAX(id) FROM projects), 0) + 1, false);
    SELECT setval('assets_id_seq', COALESCE((SELECT MAX(id) FROM assets), 0) + 1, false);
    SELECT setval('asset_variants_id_seq', COALESCE((SELECT MAX(id) FROM asset_variants), 0) + 1, false);
    SELECT setval('tracks_id_seq', COALESCE((SELECT MAX(id) FROM tracks), 0) + 1, false);
    SELECT setval('clips_id_seq', COALESCE((SELECT MAX(id) FROM clips), 0) + 1, false);
    SELECT setval('clip_effects_id_seq', COALESCE((SELECT MAX(id) FROM clip_effects), 0) + 1, false);
    SELECT setval('transitions_id_seq', COALESCE((SELECT MAX(id) FROM transitions), 0) + 1, false);
    SELECT setval('text_overlays_id_seq', COALESCE((SELECT MAX(id) FROM text_overlays), 0) + 1, false);
    SELECT setval('project_versions_id_seq', COALESCE((SELECT MAX(id) FROM project_versions), 0) + 1, false);
    SELECT setval('export_jobs_id_seq', COALESCE((SELECT MAX(id) FROM export_jobs), 0) + 1, false);
    "#;

    for stmt in seq_sql.split(';') {
        let s = stmt.trim();
        if s.is_empty() { continue; }
        sqlx::query(s).execute(pool).await?;
    }



    // foreign keys - same logic as before
    async fn add_fk_if_safe(
        pool: &PgPool,
        constraint_name: &str,
        child_table: &str,
        child_col: &str,
        parent_table: &str,
        parent_col: &str,
    ) -> anyhow::Result<()> {
        let exists: (i64,) = sqlx::query_as(
            "SELECT COUNT(1) FROM pg_constraint WHERE conname = $1",
        )
        .bind(constraint_name)
        .fetch_one(pool)
        .await?;

        if exists.0 > 0 { return Ok(()); }

        let check_sql = format!(
            "SELECT COUNT(1) FROM {child} c LEFT JOIN {parent} p ON c.{child_col} = p.{parent_col} WHERE p.{parent_col} IS NULL AND c.{child_col} IS NOT NULL",
            child = child_table,
            parent = parent_table,
            child_col = child_col,
            parent_col = parent_col
        );

        let orphans: (i64,) = sqlx::query_as(&check_sql).fetch_one(pool).await?;
        if orphans.0 > 0 {
            tracing::warn!(constraint = %constraint_name, orphans = orphans.0, "skipping FK - orphaned rows present");
            return Ok(());
        }

        let alter_sql = format!(
            "ALTER TABLE {child} ADD CONSTRAINT {con} FOREIGN KEY ({child_col}) REFERENCES {parent}({parent_col})",
            child = child_table,
            con = constraint_name,
            child_col = child_col,
            parent = parent_table,
            parent_col = parent_col
        );

        sqlx::query(&alter_sql).execute(pool).await?;
        Ok(())
    }

    let fks = vec![
        ("fk_workspaces_owner_id", "workspaces", "owner_id", "users", "id"),
        ("fk_workspace_members_workspace_id", "workspace_members", "workspace_id", "workspaces", "id"),
        ("fk_workspace_members_user_id", "workspace_members", "user_id", "users", "id"),
        ("fk_invitations_workspace_id", "invitations", "workspace_id", "workspaces", "id"),
        ("fk_projects_workspace_id", "projects", "workspace_id", "workspaces", "id"),
        ("fk_projects_created_by", "projects", "created_by", "users", "id"),
        ("fk_assets_project_id", "assets", "project_id", "projects", "id"),
        ("fk_assets_uploaded_by", "assets", "uploaded_by", "users", "id"),
        ("fk_asset_variants_asset_id", "asset_variants", "asset_id", "assets", "id"),
        ("fk_tracks_project_id", "tracks", "project_id", "projects", "id"),
        ("fk_clips_track_id", "clips", "track_id", "tracks", "id"),
        ("fk_clips_project_id", "clips", "project_id", "projects", "id"),
        ("fk_clips_asset_id", "clips", "asset_id", "assets", "id"),
        ("fk_clip_effects_clip_id", "clip_effects", "clip_id", "clips", "id"),
        ("fk_transitions_project_id", "transitions", "project_id", "projects", "id"),
        ("fk_transitions_from_clip_id", "transitions", "from_clip_id", "clips", "id"),
        ("fk_transitions_to_clip_id", "transitions", "to_clip_id", "clips", "id"),
        ("fk_text_overlays_project_id", "text_overlays", "project_id", "projects", "id"),
        ("fk_export_jobs_project_id", "export_jobs", "project_id", "projects", "id"),
        ("fk_export_jobs_requested_by", "export_jobs", "requested_by", "users", "id"),
        ("fk_operation_logs_project_id", "operation_logs", "project_id", "projects", "id"),
        ("fk_operation_logs_user_id", "operation_logs", "user_id", "users", "id"),
    ];

    for (name, child, child_col, parent, parent_col) in fks {
        if let Err(e) = add_fk_if_safe(pool, name, child, child_col, parent, parent_col).await {
            tracing::error!(%name, %e, "failed to add FK");
        }
    }

    Ok(())
}
