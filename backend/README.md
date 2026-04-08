# rustRe backend

Minimal Rust backend scaffold using `axum` and `sqlx` (Postgres).

Prerequisites:
- Rust toolchain (1.70+)
- A Postgres instance listening on port 5432
 - FFmpeg installed on the host (for exports)

Quick start:

1. Copy `.env.example` to `.env` and update `DATABASE_URL`.

```bash
cp .env.example .env
```

2. Run the server:

```bash
cargo run --bin rustre_backend
```

By default the app listens on `127.0.0.1:3000` and will run `CREATE TABLE IF NOT EXISTS ...` to initialize the schema.

Endpoints:
- `GET /health` → health check
- `GET /users` → list users (first 100)

Export worker / FFmpeg
----------------------

This project includes a simple background export worker that claims rows from the `export_jobs` table and runs `ffmpeg` to produce output files. The worker is optional and controlled by the `EXPORT_WORKER_ENABLED` environment variable (enabled by default).

Environment variables (see `.env.example`):
- `FFMPEG_PATH` — path to the `ffmpeg` binary (default: `ffmpeg`)
- `EXPORT_WORKER_ENABLED` — `1` to enable the background worker, `0` to disable
- `EXPORT_WORKER_POLL_MS` — poll interval in milliseconds when no jobs are queued

Notes:
- The current export worker implementation is a demo placeholder: it demonstrates claiming a job, spawning `ffmpeg`, parsing stderr for progress, and updating `export_jobs`. In a production system you should:
	- Assemble input media (concatenate clips) before invoking `ffmpeg` or provide the correct input arguments.
	- Run FFmpeg in a sandbox/container and enforce CPU/memory/time limits.
	- Upload final outputs to durable object storage (S3/R2) and save the public URL in `export_jobs.output_url`.
	- Harden input validation to avoid command injection.

