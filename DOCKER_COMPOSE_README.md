# RustRE Docker Compose Setup

This docker-compose configuration runs the complete RustRE application stack with PostgreSQL database, Rust backend, and React frontend.

## Services

- **PostgreSQL** (postgres:16-alpine)
  - Port: 5432
  - Username: postgres
  - Password: 0807
  - Database: postgres
  - Initialized with SQL scripts from `backend/sql/`

- **Backend** (Rust/Actix-web)
  - Port: 3000
  - Depends on: PostgreSQL
  - Includes: FFmpeg for video processing

- **Frontend** (React/Vite)
  - Port: 5173
  - Depends on: Backend
  - Served via `serve`

## Prerequisites

- Docker & Docker Compose
- Rust toolchain (for local building)
- Node.js (for local development)

## Quick Start

```bash
# Build and start all services
docker-compose up --build

# Start in background
docker-compose up -d --build

# View logs
docker-compose logs -f

# Stop all services
docker-compose down

# Remove volumes (database data)
docker-compose down -v
```

## Environment Variables

Backend environment variables are set in `docker-compose.yml`:
- `DATABASE_URL`: PostgreSQL connection string
- `PORT`: Backend port (3000)
- `EXPORT_WORKER_ENABLED`: Enable export processing (1)
- `EXPORT_WORKER_POLL_MS`: Poll interval for export jobs (1000ms)

## Health Checks

PostgreSQL includes a health check. The backend and frontend services wait for PostgreSQL to be healthy before starting.

## Development

For local development without Docker:

**Backend:**
```bash
cd backend
cargo build
cargo run
```

**Frontend:**
```bash
cd frontend/cloudcut
npm install
npm run dev
```

## Troubleshooting

**Port conflicts:**
```bash
# Change ports in docker-compose.yml before running
# Example: change 5173:5173 to 5174:5173
```

**Database connection issues:**
```bash
# Check PostgreSQL logs
docker-compose logs postgres

# Verify connection
docker-compose exec postgres psql -U postgres -d postgres -c "SELECT 1;"
```

**Rebuild services:**
```bash
docker-compose down
docker-compose up --build --no-cache
```

## Architecture

```
Internet
    |
    ├─→ Frontend (5173)
    |      └─→ Backend (3000)
    |           └─→ PostgreSQL (5432)
```
