use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use sqlx::FromRow;

#[derive(Debug, Serialize, FromRow)]
pub struct User {
    pub id: i64,
    pub email: String,
    pub name: String,
    pub avatar_url: Option<String>,
    pub oauth_provider: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct Workspace {
    pub id: i64,
    pub name: String,
    pub slug: String,
    pub plan: String,
    pub owner_id: i64,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct WorkspaceMember {
    pub id: i64,
    pub workspace_id: i64,
    pub user_id: i64,
    pub role: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct Invitation {
    pub id: i64,
    pub workspace_id: i64,
    pub email: String,
    pub role: String,
    pub status: String,
    pub token: String,
    pub expires_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct Project {
    pub id: i64,
    pub workspace_id: i64,
    pub name: String,
    pub description: Option<String>,
    pub settings: serde_json::Value,
    pub created_by: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: Option<DateTime<Utc>>,
    pub deleted_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct Asset {
    pub id: i64,
    pub project_id: i64,
    pub uploaded_by: i64,
    pub r#type: String,
    pub original_url: String,
    pub status: String,
    pub metadata: serde_json::Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct AssetVariant {
    pub id: i64,
    pub asset_id: i64,
    pub r#type: String,
    pub url: String,
    pub metadata: serde_json::Value,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct Track {
    pub id: i64,
    pub project_id: i64,
    pub r#type: String,
    pub label: String,
    pub order_index: i32,
    pub is_locked: bool,
    pub is_muted: bool,
    pub color: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct Clip {
    pub id: i64,
    pub track_id: i64,
    pub project_id: i64,
    pub asset_id: i64,
    pub track_position_ms: i64,
    pub in_point_ms: i64,
    pub out_point_ms: i64,
    pub duration_ms: i64,
    pub transform: serde_json::Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: Option<DateTime<Utc>>,
    pub deleted_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct ClipEffect {
    pub id: i64,
    pub clip_id: i64,
    pub r#type: String,
    pub order_index: i32,
    pub params: serde_json::Value,
    pub enabled: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct Transition {
    pub id: i64,
    pub project_id: i64,
    pub from_clip_id: i64,
    pub to_clip_id: i64,
    pub r#type: String,
    pub duration_ms: i64,
    pub params: serde_json::Value,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct TextOverlay {
    pub id: i64,
    pub project_id: i64,
    pub track_position_ms: i64,
    pub duration_ms: i64,
    pub content: String,
    pub font_family: String,
    pub font_size: i32,
    pub font_color: String,
    pub position: serde_json::Value,
    pub alignment: String,
    pub background_color: Option<String>,
    pub background_opacity: Option<f64>,
    pub animation: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct ProjectVersion {
    pub id: i64,
    pub project_id: i64,
    pub data: serde_json::Value,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct ExportJob {
    pub id: i64,
    pub project_id: i64,
    pub requested_by: i64,
    pub format: String,
    pub resolution: String,
    pub quality: String,
    pub status: String,
    pub progress_percent: f64,
    pub output_url: Option<String>,
    pub output_file_size: Option<i64>,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub expires_at: Option<DateTime<Utc>>,
    pub error_message: Option<String>,
    pub idempotency_key: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: Option<DateTime<Utc>>,
}

// Input DTOs
#[derive(Debug, Deserialize)]
pub struct CreateWorkspace {
    pub name: String,
    pub slug: Option<String>,
    pub plan: Option<String>,
    pub owner_id: i64,
}

#[derive(Debug, Deserialize)]
pub struct CreateProject {
    pub workspace_id: i64,
    pub name: String,
    pub description: Option<String>,
    pub settings: Option<serde_json::Value>,
    pub created_by: i64,
}

#[derive(Debug, Deserialize)]
pub struct CreateAssetConfirm {
    pub project_id: i64,
    pub uploaded_by: i64,
    pub r#type: String,
    pub original_url: String,
    pub metadata: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
pub struct CreateExportJob {
    pub requested_by: i64,
    pub format: String,
    pub resolution: String,
    pub quality: String,
    pub idempotency_key: Option<String>,
}
