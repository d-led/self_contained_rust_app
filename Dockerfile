FROM node:22-alpine AS frontend-builder

WORKDIR /app/frontend
COPY frontend/package.json ./package.json
COPY frontend/package-lock.json ./package-lock.json
COPY frontend/vite.config.js ./vite.config.js
COPY frontend/index.html ./index.html
COPY frontend/src ./src

RUN npm ci --no-audit --no-fund
RUN npm run build


FROM rust:1-alpine AS backend-builder

WORKDIR /app
RUN apk add --no-cache build-base musl-dev
ARG TARGETARCH

COPY Cargo.toml ./Cargo.toml
COPY Cargo.lock ./Cargo.lock
COPY src ./src
COPY frontend ./frontend

COPY --from=frontend-builder /app/frontend/dist ./frontend/dist

ENV RUSTFLAGS="-C target-feature=+crt-static"
RUN case "$TARGETARCH" in \
      amd64) RUST_TARGET="x86_64-unknown-linux-musl" ;; \
      arm64) RUST_TARGET="aarch64-unknown-linux-musl" ;; \
      *) echo "Unsupported TARGETARCH=$TARGETARCH" >&2; exit 1 ;; \
    esac \
 && rustup target add "$RUST_TARGET" \
 && cargo build --release --target "$RUST_TARGET" \
 && cp "target/$RUST_TARGET/release/self_contained_rust_app" /app/server


FROM gcr.io/distroless/static-debian12:nonroot

WORKDIR /app
COPY --from=backend-builder /app/server /app/server

ENV HOST=0.0.0.0
ENV PORT=8080

EXPOSE 8080
USER nonroot:nonroot

ENTRYPOINT ["/app/server"]

