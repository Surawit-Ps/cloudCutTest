use actix_web::{web, HttpResponse, Responder};
use sqlx::PgPool;
// Tracks & Clips

#[derive(serde::Deserialize)]
pub struct CreateTrackBody { pub r#type: String, pub label: String, pub order_index: i32, pub color: Option<String> }

#[derive(serde::Deserialize, serde::Serialize)]
pub struct UpdateTrackBody { pub label: Option<String>, pub order_index: Option<i32>, pub is_locked: Option<bool>, pub is_muted: Option<bool>, pub color: Option<String> }

#[derive(serde::Deserialize)]
pub struct CreateClipBody { pub track_id: i64, pub asset_id: i64, pub track_position_ms: i64, pub in_point_ms: i64, pub out_point_ms: i64 }

#[derive(serde::Deserialize)]
pub struct ListClipsQuery { pub track_id: Option<i64> }

#[derive(serde::Deserialize, serde::Serialize)]
pub struct PatchClipBody { pub track_id: Option<i64>, pub track_position_ms: Option<i64>, pub in_point_ms: Option<i64>, pub out_point_ms: Option<i64>, pub transform: Option<serde_json::Value> }

pub async fn create_track(db: web::Data<PgPool>, path: web::Path<(i64,)>, payload: web::Json<CreateTrackBody>) -> impl Responder {
    let pool = db.get_ref();
    let project_id = path.into_inner().0;
    match crate::db::queries::create_track(pool, project_id, &payload.r#type, &payload.label, payload.order_index, &payload.color).await {
        Ok(t) => HttpResponse::Created().json(t),
        Err(e) => { tracing::error!(%e, "create track"); HttpResponse::InternalServerError().body("create failed") }
    }
}

pub async fn list_tracks(db: web::Data<PgPool>, path: web::Path<(i64,)>) -> impl Responder {
    let project_id = path.into_inner().0;
    match crate::db::queries::list_tracks(db.get_ref(), project_id).await {
        Ok(list) => HttpResponse::Ok().json(list),
        Err(e) => { tracing::error!(%e, "list tracks"); HttpResponse::InternalServerError().body("db error") }
    }
}

pub async fn patch_track(db: web::Data<PgPool>, path: web::Path<(i64,i64)>, payload: web::Json<UpdateTrackBody>) -> impl Responder {
    let (project_id, track_id) = path.into_inner();
    let updates = serde_json::json!(payload.into_inner());
    match crate::db::queries::update_track(db.get_ref(), project_id, track_id, updates).await {
        Ok(t) => HttpResponse::Ok().json(t),
        Err(e) => { tracing::error!(%e, "patch track"); HttpResponse::InternalServerError().body("update failed") }
    }
}

pub async fn delete_track(db: web::Data<PgPool>, path: web::Path<(i64,i64)>) -> impl Responder {
    let (project_id, track_id) = path.into_inner();
    match crate::db::queries::delete_track(db.get_ref(), project_id, track_id).await {
        Ok(_) => HttpResponse::Ok().body("deleted"),
        Err(e) => { tracing::error!(%e, "delete track"); HttpResponse::InternalServerError().body("delete failed") }
    }
}

pub async fn list_clips(db: web::Data<PgPool>, path: web::Path<(i64,)>, q: web::Query<ListClipsQuery>) -> impl Responder {
    let project_id = path.into_inner().0;
    match crate::db::queries::list_clips(db.get_ref(), project_id, q.track_id).await {
        Ok(list) => HttpResponse::Ok().json(list),
        Err(e) => { tracing::error!(%e, "list clips"); HttpResponse::InternalServerError().body("db error") }
    }
}

pub async fn create_clip(db: web::Data<PgPool>, path: web::Path<(i64,)>, payload: web::Json<CreateClipBody>) -> impl Responder {
    let pool = db.get_ref();
    let project_id = path.into_inner().0;
    match crate::db::queries::create_clip(pool, project_id, payload.track_id, payload.asset_id, payload.track_position_ms, payload.in_point_ms, payload.out_point_ms).await {
        Ok(c) => HttpResponse::Created().json(c),
        Err(e) => { tracing::error!(%e, "create clip"); HttpResponse::InternalServerError().body("create failed") }
    }
}

pub async fn patch_clip(db: web::Data<PgPool>, path: web::Path<(i64,i64)>, payload: web::Json<PatchClipBody>) -> impl Responder {
    let (project_id, clip_id) = path.into_inner();
    let updates = serde_json::json!(payload.into_inner());
    match crate::db::queries::update_clip(db.get_ref(), project_id, clip_id, updates).await {
        Ok(c) => HttpResponse::Ok().json(c),
        Err(e) => { tracing::error!(%e, "patch clip"); HttpResponse::InternalServerError().body("update failed") }
    }
}

pub async fn delete_clip(db: web::Data<PgPool>, path: web::Path<(i64,i64)>) -> impl Responder {
    let (project_id, clip_id) = path.into_inner();
    match crate::db::queries::delete_clip(db.get_ref(), project_id, clip_id).await {
        Ok(_) => HttpResponse::Ok().body("deleted"),
        Err(e) => { tracing::error!(%e, "delete clip"); HttpResponse::InternalServerError().body("delete failed") }
    }
}
