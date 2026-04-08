use actix_web::{web, HttpResponse, Responder};
use sqlx::PgPool;
use crate::models::*;

#[derive(serde::Deserialize)]
pub struct PresignRequest { pub project_id: i64, pub filename: String }

pub async fn get_presigned_url(_db: web::Data<PgPool>, payload: web::Json<PresignRequest>) -> impl Responder {
    #[derive(serde::Serialize)] struct Resp { url: String, upload_key: String }
    let upload_key = format!("projects/{}/{}", payload.project_id, payload.filename);
    let url = format!("https://example.local/upload/{}", upload_key);
    HttpResponse::Ok().json(Resp { url, upload_key })
}

#[derive(serde::Deserialize)]
pub struct CreateAssetConfirm { pub project_id: i64, pub uploaded_by: i64, pub r#type: String, pub original_url: String, pub metadata: Option<serde_json::Value> }

pub async fn confirm_asset_upload(db: web::Data<PgPool>, payload: web::Json<CreateAssetConfirm>) -> impl Responder {
    let pool = db.get_ref();
    let metadata = payload.metadata.clone().unwrap_or_else(|| serde_json::json!({}));
    match crate::db::queries::confirm_asset_upload(pool, payload.project_id, payload.uploaded_by, &payload.r#type, &payload.original_url, metadata).await {
        Ok(a) => HttpResponse::Created().json(a),
        Err(e) => { tracing::error!(%e, "confirm asset"); HttpResponse::InternalServerError().body("confirm failed") }
    }
}

#[derive(serde::Deserialize)]
pub struct ListAssetsQuery { #[serde(rename = "project_id")] pub project_id: Option<i64> }

pub async fn list_assets(db: web::Data<PgPool>, q: web::Query<ListAssetsQuery>) -> impl Responder {
    let pool = db.get_ref();
    match crate::db::queries::list_assets(pool, q.project_id).await {
        Ok(list) => HttpResponse::Ok().json(list),
        Err(e) => { tracing::error!(%e, "list assets"); HttpResponse::InternalServerError().body("db error") }
    }
}

pub async fn get_asset(db: web::Data<PgPool>, path: web::Path<(i64,)>) -> impl Responder {
    let pool = db.get_ref();
    let id = path.into_inner().0;
    match crate::db::queries::get_asset_with_variants(pool, id).await {
        Ok((asset, variants)) => { #[derive(serde::Serialize)] struct Resp { asset: Asset, variants: Vec<AssetVariant> } ; HttpResponse::Ok().json(Resp { asset, variants }) }
        Err(e) => { tracing::error!(%e, "get asset"); HttpResponse::NotFound().body("asset not found") }
    }
}

pub async fn delete_asset(db: web::Data<PgPool>, path: web::Path<(i64,)>) -> impl Responder {
    let pool = db.get_ref();
    let id = path.into_inner().0;
    match crate::db::queries::delete_asset(pool, id).await {
        Ok(_) => HttpResponse::Ok().body("deleted"),
        Err(e) => { tracing::error!(%e, "delete asset"); HttpResponse::InternalServerError().body("delete failed") }
    }
}
