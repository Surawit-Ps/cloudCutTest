use actix_web::{web, HttpResponse, Responder};
use sqlx::PgPool;
// Projects CRUD

#[derive(serde::Deserialize)]
pub struct CreateProject { pub workspace_id: i64, pub name: String, pub description: Option<String>, pub settings: Option<serde_json::Value>, pub created_by: i64 }

pub async fn create_project(db: web::Data<PgPool>, payload: web::Json<CreateProject>) -> impl Responder {
    let pool = db.get_ref();
    let settings = payload.settings.clone().unwrap_or_else(|| serde_json::json!({}));
    match crate::db::queries::create_project(pool, payload.workspace_id, &payload.name, &payload.description, settings, payload.created_by).await {
        Ok(p) => HttpResponse::Created().json(p),
        Err(e) => { tracing::error!(%e, "create project"); HttpResponse::InternalServerError().body("create project failed") }
    }
}

#[derive(serde::Deserialize)]
pub struct ListProjectsQuery { #[serde(rename = "workspace_id")] pub workspace_id: Option<i64> }

pub async fn list_projects(db: web::Data<PgPool>, q: web::Query<ListProjectsQuery>) -> impl Responder {
    let pool = db.get_ref();
    match crate::db::queries::list_projects(pool, q.workspace_id).await {
        Ok(list) => HttpResponse::Ok().json(list),
        Err(e) => { tracing::error!(%e, "list projects"); HttpResponse::InternalServerError().body("db error") }
    }
}

pub async fn get_project(db: web::Data<PgPool>, path: web::Path<(i64,)>) -> impl Responder {
    let pool = db.get_ref();
    let id = path.into_inner().0;
    match crate::db::queries::get_project(pool, id).await {
        Ok(proj) => HttpResponse::Ok().json(proj),
        Err(e) => { tracing::error!(%e, "get project"); HttpResponse::NotFound().body("project not found") }
    }
}

#[derive(serde::Deserialize)]
pub struct PatchProjectBody { pub settings: Option<serde_json::Value>, pub name: Option<String>, pub description: Option<String> }

pub async fn patch_project(db: web::Data<PgPool>, path: web::Path<(i64,)>, payload: web::Json<PatchProjectBody>) -> impl Responder {
    let pool = db.get_ref();
    let id = path.into_inner().0;
    if payload.settings.is_some() || payload.name.is_some() || payload.description.is_some() {
        match crate::db::queries::patch_project(pool, id, payload.settings.clone(), payload.name.clone(), payload.description.clone()).await {
            Ok(proj) => return HttpResponse::Ok().json(proj),
            Err(e) => { tracing::error!(%e, "patch project"); return HttpResponse::InternalServerError().body("update failed") }
        }
    }
    HttpResponse::BadRequest().body("no updatable fields provided")
}

pub async fn delete_project(db: web::Data<PgPool>, path: web::Path<(i64,)>) -> impl Responder {
    let pool = db.get_ref();
    let id = path.into_inner().0;
    match crate::db::queries::soft_delete_project(pool, id).await {
        Ok(_) => HttpResponse::Ok().body("deleted"),
        Err(e) => { tracing::error!(%e, "delete project"); HttpResponse::InternalServerError().body("delete failed") }
    }
}

pub async fn duplicate_project(db: web::Data<PgPool>, path: web::Path<(i64,)>) -> impl Responder {
    let pool = db.get_ref();
    let id = path.into_inner().0;
    match crate::db::queries::duplicate_project(pool, id).await {
        Ok(newp) => HttpResponse::Created().json(newp),
        Err(e) => { tracing::error!(%e, "duplicate project"); HttpResponse::InternalServerError().body("duplicate failed") }
    }
}
