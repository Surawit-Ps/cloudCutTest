use actix_web::{web, HttpResponse, Responder};
use sqlx::PgPool;

pub async fn get_users(db: web::Data<PgPool>) -> impl Responder {
    let pool = db.get_ref();
    match crate::db::queries::get_users(pool).await {
        Ok(users) => HttpResponse::Ok().json(users),
        Err(e) => { tracing::error!(%e, "db error"); HttpResponse::InternalServerError().body("db error") }
    }
}
