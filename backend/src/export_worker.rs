use tokio::process::Command;
use tokio::io::{AsyncBufReadExt, BufReader};
use sqlx::PgPool;
use std::time::Duration;
use crate::models::ExportJob;
use crate::db::queries::ClipExportRow;
use reqwest::Client;
use uuid::Uuid;
use std::path::{PathBuf, Path};
use tokio::io::AsyncWriteExt;
use futures_util::stream::{self, StreamExt};

pub async fn run_export_worker(pool: PgPool) {
    let ffmpeg_path = std::env::var("FFMPEG_PATH").unwrap_or_else(|_| "ffmpeg".into());
    let poll_interval = std::env::var("EXPORT_WORKER_POLL_MS")
        .ok().and_then(|s| s.parse().ok())
        .unwrap_or(1000u64);

    let http_client = Client::new();

    loop {
        match crate::db::queries::claim_next_export_job(&pool).await {
            Ok(Some(job)) => {
                if let Err(e) = process_job(&pool, &ffmpeg_path, job, &http_client).await {
                    tracing::error!(%e, "job failed");
                }
            }
            Ok(None) => tokio::time::sleep(Duration::from_millis(poll_interval)).await,
            Err(e) => {
                tracing::error!(%e, "db error");
                tokio::time::sleep(Duration::from_millis(poll_interval)).await;
            }
        }
    }
}

async fn process_job(
    pool: &PgPool,
    ffmpeg_path: &str,
    job: ExportJob,
    http_client: &Client
) -> anyhow::Result<()> {

    let preset = std::env::var("FFMPEG_PRESET").unwrap_or("medium".into());
    let crf = std::env::var("FFMPEG_CRF").unwrap_or("23".into());

    let out_dir = Path::new("./exports");
    tokio::fs::create_dir_all(out_dir).await?;

    let filename = format!("job-{}.mp4", job.id);
    let out_path = out_dir.join(&filename);

    let scale_filter = match job.resolution.as_str() {
        "480p" => Some("scale=854:480"),
        "720p" => Some("scale=1280:720"),
        "1080p" => Some("scale=1920:1080"),
        _ => None,
    };

    let clips = crate::db::queries::get_project_clips_for_export(pool, job.project_id).await?;
    if clips.is_empty() {
        anyhow::bail!("no clips");
    }

    let total_duration_ms: i64 =
        clips.iter().map(|c| c.out_point_ms - c.in_point_ms).sum();

    let tmp_dir = out_dir.join(format!("job-{}-{}", job.id, Uuid::new_v4()));
    tokio::fs::create_dir_all(&tmp_dir).await?;

    // =========================
    // 🚀 PARALLEL PROCESSING
    // =========================
    let trimmed_files: Vec<PathBuf> = stream::iter(clips.into_iter().enumerate())
        .map(|(idx, clip)| {
            let pool = pool.clone();
            let http_client = http_client.clone();
            let tmp_dir = tmp_dir.clone();
            let ffmpeg_path = ffmpeg_path.to_string();
            let scale_filter = scale_filter.map(|s| s.to_string());

            async move {
                process_single_clip(
                    &pool,
                    &http_client,
                    &tmp_dir,
                    &ffmpeg_path,
                    clip,
                    idx,
                    scale_filter.as_deref(),
                ).await
            }
        })
        .buffer_unordered(4)
        .collect::<Vec<_>>()
        .await
        .into_iter()
        .collect::<Result<Vec<_>, _>>()?;

    // =========================
    // CONCAT
    // =========================
    let list_path = tmp_dir.join("list.txt");
    let mut list_f = tokio::fs::File::create(&list_path).await?;

    for p in &trimmed_files {
        // Use only filename (relative to list.txt's directory) to avoid path doubling
        let filename = p.file_name().unwrap().to_string_lossy();
        let line = format!("file '{}'\n", filename);
        list_f.write_all(line.as_bytes()).await?;
    }

    let mut cmd = Command::new(ffmpeg_path);

    cmd.args(&[
        "-y",
        "-f", "concat",
        "-safe", "0",
        "-i", list_path.to_str().unwrap(),
    ]);

    cmd.args(&[
        "-c:v", "libx264",
        "-preset", &preset,
        "-crf", &crf,
        "-c:a", "aac",
        "-b:a", "128k",
        out_path.to_str().unwrap(),
    ]);

    cmd.stderr(std::process::Stdio::piped());

    let mut child = cmd.spawn()?;

    let mut stderr_output = String::new();

    if let Some(stderr) = child.stderr.take() {
        let mut reader = BufReader::new(stderr).lines();

        while let Some(line) = reader.next_line().await? {
            stderr_output.push_str(&line);

            if let Some(t) = parse_ffmpeg_time(&line) {
                if let Ok(sec) = parse_time_to_seconds(&t) {
                    let total = total_duration_ms as f64 / 1000.0;
                    let percent: f64 = 50.0 + (sec / total * 50.0);
                    crate::db::queries::update_export_progress(pool, job.id, percent.min(99.0)).await.ok();
                }
            }
        }
    }

    let status = child.wait().await?;

    if !status.success() {
        anyhow::bail!("ffmpeg failed\n{}", stderr_output);
    }

    let size = tokio::fs::metadata(&out_path).await?.len() as i64;

    crate::db::queries::complete_export_job(
        pool,
        job.id,
        out_path.to_str().unwrap(),
        size
    ).await?;

    // =========================
    // 🧹 CLEANUP
    // =========================
    tokio::fs::remove_dir_all(&tmp_dir).await.ok();

    Ok(())
}

async fn process_single_clip(
    pool: &PgPool,
    http_client: &Client,
    tmp_dir: &Path,
    ffmpeg_path: &str,
    clip: ClipExportRow,
    idx: usize,
    scale_filter: Option<&str>,
) -> anyhow::Result<PathBuf> {

    let mut url = clip.original_url.clone();

    if url.starts_with("r2://") {
        let base = std::env::var("R2_HTTP_BASE")?;
        url = format!("{}/{}", base, &url[5..]);
    }

    let input_path = tmp_dir.join(format!("clip-{}.mp4", idx));

    let bytes = http_client.get(&url).send().await?.bytes().await?;
    tokio::fs::write(&input_path, bytes).await?;

    let trimmed_path = tmp_dir.join(format!("trimmed-{}.mp4", idx));

    let effects = crate::db::queries::list_clip_effects(pool, clip.id).await.unwrap_or_default();

    let filter = build_filter_chain(&effects, scale_filter);

    let mut cmd = Command::new(ffmpeg_path);

    cmd.args(&[
        "-y",
        "-i", input_path.to_str().unwrap(),
        "-ss", &(clip.in_point_ms as f64 / 1000.0).to_string(),
        "-t", &((clip.out_point_ms - clip.in_point_ms) as f64 / 1000.0).to_string(),
    ]);

    if !filter.is_empty() {
        cmd.args(&["-filter_complex", &filter, "-map", "[v]", "-map", "0:a?"]);
    } else {
        cmd.args(&["-map", "0:v", "-map", "0:a?"]);
    }

    cmd.args(&[
        "-c:v", "libx264",
        "-preset", "veryfast",
        "-crf", "23",
        "-c:a", "aac",
        "-b:a", "128k",
        trimmed_path.to_str().unwrap(),
    ]);

    let status = cmd.spawn()?.wait().await?;

    if !status.success() {
        anyhow::bail!("clip processing failed");
    }

    Ok(trimmed_path)
}

fn build_filter_chain(
    effects: &[crate::models::ClipEffect],
    scale: Option<&str>,
) -> String {

    let mut filters = Vec::new();

    for e in effects {
        if !e.enabled { continue; }

        match e.r#type.as_str() {
            "brightness" => {
                if let Some(v) = e.params.get("value").and_then(|v| v.as_f64()) {
                    filters.push(format!("eq=brightness={}", v));
                }
            }
            "contrast" => {
                if let Some(v) = e.params.get("value").and_then(|v| v.as_f64()) {
                    filters.push(format!("eq=contrast={}", v));
                }
            }
            "blur" => {
                if let Some(v) = e.params.get("radius").and_then(|v| v.as_f64()) {
                    filters.push(format!("boxblur={}", v));
                }
            }
            _ => {}
        }
    }

    if let Some(s) = scale {
        filters.push(s.to_string());
    }

    if filters.is_empty() {
        return String::new();
    }

    format!("[0:v]{}[v]", filters.join(","))
}

fn parse_ffmpeg_time(line: &str) -> Option<String> {
    for token in line.split_whitespace() {
        if token.starts_with("time=") {
            return Some(token[5..].to_string());
        }
    }
    None
}

fn parse_time_to_seconds(s: &str) -> Result<f64, ()> {
    let parts: Vec<&str> = s.split(':').collect();
    if parts.len() == 3 {
        let h: f64 = parts[0].parse().map_err(|_| ())?;
        let m: f64 = parts[1].parse().map_err(|_| ())?;
        let sec: f64 = parts[2].parse().map_err(|_| ())?;
        Ok(h * 3600.0 + m * 60.0 + sec)
    } else if parts.len() == 2 {
        let m: f64 = parts[0].parse().map_err(|_| ())?;
        let sec: f64 = parts[1].parse().map_err(|_| ())?;
        Ok(m * 60.0 + sec)
    } else {
        Err(())
    }
}