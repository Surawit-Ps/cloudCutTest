use crate::models::*;
use sqlx::PgPool;

pub async fn get_users(pool: &PgPool) -> anyhow::Result<Vec<User>> {
    let users = sqlx::query_as::<_, User>(
        "SELECT id, email, name, avatar_url, oauth_provider, created_at FROM users ORDER BY id LIMIT 100",
    )
    .fetch_all(pool)
    .await?;
    Ok(users)
}

pub async fn create_workspace(pool: &PgPool, name: &str, slug: &str, plan: &str, owner_id: i64) -> anyhow::Result<Workspace> {
    let ws = sqlx::query_as::<_, Workspace>(
        "INSERT INTO workspaces (name, slug, plan, owner_id) VALUES ($1, $2, $3, $4) RETURNING id, name, slug, plan, owner_id, created_at",
    )
    .bind(name)
    .bind(slug)
    .bind(plan)
    .bind(owner_id)
    .fetch_one(pool)
    .await?;
    Ok(ws)
}

pub async fn list_workspaces(pool: &PgPool, user_id: Option<i64>) -> anyhow::Result<Vec<Workspace>> {
    if let Some(uid) = user_id {
        let sql = r#"
            SELECT DISTINCT w.id, w.name, w.slug, w.plan, w.owner_id, w.created_at
            FROM workspaces w
            LEFT JOIN workspace_members m ON m.workspace_id = w.id
            WHERE w.owner_id = $1 OR m.user_id = $1
            ORDER BY w.id DESC
            LIMIT 100
        "#;
        let list = sqlx::query_as::<_, Workspace>(sql).bind(uid).fetch_all(pool).await?;
        Ok(list)
    } else {
        let list = sqlx::query_as::<_, Workspace>("SELECT id, name, slug, plan, owner_id, created_at FROM workspaces ORDER BY id DESC LIMIT 100").fetch_all(pool).await?;
        Ok(list)
    }
}

pub async fn get_workspace_with_members(pool: &PgPool, id: i64) -> anyhow::Result<(Workspace, Vec<WorkspaceMember>)> {
    let ws = sqlx::query_as::<_, Workspace>("SELECT id, name, slug, plan, owner_id, created_at FROM workspaces WHERE id = $1").bind(id).fetch_one(pool).await?;
    let members = sqlx::query_as::<_, WorkspaceMember>("SELECT id, workspace_id, user_id, role, created_at FROM workspace_members WHERE workspace_id = $1").bind(id).fetch_all(pool).await?;
    Ok((ws, members))
}

pub async fn invite_to_workspace(pool: &PgPool, workspace_id: i64, email: &str, role: &str, token: &str, expires_at: chrono::DateTime<chrono::Utc>) -> anyhow::Result<Invitation> {
    let inv = sqlx::query_as::<_, Invitation>(
        "INSERT INTO invitations (workspace_id, email, role, status, token, expires_at) VALUES ($1,$2,$3,'pending',$4,$5) RETURNING id, workspace_id, email, role, status, token, expires_at, created_at",
    )
    .bind(workspace_id)
    .bind(email)
    .bind(role)
    .bind(token)
    .bind(expires_at)
    .fetch_one(pool)
    .await?;
    Ok(inv)
}

pub async fn patch_workspace_member(pool: &PgPool, workspace_id: i64, user_id: i64, role: &str) -> anyhow::Result<()> {
    sqlx::query("UPDATE workspace_members SET role = $1 WHERE workspace_id = $2 AND user_id = $3").bind(role).bind(workspace_id).bind(user_id).execute(pool).await?;
    Ok(())
}

pub async fn delete_workspace_member(pool: &PgPool, workspace_id: i64, user_id: i64) -> anyhow::Result<()> {
    sqlx::query("DELETE FROM workspace_members WHERE workspace_id = $1 AND user_id = $2").bind(workspace_id).bind(user_id).execute(pool).await?;
    Ok(())
}

pub async fn create_project(pool: &PgPool, workspace_id: i64, name: &str, description: &Option<String>, settings: serde_json::Value, created_by: i64) -> anyhow::Result<Project> {
    let p = sqlx::query_as::<_, Project>(
        "INSERT INTO projects (workspace_id, name, description, settings, created_by) VALUES ($1,$2,$3,$4,$5) RETURNING id, workspace_id, name, description, settings, created_by, created_at, updated_at, deleted_at",
    )
    .bind(workspace_id)
    .bind(name)
    .bind(description)
    .bind(settings)
    .bind(created_by)
    .fetch_one(pool)
    .await?;
    Ok(p)
}

pub async fn list_projects(pool: &PgPool, workspace_id: Option<i64>) -> anyhow::Result<Vec<Project>> {
    if let Some(wid) = workspace_id {
        let list = sqlx::query_as::<_, Project>("SELECT id, workspace_id, name, description, settings, created_by, created_at, updated_at, deleted_at FROM projects WHERE workspace_id = $1 ORDER BY id DESC LIMIT 100").bind(wid).fetch_all(pool).await?;
        Ok(list)
    } else {
        let list = sqlx::query_as::<_, Project>("SELECT id, workspace_id, name, description, settings, created_by, created_at, updated_at, deleted_at FROM projects ORDER BY id DESC LIMIT 100").fetch_all(pool).await?;
        Ok(list)
    }
}

pub async fn get_project(pool: &PgPool, id: i64) -> anyhow::Result<Project> {
    let proj = sqlx::query_as::<_, Project>("SELECT id, workspace_id, name, description, settings, created_by, created_at, updated_at, deleted_at FROM projects WHERE id = $1").bind(id).fetch_one(pool).await?;
    Ok(proj)
}

pub async fn patch_project_settings(pool: &PgPool, id: i64, settings: &serde_json::Value) -> anyhow::Result<()> {
    sqlx::query("UPDATE projects SET settings = $1, updated_at = NOW() WHERE id = $2").bind(settings).bind(id).execute(pool).await?;
    Ok(())
}

pub async fn patch_project(pool: &PgPool, id: i64, settings: Option<serde_json::Value>, name: Option<String>, description: Option<String>) -> anyhow::Result<Project> {
    if let Some(name) = name {
        sqlx::query("UPDATE projects SET name = $1, updated_at = NOW() WHERE id = $2").bind(name).bind(id).execute(pool).await?;
    }
    if let Some(description) = description {
        sqlx::query("UPDATE projects SET description = $1, updated_at = NOW() WHERE id = $2").bind(description).bind(id).execute(pool).await?;
    }
    if let Some(settings) = settings {
        sqlx::query("UPDATE projects SET settings = $1, updated_at = NOW() WHERE id = $2").bind(settings).bind(id).execute(pool).await?;
    }
    let proj = get_project(pool, id).await?;
    Ok(proj)
}

pub async fn soft_delete_project(pool: &PgPool, id: i64) -> anyhow::Result<()> {
    sqlx::query("UPDATE projects SET deleted_at = NOW() WHERE id = $1").bind(id).execute(pool).await?;
    Ok(())
}

pub async fn duplicate_project(pool: &PgPool, id: i64) -> anyhow::Result<Project> {
    let proj = get_project(pool, id).await?;
    let new_name = format!("{} (copy)", proj.name);
    let newp = sqlx::query_as::<_, Project>("INSERT INTO projects (workspace_id, name, description, settings, created_by) VALUES ($1,$2,$3,$4,$5) RETURNING id, workspace_id, name, description, settings, created_by, created_at, updated_at, deleted_at").bind(proj.workspace_id).bind(&new_name).bind(&proj.description).bind(proj.settings).bind(proj.created_by).fetch_one(pool).await?;
    Ok(newp)
}

pub async fn confirm_asset_upload(pool: &PgPool, project_id: i64, uploaded_by: i64, typ: &str, original_url: &str, metadata: serde_json::Value) -> anyhow::Result<Asset> {
    let a = sqlx::query_as::<_, Asset>("INSERT INTO assets (project_id, uploaded_by, type, original_url, status, metadata) VALUES ($1,$2,$3,$4,'ready',$5) RETURNING id, project_id, uploaded_by, type, original_url, status, metadata, created_at, updated_at").bind(project_id).bind(uploaded_by).bind(typ).bind(original_url).bind(metadata).fetch_one(pool).await?;
    Ok(a)
}

pub async fn list_assets(pool: &PgPool, project_id: Option<i64>) -> anyhow::Result<Vec<Asset>> {
    if let Some(pid) = project_id {
        let list = sqlx::query_as::<_, Asset>("SELECT id, project_id, uploaded_by, type, original_url, status, metadata, created_at, updated_at FROM assets WHERE project_id = $1 ORDER BY id DESC LIMIT 100").bind(pid).fetch_all(pool).await?;
        Ok(list)
    } else {
        let list = sqlx::query_as::<_, Asset>("SELECT id, project_id, uploaded_by, type, original_url, status, metadata, created_at, updated_at FROM assets ORDER BY id DESC LIMIT 100").fetch_all(pool).await?;
        Ok(list)
    }
}

pub async fn get_asset_with_variants(pool: &PgPool, id: i64) -> anyhow::Result<(Asset, Vec<AssetVariant>)> {
    let asset = sqlx::query_as::<_, Asset>("SELECT id, project_id, uploaded_by, type, original_url, status, metadata, created_at, updated_at FROM assets WHERE id = $1").bind(id).fetch_one(pool).await?;
    let variants = sqlx::query_as::<_, AssetVariant>("SELECT id, asset_id, type, url, metadata, created_at FROM asset_variants WHERE asset_id = $1").bind(id).fetch_all(pool).await?;
    Ok((asset, variants))
}

pub async fn delete_asset(pool: &PgPool, id: i64) -> anyhow::Result<()> {
    sqlx::query("UPDATE assets SET status = 'failed' WHERE id = $1").bind(id).execute(pool).await?;
    Ok(())
}

pub async fn create_track(pool: &PgPool, project_id: i64, typ: &str, label: &str, order_index: i32, color: &Option<String>) -> anyhow::Result<Track> {
    let t = sqlx::query_as::<_, Track>("INSERT INTO tracks (project_id, type, label, order_index, color) VALUES ($1,$2,$3,$4,$5) RETURNING id, project_id, type, label, order_index, is_locked, is_muted, color, created_at").bind(project_id).bind(typ).bind(label).bind(order_index).bind(color).fetch_one(pool).await?;
    Ok(t)
}

pub async fn list_tracks(pool: &PgPool, project_id: i64) -> anyhow::Result<Vec<Track>> {
    let list = sqlx::query_as::<_, Track>("SELECT id, project_id, type, label, order_index, is_locked, is_muted, color, created_at FROM tracks WHERE project_id = $1 ORDER BY order_index ASC").bind(project_id).fetch_all(pool).await?;
    Ok(list)
}

pub async fn update_track(pool: &PgPool, project_id: i64, track_id: i64, updates: serde_json::Value) -> anyhow::Result<Track> {
    if let Some(label) = updates.get("label").and_then(|v| v.as_str()) {
        sqlx::query("UPDATE tracks SET label = $1, updated_at = NOW() WHERE id = $2 AND project_id = $3").bind(label).bind(track_id).bind(project_id).execute(pool).await?;
    }
    if let Some(order_index) = updates.get("order_index").and_then(|v| v.as_i64()) {
        sqlx::query("UPDATE tracks SET order_index = $1, updated_at = NOW() WHERE id = $2 AND project_id = $3").bind(order_index as i32).bind(track_id).bind(project_id).execute(pool).await?;
    }
    if let Some(is_locked) = updates.get("is_locked").and_then(|v| v.as_bool()) {
        sqlx::query("UPDATE tracks SET is_locked = $1, updated_at = NOW() WHERE id = $2 AND project_id = $3").bind(is_locked).bind(track_id).bind(project_id).execute(pool).await?;
    }
    if let Some(is_muted) = updates.get("is_muted").and_then(|v| v.as_bool()) {
        sqlx::query("UPDATE tracks SET is_muted = $1, updated_at = NOW() WHERE id = $2 AND project_id = $3").bind(is_muted).bind(track_id).bind(project_id).execute(pool).await?;
    }
    if let Some(color) = updates.get("color").and_then(|v| v.as_str()) {
        sqlx::query("UPDATE tracks SET color = $1, updated_at = NOW() WHERE id = $2 AND project_id = $3").bind(color).bind(track_id).bind(project_id).execute(pool).await?;
    }
    let track = sqlx::query_as::<_, Track>("SELECT id, project_id, type, label, order_index, is_locked, is_muted, color, created_at FROM tracks WHERE id = $1 AND project_id = $2").bind(track_id).bind(project_id).fetch_one(pool).await?;
    Ok(track)
}

pub async fn delete_track(pool: &PgPool, project_id: i64, track_id: i64) -> anyhow::Result<()> {
    sqlx::query("UPDATE clips SET deleted_at = NOW() WHERE track_id = $1").bind(track_id).execute(pool).await?;
    sqlx::query("DELETE FROM tracks WHERE id = $1 AND project_id = $2").bind(track_id).bind(project_id).execute(pool).await?;
    Ok(())
}

pub async fn create_clip(pool: &PgPool, project_id: i64, track_id: i64, asset_id: i64, track_position_ms: i64, in_point_ms: i64, out_point_ms: i64) -> anyhow::Result<Clip> {
    let c = sqlx::query_as::<_, Clip>("INSERT INTO clips (track_id, project_id, asset_id, track_position_ms, in_point_ms, out_point_ms, transform) VALUES ($1,$2,$3,$4,$5,$6,'{}') RETURNING id, track_id, project_id, asset_id, track_position_ms, in_point_ms, out_point_ms, duration_ms, transform, created_at, updated_at, deleted_at").bind(track_id).bind(project_id).bind(asset_id).bind(track_position_ms).bind(in_point_ms).bind(out_point_ms).fetch_one(pool).await?;
    Ok(c)
}

pub async fn list_clips(pool: &PgPool, project_id: i64, track_id: Option<i64>) -> anyhow::Result<Vec<Clip>> {
    if let Some(track_id) = track_id {
        let list = sqlx::query_as::<_, Clip>("SELECT id, track_id, project_id, asset_id, track_position_ms, in_point_ms, out_point_ms, duration_ms, transform, created_at, updated_at, deleted_at FROM clips WHERE project_id = $1 AND track_id = $2 AND deleted_at IS NULL ORDER BY track_position_ms ASC").bind(project_id).bind(track_id).fetch_all(pool).await?;
        Ok(list)
    } else {
        let list = sqlx::query_as::<_, Clip>("SELECT id, track_id, project_id, asset_id, track_position_ms, in_point_ms, out_point_ms, duration_ms, transform, created_at, updated_at, deleted_at FROM clips WHERE project_id = $1 AND deleted_at IS NULL ORDER BY track_position_ms ASC").bind(project_id).fetch_all(pool).await?;
        Ok(list)
    }
}

pub async fn update_clip(pool: &PgPool, project_id: i64, clip_id: i64, updates: serde_json::Value) -> anyhow::Result<Clip> {
    if let Some(track_id) = updates.get("track_id").and_then(|v| v.as_i64()) {
        sqlx::query("UPDATE clips SET track_id = $1, updated_at = NOW() WHERE id = $2 AND project_id = $3").bind(track_id).bind(clip_id).bind(project_id).execute(pool).await?;
    }
    if let Some(track_position_ms) = updates.get("track_position_ms").and_then(|v| v.as_i64()) {
        sqlx::query("UPDATE clips SET track_position_ms = $1, updated_at = NOW() WHERE id = $2 AND project_id = $3").bind(track_position_ms).bind(clip_id).bind(project_id).execute(pool).await?;
    }
    if let Some(in_point_ms) = updates.get("in_point_ms").and_then(|v| v.as_i64()) {
        sqlx::query("UPDATE clips SET in_point_ms = $1, updated_at = NOW() WHERE id = $2 AND project_id = $3").bind(in_point_ms).bind(clip_id).bind(project_id).execute(pool).await?;
    }
    if let Some(out_point_ms) = updates.get("out_point_ms").and_then(|v| v.as_i64()) {
        sqlx::query("UPDATE clips SET out_point_ms = $1, updated_at = NOW() WHERE id = $2 AND project_id = $3").bind(out_point_ms).bind(clip_id).bind(project_id).execute(pool).await?;
    }
    if let Some(transform) = updates.get("transform") {
        sqlx::query("UPDATE clips SET transform = $1::jsonb, updated_at = NOW() WHERE id = $2 AND project_id = $3").bind(transform).bind(clip_id).bind(project_id).execute(pool).await?;
    }
    let clip = sqlx::query_as::<_, Clip>("SELECT id, track_id, project_id, asset_id, track_position_ms, in_point_ms, out_point_ms, duration_ms, transform, created_at, updated_at, deleted_at FROM clips WHERE id = $1 AND project_id = $2").bind(clip_id).bind(project_id).fetch_one(pool).await?;
    Ok(clip)
}

pub async fn delete_clip(pool: &PgPool, project_id: i64, clip_id: i64) -> anyhow::Result<()> {
    sqlx::query("UPDATE clips SET deleted_at = NOW() WHERE id = $1 AND project_id = $2").bind(clip_id).bind(project_id).execute(pool).await?;
    Ok(())
}

pub async fn list_clip_effects(pool: &PgPool, clip_id: i64) -> anyhow::Result<Vec<ClipEffect>> {
    let list = sqlx::query_as::<_, ClipEffect>("SELECT id, clip_id, type, order_index, params, enabled, created_at FROM clip_effects WHERE clip_id = $1 ORDER BY order_index ASC")
        .bind(clip_id)
        .fetch_all(pool)
        .await?;
    Ok(list)
}

pub async fn list_transitions(pool: &PgPool, project_id: i64) -> anyhow::Result<Vec<Transition>> {
    let list = sqlx::query_as::<_, Transition>("SELECT id, project_id, from_clip_id, to_clip_id, type, duration_ms, params, created_at FROM transitions WHERE project_id = $1 ORDER BY id DESC")
        .bind(project_id)
        .fetch_all(pool)
        .await?;
    Ok(list)
}

pub async fn list_text_overlays(pool: &PgPool, project_id: i64) -> anyhow::Result<Vec<TextOverlay>> {
    let list = sqlx::query_as::<_, TextOverlay>("SELECT id, project_id, track_position_ms, duration_ms, content, font_family, font_size, font_color, position, alignment, background_color, background_opacity, animation, created_at FROM text_overlays WHERE project_id = $1 ORDER BY track_position_ms ASC")
        .bind(project_id)
        .fetch_all(pool)
        .await?;
    Ok(list)
}

pub async fn create_export_job(pool: &PgPool, project_id: i64, requested_by: i64, format: &str, resolution: &str, quality: &str, idempotency_key: Option<&str>) -> anyhow::Result<ExportJob> {
    let job = sqlx::query_as::<_, ExportJob>("INSERT INTO export_jobs (project_id, requested_by, format, resolution, quality, status, idempotency_key) VALUES ($1,$2,$3,$4,$5,'queued',$6) RETURNING id, project_id, requested_by, format, resolution, quality, status, progress_percent::double precision AS progress_percent, output_url, output_file_size, started_at, completed_at, expires_at, error_message, idempotency_key, created_at, updated_at").bind(project_id).bind(requested_by).bind(format).bind(resolution).bind(quality).bind(idempotency_key).fetch_one(pool).await?;
    Ok(job)
}

pub async fn list_export_jobs(pool: &PgPool, project_id: i64) -> anyhow::Result<Vec<ExportJob>> {
    let list = sqlx::query_as::<_, ExportJob>("SELECT id, project_id, requested_by, format, resolution, quality, status, progress_percent::double precision AS progress_percent, output_url, output_file_size, started_at, completed_at, expires_at, error_message, idempotency_key, created_at, updated_at FROM export_jobs WHERE project_id = $1 ORDER BY id DESC LIMIT 100").bind(project_id).fetch_all(pool).await?;
    Ok(list)
}

pub async fn get_export_job(pool: &PgPool, id: i64) -> anyhow::Result<ExportJob> {
    let job = sqlx::query_as::<_, ExportJob>("SELECT id, project_id, requested_by, format, resolution, quality, status, progress_percent::double precision AS progress_percent, output_url, output_file_size, started_at, completed_at, expires_at, error_message, idempotency_key, created_at, updated_at FROM export_jobs WHERE id = $1").bind(id).fetch_one(pool).await?;
    Ok(job)
}

pub async fn cancel_export_job(pool: &PgPool, id: i64) -> anyhow::Result<()> {
    sqlx::query("UPDATE export_jobs SET status = 'cancelled' WHERE id = $1").bind(id).execute(pool).await?;
    Ok(())
}

pub async fn claim_next_export_job(pool: &PgPool) -> anyhow::Result<Option<ExportJob>> {
    let q = r#"
    WITH cte AS (
        SELECT id FROM export_jobs WHERE status = 'queued' ORDER BY id FOR UPDATE SKIP LOCKED LIMIT 1
    )
    UPDATE export_jobs
    SET status = 'processing', started_at = NOW(), updated_at = NOW()
    FROM cte
    WHERE export_jobs.id = cte.id
    RETURNING export_jobs.id, project_id, requested_by, format, resolution, quality, status, progress_percent::double precision AS progress_percent, output_url, output_file_size, started_at, completed_at, expires_at, error_message, idempotency_key, created_at, updated_at
    "#;

    let job = sqlx::query_as::<_, ExportJob>(q).fetch_optional(pool).await?;
    Ok(job)
}

pub async fn update_export_progress(pool: &PgPool, id: i64, percent: f64) -> anyhow::Result<()> {
    sqlx::query("UPDATE export_jobs SET progress_percent = $1, updated_at = NOW() WHERE id = $2").bind(percent).bind(id).execute(pool).await?;
    Ok(())
}

pub async fn complete_export_job(pool: &PgPool, id: i64, output_url: &str, output_file_size: i64) -> anyhow::Result<ExportJob> {
    let job = sqlx::query_as::<_, ExportJob>(
        "UPDATE export_jobs SET status = 'completed', output_url = $1, output_file_size = $2, progress_percent = 100, completed_at = NOW(), updated_at = NOW() WHERE id = $3 RETURNING id, project_id, requested_by, format, resolution, quality, status, progress_percent::double precision AS progress_percent, output_url, output_file_size, started_at, completed_at, expires_at, error_message, idempotency_key, created_at, updated_at",
    )
    .bind(output_url)
    .bind(output_file_size)
    .bind(id)
    .fetch_one(pool)
    .await?;
    Ok(job)
}

pub async fn fail_export_job(pool: &PgPool, id: i64, error_message: &str) -> anyhow::Result<()> {
    sqlx::query("UPDATE export_jobs SET status = 'failed', error_message = $1, updated_at = NOW() WHERE id = $2").bind(error_message).bind(id).execute(pool).await?;
    Ok(())
}

#[derive(sqlx::FromRow, Debug)]
pub struct ClipExportRow {
    pub id: i64,
    pub asset_id: i64,
    pub in_point_ms: i64,
    pub out_point_ms: i64,
    pub original_url: String,
}

pub async fn get_project_clips_for_export(pool: &PgPool, project_id: i64) -> anyhow::Result<Vec<ClipExportRow>> {
    let sql = r#"
        SELECT c.id, c.asset_id, c.in_point_ms, c.out_point_ms, a.original_url
        FROM clips c
        JOIN assets a ON c.asset_id = a.id
        WHERE c.project_id = $1
        ORDER BY c.track_position_ms ASC
    "#;

    let rows = sqlx::query_as::<_, ClipExportRow>(sql).bind(project_id).fetch_all(pool).await?;
    Ok(rows)
}

// Versions
#[derive(sqlx::FromRow, Debug, serde::Serialize)]
pub struct ProjectVersionRow {
    pub id: i64,
    pub project_id: i64,
    pub data: serde_json::Value,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

pub async fn list_project_versions(pool: &PgPool, project_id: i64) -> anyhow::Result<Vec<ProjectVersionRow>> {
    let rows = sqlx::query_as::<_, ProjectVersionRow>("SELECT id, project_id, data, created_at FROM project_versions WHERE project_id = $1 ORDER BY id DESC LIMIT 100").bind(project_id).fetch_all(pool).await?;
    Ok(rows)
}

pub async fn create_project_version(pool: &PgPool, project_id: i64, data: serde_json::Value) -> anyhow::Result<ProjectVersionRow> {
    let row = sqlx::query_as::<_, ProjectVersionRow>("INSERT INTO project_versions (project_id, data) VALUES ($1,$2) RETURNING id, project_id, data, created_at").bind(project_id).bind(data).fetch_one(pool).await?;
    Ok(row)
}

// Clips: split and batch update
pub async fn split_clip(pool: &PgPool, project_id: i64, clip_id: i64, split_time_ms: i64) -> anyhow::Result<(Clip, Clip)> {
    // fetch clip
    let clip = sqlx::query_as::<_, Clip>("SELECT id, track_id, project_id, asset_id, track_position_ms, in_point_ms, out_point_ms, duration_ms, transform, created_at, updated_at, deleted_at FROM clips WHERE id = $1 AND project_id = $2").bind(clip_id).bind(project_id).fetch_one(pool).await?;
    if split_time_ms <= clip.in_point_ms || split_time_ms >= clip.out_point_ms {
        anyhow::bail!("split time out of range");
    }
    let transform = clip.transform.clone();
    // left clip: in -> split_time
    let left = sqlx::query_as::<_, Clip>("INSERT INTO clips (track_id, project_id, asset_id, track_position_ms, in_point_ms, out_point_ms, transform) VALUES ($1,$2,$3,$4,$5,$6,$7) RETURNING id, track_id, project_id, asset_id, track_position_ms, in_point_ms, out_point_ms, duration_ms, transform, created_at, updated_at, deleted_at").bind(clip.track_id).bind(clip.project_id).bind(clip.asset_id).bind(clip.track_position_ms).bind(clip.in_point_ms).bind(split_time_ms).bind(transform.clone()).fetch_one(pool).await?;
    // right clip: split_time -> out
    let right_track_pos = clip.track_position_ms + (split_time_ms - clip.in_point_ms);
    let right = sqlx::query_as::<_, Clip>("INSERT INTO clips (track_id, project_id, asset_id, track_position_ms, in_point_ms, out_point_ms, transform) VALUES ($1,$2,$3,$4,$5,$6,$7) RETURNING id, track_id, project_id, asset_id, track_position_ms, in_point_ms, out_point_ms, duration_ms, transform, created_at, updated_at, deleted_at").bind(clip.track_id).bind(clip.project_id).bind(clip.asset_id).bind(right_track_pos).bind(split_time_ms).bind(clip.out_point_ms).bind(transform.clone()).fetch_one(pool).await?;
    // mark original as deleted
    sqlx::query("UPDATE clips SET deleted_at = NOW() WHERE id = $1").bind(clip.id).execute(pool).await?;
    Ok((left, right))
}

pub async fn batch_update_clips(pool: &PgPool, project_id: i64, clip_ids: Vec<i64>, updates: serde_json::Value) -> anyhow::Result<()> {
    // support updating track_position_ms, in_point_ms, out_point_ms, transform
    for id in clip_ids {
        if let Some(tp) = updates.get("track_position_ms") {
            let tpv = tp.as_i64().unwrap_or(0);
            sqlx::query("UPDATE clips SET track_position_ms = $1, updated_at = NOW() WHERE id = $2 AND project_id = $3").bind(tpv).bind(id).bind(project_id).execute(pool).await?;
        }
        if let Some(inp) = updates.get("in_point_ms") {
            let v = inp.as_i64().unwrap_or(0);
            sqlx::query("UPDATE clips SET in_point_ms = $1, updated_at = NOW() WHERE id = $2 AND project_id = $3").bind(v).bind(id).bind(project_id).execute(pool).await?;
        }
        if let Some(outp) = updates.get("out_point_ms") {
            let v = outp.as_i64().unwrap_or(0);
            sqlx::query("UPDATE clips SET out_point_ms = $1, updated_at = NOW() WHERE id = $2 AND project_id = $3").bind(v).bind(id).bind(project_id).execute(pool).await?;
        }
        if let Some(transform) = updates.get("transform") {
            sqlx::query("UPDATE clips SET transform = $1::jsonb, updated_at = NOW() WHERE id = $2 AND project_id = $3").bind(transform).bind(id).bind(project_id).execute(pool).await?;
        }
    }
    Ok(())
}

// Clip effects CRUD
pub async fn create_clip_effect(pool: &PgPool, clip_id: i64, r#type: &str, order_index: i32, params: serde_json::Value) -> anyhow::Result<ClipEffect> {
    let row = sqlx::query_as::<_, ClipEffect>("INSERT INTO clip_effects (clip_id, type, order_index, params, enabled) VALUES ($1,$2,$3,$4, TRUE) RETURNING id, clip_id, type, order_index, params, enabled, created_at").bind(clip_id).bind(r#type).bind(order_index).bind(params).fetch_one(pool).await?;
    Ok(row)
}

pub async fn update_clip_effect(pool: &PgPool, id: i64, params: Option<serde_json::Value>, enabled: Option<bool>) -> anyhow::Result<ClipEffect> {
    if let Some(p) = params {
        sqlx::query("UPDATE clip_effects SET params = $1, updated_at = NOW() WHERE id = $2").bind(p).bind(id).execute(pool).await?;
    }
    if let Some(e) = enabled {
        sqlx::query("UPDATE clip_effects SET enabled = $1, updated_at = NOW() WHERE id = $2").bind(e).bind(id).execute(pool).await?;
    }
    let row = sqlx::query_as::<_, ClipEffect>("SELECT id, clip_id, type, order_index, params, enabled, created_at FROM clip_effects WHERE id = $1").bind(id).fetch_one(pool).await?;
    Ok(row)
}

pub async fn delete_clip_effect(pool: &PgPool, id: i64) -> anyhow::Result<()> {
    sqlx::query("DELETE FROM clip_effects WHERE id = $1").bind(id).execute(pool).await?;
    Ok(())
}

pub async fn reorder_clip_effects(pool: &PgPool, clip_id: i64, ordered_ids: Vec<i64>) -> anyhow::Result<()> {
    for (idx, eid) in ordered_ids.into_iter().enumerate() {
        sqlx::query("UPDATE clip_effects SET order_index = $1 WHERE id = $2 AND clip_id = $3").bind(idx as i32).bind(eid).bind(clip_id).execute(pool).await?;
    }
    Ok(())
}

// Transitions
pub async fn create_transition(pool: &PgPool, project_id: i64, from_clip_id: i64, to_clip_id: i64, r#type: &str, duration_ms: i64, params: serde_json::Value) -> anyhow::Result<Transition> {
    let row = sqlx::query_as::<_, Transition>("INSERT INTO transitions (project_id, from_clip_id, to_clip_id, type, duration_ms, params) VALUES ($1,$2,$3,$4,$5,$6) RETURNING id, project_id, from_clip_id, to_clip_id, type, duration_ms, params, created_at").bind(project_id).bind(from_clip_id).bind(to_clip_id).bind(r#type).bind(duration_ms).bind(params).fetch_one(pool).await?;
    Ok(row)
}

pub async fn patch_transition(pool: &PgPool, id: i64, duration_ms: Option<i64>, params: Option<serde_json::Value>) -> anyhow::Result<Transition> {
    if let Some(d) = duration_ms {
        sqlx::query("UPDATE transitions SET duration_ms = $1, updated_at = NOW() WHERE id = $2").bind(d).bind(id).execute(pool).await?;
    }
    if let Some(p) = params {
        sqlx::query("UPDATE transitions SET params = $1, updated_at = NOW() WHERE id = $2").bind(p).bind(id).execute(pool).await?;
    }
    let row = sqlx::query_as::<_, Transition>("SELECT id, project_id, from_clip_id, to_clip_id, type, duration_ms, params, created_at FROM transitions WHERE id = $1").bind(id).fetch_one(pool).await?;
    Ok(row)
}

pub async fn delete_transition(pool: &PgPool, id: i64) -> anyhow::Result<()> {
    sqlx::query("DELETE FROM transitions WHERE id = $1").bind(id).execute(pool).await?;
    Ok(())
}

// Text overlays
pub async fn create_text_overlay(pool: &PgPool, project_id: i64, track_position_ms: i64, duration_ms: i64, content: &str, font_family: &str, font_size: i32, font_color: &str, position: serde_json::Value, alignment: &str, background_color: Option<&str>, background_opacity: Option<f64>, animation: &str) -> anyhow::Result<TextOverlay> {
    let row = sqlx::query_as::<_, TextOverlay>("INSERT INTO text_overlays (project_id, track_position_ms, duration_ms, content, font_family, font_size, font_color, position, alignment, background_color, background_opacity, animation) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12) RETURNING id, project_id, track_position_ms, duration_ms, content, font_family, font_size, font_color, position, alignment, background_color, background_opacity, animation, created_at").bind(project_id).bind(track_position_ms).bind(duration_ms).bind(content).bind(font_family).bind(font_size).bind(font_color).bind(position).bind(alignment).bind(background_color).bind(background_opacity).bind(animation).fetch_one(pool).await?;
    Ok(row)
}

pub async fn patch_text_overlay(pool: &PgPool, id: i64, updates: serde_json::Value) -> anyhow::Result<TextOverlay> {
    if let Some(tp) = updates.get("track_position_ms") { let v = tp.as_i64().unwrap_or(0); sqlx::query("UPDATE text_overlays SET track_position_ms = $1, updated_at = NOW() WHERE id = $2").bind(v).bind(id).execute(pool).await?; }
    if let Some(d) = updates.get("duration_ms") { let v = d.as_i64().unwrap_or(0); sqlx::query("UPDATE text_overlays SET duration_ms = $1, updated_at = NOW() WHERE id = $2").bind(v).bind(id).execute(pool).await?; }
    if let Some(content) = updates.get("content") { sqlx::query("UPDATE text_overlays SET content = $1, updated_at = NOW() WHERE id = $2").bind(content).bind(id).execute(pool).await?; }
    if let Some(pos) = updates.get("position") { sqlx::query("UPDATE text_overlays SET position = $1::jsonb, updated_at = NOW() WHERE id = $2").bind(pos).bind(id).execute(pool).await?; }
    let row = sqlx::query_as::<_, TextOverlay>("SELECT id, project_id, track_position_ms, duration_ms, content, font_family, font_size, font_color, position, alignment, background_color, background_opacity, animation, created_at FROM text_overlays WHERE id = $1").bind(id).fetch_one(pool).await?;
    Ok(row)
}

pub async fn delete_text_overlay(pool: &PgPool, id: i64) -> anyhow::Result<()> {
    sqlx::query("DELETE FROM text_overlays WHERE id = $1").bind(id).execute(pool).await?;
    Ok(())
}
