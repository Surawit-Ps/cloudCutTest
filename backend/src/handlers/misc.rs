use actix_web::{HttpResponse, Responder};
use serde::Serialize;
use actix_web::web;
use sqlx::PgPool;
use serde_json::json;

#[derive(Serialize)]
struct Health { status: &'static str }

pub async fn health() -> impl Responder {
    HttpResponse::Ok().json(Health { status: "ok" })
}

pub async fn not_implemented() -> impl Responder {
    HttpResponse::NotImplemented().body("not implemented")
}

// Versions
pub async fn list_versions(db: web::Data<PgPool>, path: web::Path<(i64,)>) -> impl Responder {
    let project_id = path.into_inner().0;
    match crate::db::queries::list_project_versions(db.get_ref(), project_id).await {
        Ok(list) => HttpResponse::Ok().json(list),
        Err(e) => { tracing::error!(%e, "list versions"); HttpResponse::InternalServerError().body("db error") }
    }
}

pub async fn create_version(db: web::Data<PgPool>, path: web::Path<(i64,)>, payload: web::Json<serde_json::Value>) -> impl Responder {
    let project_id = path.into_inner().0;
    match crate::db::queries::create_project_version(db.get_ref(), project_id, payload.into_inner()).await {
        Ok(v) => HttpResponse::Created().json(v),
        Err(e) => { tracing::error!(%e, "create version"); HttpResponse::InternalServerError().body("create failed") }
    }
}

// Clip split
#[derive(serde::Deserialize)]
pub struct SplitPayload { pub split_time_ms: i64 }

pub async fn split_clip(db: web::Data<PgPool>, path: web::Path<(i64,i64)>, payload: web::Json<SplitPayload>) -> impl Responder {
    let (project_id, clip_id) = path.into_inner();
    match crate::db::queries::split_clip(db.get_ref(), project_id, clip_id, payload.split_time_ms).await {
        Ok((left, right)) => HttpResponse::Ok().json(json!({"left": left, "right": right})),
        Err(e) => { tracing::error!(%e, "split clip"); HttpResponse::BadRequest().body(format!("split failed: {}", e)) }
    }
}

// Batch update clips
#[derive(serde::Deserialize)]
pub struct BatchUpdate { pub clip_ids: Vec<i64>, pub updates: serde_json::Value }

pub async fn batch_clips(db: web::Data<PgPool>, path: web::Path<(i64,)>, payload: web::Json<BatchUpdate>) -> impl Responder {
    let project_id = path.into_inner().0;
    match crate::db::queries::batch_update_clips(db.get_ref(), project_id, payload.clip_ids.clone(), payload.updates.clone()).await {
        Ok(_) => HttpResponse::Ok().body("updated"),
        Err(e) => { tracing::error!(%e, "batch clips"); HttpResponse::InternalServerError().body("batch failed") }
    }
}

// Clip effects
#[derive(serde::Deserialize)]
pub struct CreateEffect { pub clip_id: i64, pub r#type: String, pub order_index: i32, pub params: serde_json::Value }

pub async fn create_effect(db: web::Data<PgPool>, payload: web::Json<CreateEffect>) -> impl Responder {
    match crate::db::queries::create_clip_effect(db.get_ref(), payload.clip_id, &payload.r#type, payload.order_index, payload.params.clone()).await {
        Ok(e) => HttpResponse::Created().json(e),
        Err(err) => { tracing::error!(err = %err, "create effect"); HttpResponse::InternalServerError().body("create failed") }
    }
}

#[derive(serde::Deserialize)]
pub struct UpdateEffect { pub params: Option<serde_json::Value>, pub enabled: Option<bool> }

pub async fn update_effect(db: web::Data<PgPool>, path: web::Path<(i64,)>, payload: web::Json<UpdateEffect>) -> impl Responder {
    let id = path.into_inner().0;
    match crate::db::queries::update_clip_effect(db.get_ref(), id, payload.params.clone(), payload.enabled).await {
        Ok(e) => HttpResponse::Ok().json(e),
        Err(err) => { tracing::error!(err = %err, "update effect"); HttpResponse::InternalServerError().body("update failed") }
    }
}

pub async fn delete_effect(db: web::Data<PgPool>, path: web::Path<(i64,)>) -> impl Responder {
    let id = path.into_inner().0;
    match crate::db::queries::delete_clip_effect(db.get_ref(), id).await {
        Ok(_) => HttpResponse::Ok().body("deleted"),
        Err(err) => { tracing::error!(err = %err, "delete effect"); HttpResponse::InternalServerError().body("delete failed") }
    }
}

pub async fn list_clip_effects(db: web::Data<PgPool>, path: web::Path<(i64,i64)>) -> impl Responder {
    let (_project_id, clip_id) = path.into_inner();
    match crate::db::queries::list_clip_effects(db.get_ref(), clip_id).await {
        Ok(list) => HttpResponse::Ok().json(list),
        Err(err) => { tracing::error!(err = %err, "list clip effects"); HttpResponse::InternalServerError().body("db error") }
    }
}

#[derive(serde::Deserialize)]
pub struct ReorderPayload { pub effect_ids: Vec<i64> }

pub async fn reorder_effects(db: web::Data<PgPool>, path: web::Path<(i64,)>, payload: web::Json<ReorderPayload>) -> impl Responder {
    let clip_id = path.into_inner().0;
    match crate::db::queries::reorder_clip_effects(db.get_ref(), clip_id, payload.effect_ids.clone()).await {
        Ok(_) => HttpResponse::Ok().body("reordered"),
        Err(err) => { tracing::error!(err = %err, "reorder effects"); HttpResponse::InternalServerError().body("reorder failed") }
    }
}

// Transitions
#[derive(serde::Deserialize)]
pub struct CreateTransitionPayload { pub from_clip_id: i64, pub to_clip_id: i64, pub r#type: String, pub duration_ms: i64, pub params: serde_json::Value }

pub async fn create_transition(db: web::Data<PgPool>, path: web::Path<(i64,)>, payload: web::Json<CreateTransitionPayload>) -> impl Responder {
    let project_id = path.into_inner().0;
    match crate::db::queries::create_transition(db.get_ref(), project_id, payload.from_clip_id, payload.to_clip_id, &payload.r#type, payload.duration_ms, payload.params.clone()).await {
        Ok(t) => HttpResponse::Created().json(t),
        Err(err) => { tracing::error!(err = %err, "create transition"); HttpResponse::InternalServerError().body("create failed") }
    }
}

#[derive(serde::Deserialize)]
pub struct PatchTransitionPayload { pub duration_ms: Option<i64>, pub params: Option<serde_json::Value> }

pub async fn patch_transition(db: web::Data<PgPool>, path: web::Path<(i64, i64)>, payload: web::Json<PatchTransitionPayload>) -> impl Responder {
    let (_project_id, tid) = path.into_inner();
    match crate::db::queries::patch_transition(db.get_ref(), tid, payload.duration_ms, payload.params.clone()).await {
        Ok(t) => HttpResponse::Ok().json(t),
        Err(err) => { tracing::error!(err = %err, "patch transition"); HttpResponse::InternalServerError().body("patch failed") }
    }
}

pub async fn list_transitions(db: web::Data<PgPool>, path: web::Path<(i64,)>) -> impl Responder {
    let project_id = path.into_inner().0;
    match crate::db::queries::list_transitions(db.get_ref(), project_id).await {
        Ok(list) => HttpResponse::Ok().json(list),
        Err(err) => { tracing::error!(err = %err, "list transitions"); HttpResponse::InternalServerError().body("db error") }
    }
}

pub async fn delete_transition(db: web::Data<PgPool>, path: web::Path<(i64,i64)>) -> impl Responder {
    let (_project_id, tid) = path.into_inner();
    match crate::db::queries::delete_transition(db.get_ref(), tid).await {
        Ok(_) => HttpResponse::Ok().body("deleted"),
        Err(err) => { tracing::error!(err = %err, "delete transition"); HttpResponse::InternalServerError().body("delete failed") }
    }
}

// Text overlays
#[derive(serde::Deserialize)]
pub struct CreateTextOverlayPayload { pub track_position_ms: i64, pub duration_ms: i64, pub content: String, pub font_family: String, pub font_size: i32, pub font_color: String, pub position: serde_json::Value, pub alignment: String, pub background_color: Option<String>, pub background_opacity: Option<f64>, pub animation: String }

pub async fn create_text_overlay(db: web::Data<PgPool>, path: web::Path<(i64,)>, payload: web::Json<CreateTextOverlayPayload>) -> impl Responder {
    let project_id = path.into_inner().0;
    match crate::db::queries::create_text_overlay(db.get_ref(), project_id, payload.track_position_ms, payload.duration_ms, &payload.content, &payload.font_family, payload.font_size, &payload.font_color, payload.position.clone(), &payload.alignment, payload.background_color.as_deref(), payload.background_opacity, &payload.animation).await {
        Ok(t) => HttpResponse::Created().json(t),
        Err(err) => { tracing::error!(err = %err, "create text overlay"); HttpResponse::InternalServerError().body("create failed") }
    }
}

pub async fn patch_text_overlay(db: web::Data<PgPool>, path: web::Path<(i64, i64)>, payload: web::Json<serde_json::Value>) -> impl Responder {
    let (_project_id, id) = path.into_inner();
    match crate::db::queries::patch_text_overlay(db.get_ref(), id, payload.into_inner()).await {
        Ok(t) => HttpResponse::Ok().json(t),
        Err(err) => { tracing::error!(err = %err, "patch text overlay"); HttpResponse::InternalServerError().body("patch failed") }
    }
}

pub async fn list_text_overlays(db: web::Data<PgPool>, path: web::Path<(i64,)>) -> impl Responder {
    let project_id = path.into_inner().0;
    match crate::db::queries::list_text_overlays(db.get_ref(), project_id).await {
        Ok(list) => HttpResponse::Ok().json(list),
        Err(err) => { tracing::error!(err = %err, "list text overlays"); HttpResponse::InternalServerError().body("db error") }
    }
}

pub async fn delete_text_overlay(db: web::Data<PgPool>, path: web::Path<(i64,i64)>) -> impl Responder {
    let (_project_id, id) = path.into_inner();
    match crate::db::queries::delete_text_overlay(db.get_ref(), id).await {
        Ok(_) => HttpResponse::Ok().body("deleted"),
        Err(err) => { tracing::error!(err = %err, "delete text overlay"); HttpResponse::InternalServerError().body("delete failed") }
    }
}
