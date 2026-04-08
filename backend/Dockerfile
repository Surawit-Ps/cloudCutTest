FROM rustlang/rust:nightly-alpine as builder

# Install dependencies
RUN apk add --no-cache \
    musl-dev \
    postgresql-client \
    ffmpeg \
    pkgconfig \
    openssl-dev \
    openssl-libs-static

WORKDIR /app

# Enable static linking for OpenSSL
ENV OPENSSL_STATIC=1
ENV OPENSSL_DIR=/usr

# Copy manifests with lock file
COPY Cargo.toml Cargo.lock ./

# Copy source code
COPY src src
COPY sql sql

# Build the application
RUN cargo build --release && \
    ls -la /app/target/release/ | grep -E "^-.*rustre" || echo "No rustre binary found"

# Runtime image
FROM alpine:3.18

# Install runtime dependencies
RUN apk add --no-cache \
    ca-certificates \
    postgresql-client \
    ffmpeg \
    libssl3 \
    libcrypto3

WORKDIR /app

# Copy binary from builder
COPY --from=builder /app/target/release/rustre_backend /app/rustre_backend

# Copy SQL files
COPY --from=builder /app/sql sql

EXPOSE 3000

CMD ["/app/rustre_backend"]
