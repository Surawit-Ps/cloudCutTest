use actix_web::{web, App, HttpServer};
use actix_web::http;
use actix_cors::Cors;
use serde::Serialize;

mod db;
mod models;
mod handlers;
mod export_worker;

use db::init_db;
use sqlx::PgPool;

#[derive(Serialize)]
struct Health { status: &'static str }

#[actix_web::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt().init();

    dotenvy::dotenv().ok();

    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://postgres:0807@localhost:5432/postgres".into());

    tracing::info!(database_url = %database_url, "connecting to database");

    let pool = PgPool::connect(&database_url).await?;

    // initialize tables (idempotent)
    init_db(&pool).await?;

    // clone pool for worker before moving pool into actix Data
    let pool_for_worker = pool.clone();
    let pool_data = web::Data::new(pool);

    // CORS: dev-friendly default, allow a specific frontend origin or default to Vite dev server
    let frontend_origin = std::env::var("FRONTEND_ORIGIN").unwrap_or_else(|_| "http://localhost:5173".into());

    tracing::info!("listening on 127.0.0.1:3000");
    // optionally spawn a background export worker
    if std::env::var("EXPORT_WORKER_ENABLED").unwrap_or_else(|_| "1".into()) != "0" {
        tokio::spawn(async move {
            export_worker::run_export_worker(pool_for_worker).await;
        });
    }

    HttpServer::new(move || {
        // build CORS middleware per-instance so it can capture `frontend_origin`
        let cors = Cors::default()
            .allowed_origin(frontend_origin.as_str())
            .allowed_methods(vec!["GET", "POST", "PUT", "PATCH", "DELETE", "OPTIONS"])
            .allowed_headers(vec![http::header::ACCEPT, http::header::AUTHORIZATION, http::header::CONTENT_TYPE])
            .max_age(3600)
            .supports_credentials();

        App::new()
            .wrap(cors)
            .app_data(pool_data.clone())
            .route("/health", web::get().to(handlers::misc::health))

            // Users
            .route("/users", web::get().to(handlers::users::get_users))

            // Workspaces
            .route("/workspaces", web::post().to(handlers::workspaces::create_workspace))
            .route("/workspaces", web::get().to(handlers::workspaces::list_workspaces))
            .route("/workspaces/{id}", web::get().to(handlers::workspaces::get_workspace))
            .route("/workspaces/{id}/invite", web::post().to(handlers::workspaces::invite_to_workspace))
            .route("/workspaces/{id}/members/{user_id}", web::patch().to(handlers::workspaces::patch_workspace_member))
            .route("/workspaces/{id}/members/{user_id}", web::delete().to(handlers::workspaces::delete_workspace_member))

            // Projects
            .route("/projects", web::post().to(handlers::projects::create_project))
            .route("/projects", web::get().to(handlers::projects::list_projects))
            .route("/projects/{id}", web::get().to(handlers::projects::get_project))
            .route("/projects/{id}", web::patch().to(handlers::projects::patch_project))
            .route("/projects/{id}", web::delete().to(handlers::projects::delete_project))
            .route("/projects/{id}/duplicate", web::post().to(handlers::projects::duplicate_project))
            .route("/projects/{id}/versions", web::get().to(handlers::misc::list_versions))
            .route("/projects/{id}/versions", web::post().to(handlers::misc::create_version))

            // Assets
            .route("/assets/presigned-url", web::post().to(handlers::assets::get_presigned_url))
            .route("/assets/confirm-upload", web::post().to(handlers::assets::confirm_asset_upload))
            .route("/assets", web::get().to(handlers::assets::list_assets))
            .route("/assets/{id}", web::get().to(handlers::assets::get_asset))
            .route("/assets/{id}", web::delete().to(handlers::assets::delete_asset))

            // Tracks
            .route("/projects/{id}/tracks", web::get().to(handlers::tracks_clips::list_tracks))
            .route("/projects/{id}/tracks", web::post().to(handlers::tracks_clips::create_track))
            .route("/projects/{id}/tracks/{track_id}", web::patch().to(handlers::tracks_clips::patch_track))
            .route("/projects/{id}/tracks/{track_id}", web::delete().to(handlers::tracks_clips::delete_track))

            // Clips
            .route("/projects/{id}/clips", web::get().to(handlers::tracks_clips::list_clips))
            .route("/projects/{id}/clips", web::post().to(handlers::tracks_clips::create_clip))
            .route("/projects/{id}/clips/{clip_id}", web::patch().to(handlers::tracks_clips::patch_clip))
            .route("/projects/{id}/clips/{clip_id}", web::delete().to(handlers::tracks_clips::delete_clip))
            .route("/projects/{id}/clips/{clip_id}/split", web::post().to(handlers::misc::split_clip))
            .route("/projects/{id}/clips/batch", web::post().to(handlers::misc::batch_clips))

            // Clip effects
            .route("/projects/{id}/clips/{clip_id}/effects", web::get().to(handlers::misc::list_clip_effects))
            .route("/projects/{id}/clips/{clip_id}/effects", web::post().to(handlers::misc::create_effect))
            .route("/projects/{id}/clips/{clip_id}/effects/{effect_id}", web::patch().to(handlers::misc::update_effect))
            .route("/projects/{id}/clips/{clip_id}/effects/{effect_id}", web::delete().to(handlers::misc::delete_effect))
            .route("/projects/{id}/clips/{clip_id}/effects/reorder", web::patch().to(handlers::misc::reorder_effects))

            // Transitions
            .route("/projects/{id}/transitions", web::get().to(handlers::misc::list_transitions))
            .route("/projects/{id}/transitions", web::post().to(handlers::misc::create_transition))
            .route("/projects/{id}/transitions/{tid}", web::patch().to(handlers::misc::patch_transition))
            .route("/projects/{id}/transitions/{tid}", web::delete().to(handlers::misc::delete_transition))

            // Text overlays
            .route("/projects/{id}/text-overlays", web::get().to(handlers::misc::list_text_overlays))
            .route("/projects/{id}/text-overlays", web::post().to(handlers::misc::create_text_overlay))
            .route("/projects/{id}/text-overlays/{tid}", web::patch().to(handlers::misc::patch_text_overlay))
            .route("/projects/{id}/text-overlays/{tid}", web::delete().to(handlers::misc::delete_text_overlay))

            // Exports
            .route("/projects/{id}/exports", web::post().to(handlers::exports::create_export_job))
            .route("/projects/{id}/exports", web::get().to(handlers::exports::list_export_jobs))
            .route("/exports/{id}", web::get().to(handlers::exports::get_export_job))
            .route("/exports/{id}", web::delete().to(handlers::exports::cancel_export_job))
    })
    .bind(("127.0.0.1", 3000))?
    .run()
    .await?;

    Ok(())
}

