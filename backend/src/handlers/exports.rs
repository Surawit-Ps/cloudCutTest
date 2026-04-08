use actix_web::{web, HttpResponse, Responder};
use sqlx::PgPool;
// Exports

#[derive(serde::Deserialize)]
pub struct CreateExportJob { pub requested_by: i64, pub format: String, pub resolution: String, pub quality: String, pub idempotency_key: Option<String> }

pub async fn create_export_job(db: web::Data<PgPool>, path: web::Path<(i64,)>, payload: web::Json<CreateExportJob>) -> impl Responder {
    let pool = db.get_ref();
    let project_id = path.into_inner().0;
    match crate::db::queries::create_export_job(pool, project_id, payload.requested_by, &payload.format, &payload.resolution, &payload.quality, payload.idempotency_key.as_deref()).await {
        Ok(job) => HttpResponse::Created().json(job),
        Err(e) => { tracing::error!(%e, "create export"); HttpResponse::InternalServerError().body("create failed") }
    }
}

pub async fn list_export_jobs(db: web::Data<PgPool>, path: web::Path<(i64,)>) -> impl Responder {
    let pool = db.get_ref();
    let project_id = path.into_inner().0;
    match crate::db::queries::list_export_jobs(pool, project_id).await {
        Ok(list) => HttpResponse::Ok().json(list),
        Err(e) => { tracing::error!(%e, "list exports"); HttpResponse::InternalServerError().body("db error") }
    }
}

pub async fn get_export_job(db: web::Data<PgPool>, path: web::Path<(i64,)>) -> impl Responder {
    let pool = db.get_ref();
    let id = path.into_inner().0;
    match crate::db::queries::get_export_job(pool, id).await {
        Ok(job) => HttpResponse::Ok().json(job),
        Err(e) => { tracing::error!(%e, "get export"); HttpResponse::NotFound().body("export not found") }
    }
}

pub async fn cancel_export_job(db: web::Data<PgPool>, path: web::Path<(i64,)>) -> impl Responder {
    let pool = db.get_ref();
    let id = path.into_inner().0;
    match crate::db::queries::cancel_export_job(pool, id).await {
        Ok(_) => HttpResponse::Ok().body("cancelled"),
        Err(e) => { tracing::error!(%e, "cancel export"); HttpResponse::InternalServerError().body("cancel failed") }
    }
}
