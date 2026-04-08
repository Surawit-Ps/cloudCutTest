use actix_web::{web, HttpResponse, Responder};
use sqlx::PgPool;
use crate::models::*;
use serde::Deserialize;

#[derive(Deserialize)]
pub struct CreateWorkspace {
    pub name: String,
    pub slug: Option<String>,
    pub plan: Option<String>,
    pub owner_id: i64,
}

pub async fn create_workspace(db: web::Data<PgPool>, payload: web::Json<CreateWorkspace>) -> impl Responder {
    let pool = db.get_ref();
    let slug = payload.slug.clone().unwrap_or_else(|| payload.name.to_lowercase().replace(' ', "-"));
    let plan = payload.plan.clone().unwrap_or_else(|| "free".to_string());
    match crate::db::queries::create_workspace(pool, &payload.name, &slug, &plan, payload.owner_id).await {
        Ok(ws) => HttpResponse::Created().json(ws),
        Err(e) => { tracing::error!(%e, "create workspace failed"); HttpResponse::InternalServerError().body("create workspace failed") }
    }
}

#[derive(Deserialize)]
pub struct ListWorkspacesQuery { pub user_id: Option<i64> }

pub async fn list_workspaces(db: web::Data<PgPool>, q: web::Query<ListWorkspacesQuery>) -> impl Responder {
    let pool = db.get_ref();
    match crate::db::queries::list_workspaces(pool, q.user_id).await {
        Ok(list) => HttpResponse::Ok().json(list),
        Err(e) => { tracing::error!(%e, "list workspaces failed"); HttpResponse::InternalServerError().body("db error") }
    }
}

pub async fn get_workspace(db: web::Data<PgPool>, path: web::Path<(i64,)>) -> impl Responder {
    let pool = db.get_ref();
    let id = path.into_inner().0;
    match crate::db::queries::get_workspace_with_members(pool, id).await {
        Ok((ws, members)) => { #[derive(serde::Serialize)] struct Resp { workspace: Workspace, members: Vec<WorkspaceMember> } ; HttpResponse::Ok().json(Resp { workspace: ws, members }) }
        Err(e) => { tracing::error!(%e, "get workspace failed"); HttpResponse::NotFound().body("workspace not found") }
    }
}

#[derive(Deserialize)]
pub struct CreateInvitation { pub email: String, pub role: String, pub expires_at: Option<String> }

pub async fn invite_to_workspace(db: web::Data<PgPool>, path: web::Path<(i64,)>, payload: web::Json<CreateInvitation>) -> impl Responder {
    let pool = db.get_ref();
    let workspace_id = path.into_inner().0;
    let token = uuid::Uuid::new_v4().to_string();
    let expires = payload.expires_at.as_deref().and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok()).map(|dt| dt.with_timezone(&chrono::Utc)).unwrap_or_else(|| chrono::Utc::now() + chrono::Duration::days(7));
    match crate::db::queries::invite_to_workspace(pool, workspace_id, &payload.email, &payload.role, &token, expires).await {
        Ok(inv) => HttpResponse::Created().json(inv),
        Err(e) => { tracing::error!(%e, "invite failed"); HttpResponse::InternalServerError().body("invite failed") }
    }
}

#[derive(Deserialize)]
pub struct PatchMember { pub role: String }

pub async fn patch_workspace_member(db: web::Data<PgPool>, path: web::Path<(i64,i64)>, payload: web::Json<PatchMember>) -> impl Responder {
    let pool = db.get_ref();
    let (workspace_id, user_id) = path.into_inner();
    match crate::db::queries::patch_workspace_member(pool, workspace_id, user_id, &payload.role).await {
        Ok(_) => HttpResponse::Ok().body("ok"),
        Err(e) => { tracing::error!(%e, "update member"); HttpResponse::InternalServerError().body("update failed") }
    }
}

pub async fn delete_workspace_member(db: web::Data<PgPool>, path: web::Path<(i64,i64)>) -> impl Responder {
    let pool = db.get_ref();
    let (workspace_id, user_id) = path.into_inner();
    match crate::db::queries::delete_workspace_member(pool, workspace_id, user_id).await {
        Ok(_) => HttpResponse::Ok().body("deleted"),
        Err(e) => { tracing::error!(%e, "delete member"); HttpResponse::InternalServerError().body("delete failed") }
    }
}
