# Self-contained Rust + Vite counter

- Backend: Rust + Actix Web + Actix actors (WebSockets supported)
- Frontend: Vite (uses esbuild in dev pipeline; fast builds)
- Static assets:
  - embedded into the Rust binary (production / Docker)
  - served from the filesystem (fast dev loop)

## Run locally (dev mode: serve UI from filesystem)

```bash
bash scripts/watch-ui.sh
```

In another terminal:

```bash
bash scripts/run.sh
```

Open `http://localhost:8080`.

## Run locally (embedded UI)

```bash
bash scripts/run.sh embedded
```

If the frontend wasn’t built yet, you’ll see a helpful placeholder page.

## Docker (non-root runtime)

```bash
docker compose up --build
```

Stop:

```bash
docker compose down
```

Note: the Docker build produces a **statically linked** Linux binary (`musl`) so the runtime image can be fully minimal.

## License

This project is licensed under **CC BY 4.0**. See `LICENSE`.

