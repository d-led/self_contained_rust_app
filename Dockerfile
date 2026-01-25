FROM node:22-alpine AS frontend-builder

WORKDIR /app/frontend
COPY frontend/package.json ./package.json
COPY frontend/vite.config.js ./vite.config.js
COPY frontend/index.html ./index.html
COPY frontend/src ./src

RUN npm install --no-audit --no-fund
RUN npm run build


FROM rust:1.84-alpine AS backend-builder

WORKDIR /app
RUN apk add --no-cache build-base musl-dev
RUN rustup target add x86_64-unknown-linux-musl

COPY Cargo.toml ./Cargo.toml
COPY Cargo.lock ./Cargo.lock
COPY src ./src
COPY frontend ./frontend

COPY --from=frontend-builder /app/frontend/dist ./frontend/dist

ENV RUSTFLAGS="-C target-feature=+crt-static"
RUN cargo build --release --target x86_64-unknown-linux-musl


FROM gcr.io/distroless/static-debian12:nonroot

WORKDIR /app
COPY --from=backend-builder /app/target/x86_64-unknown-linux-musl/release/self_contained_rust_app /app/server

ENV HOST=0.0.0.0
ENV PORT=8080

EXPOSE 8080
USER nonroot:nonroot

ENTRYPOINT ["/app/server"]

