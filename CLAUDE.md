# Syncflow Artifacts
Listens to SyncFlow sessions and stores the inference Artifacts they publish (transcripts, LLM results, vision model outputs) in Redis, to be served through a query API by session and participant.

## How it works
1. A RabbitMQ consumer receives session messages (per-vhost, filtered by binding keys).
2. For each new session, the Listener Orchestrator launches a Room Task.
3. The Room Task joins the session's LiveKit room as a client and subscribes to the Artifact topics of interest.
4. Each Artifact is written to Redis with a configured TTL.
5. The Server exposes a query API over the stored Artifacts: HTTP (`POST /api/artifacts`) and WebSocket (`GET /api/artifacts/ws`, requests tagged with a `packet_id` and answered after a configurable delay).
   

## Terms
- **Session**: a SyncFlow session, backed by one LiveKit room.
- **Artifact**: a topical message published by an inference model in the session (transcript, LLM result, vision output). Not a file or build output, published to the LiveKit room's datachannel.
- **Topic subscription**: the set of Artifact topics a Room Task records.
- **Launch mode**: how the orchestrator runs a Room Task:
  - `Dispatcher` (default): in-process tokio tasks, high throughput
  - `Process`: spawns this binary as subprocess (`room` mode)
  - `Stream`: publishes to Redis Stream for workers to claim
  - `ECS`: runs as ECS Fargate task (**planned**)
- API payload types are defined in Rust and exported to `web/src/lib/api/types.ts`; never hand-write them on the frontend.

## Binary
One binary, four roles (plus a `seed` utility) selected by subcommand:
- `<bin> server`: query API
- `<bin> orchestrator`: RabbitMQ consumer + Room Task launcher
- `<bin> room`: a single room listener (used by Process mode)
- `<bin> stream-worker`: long-lived worker that claims from Redis Stream
- `<bin> seed`: utility, writes test transcripts (no TTL) for `test-session`; runs before the orchestrator on staging. See `docs/test-data.md`

## Layout
- `src/main.rs` – CLI entry; subcommands `server`, `orchestrator`, `room`, `stream-worker`, `seed`
- `src/orchestrator` - The main orchestrator, sets up necessary resources/connections and waits to execute room tasks until cancelled
- `src/errors.rs` - Main application errors, consolidated via thiserror.
- `tests/` - The test fixtures.
- `src/dispatcher.rs` - In process queue based dispatcher (Used by DispatcherLauncher) for in process room launches
- `src/common` - Data models, CRUD utilities for sessions and artifacts, logging, in process queue for session messages
- `src/syncflow/` – SyncFlow Session Listener(RabbitMQ consumer) and API Client Utilities
- `src/launcher/` – Dispatcher / Process / Stream / ECS, behind the `RoomLauncher` trait
- `src/livekit/` – LiveKit client; topic subscriptions → Artifacts
- `src/redis/` – Redis client, streams (session distribution), CRUD operations
- `src/seed/` – `seed` subcommand: deterministic test transcript generator
- `src/room/` – Room task runners (`room_task.rs` for subprocess, `stream_worker.rs` for stream mode)
- `src/api` - Axum Query API for artifacts and sessions
- `src/monitor/` - Query traffic mirroring: every artifact query is recorded to `{session:S}:api_events`; per-session followers broadcast to `GET /api/monitor/ws`
- `web/` – SvelteKit SPA over the query API; built to `web/build/` and served by `src/api`. Frontend rules load from `.claude/rules/frontend.md`.
- `docker/` – local Redis
- `syncflow-artifacts-mirror/` – Python edge mirror client (`sfmirror`, uv): follows `/api/monitor/ws` and runs edge-LLM tasks on mirrored queries. Rules in `.claude/rules/python.md`; notes in its own `CLAUDE.md`.
- Config: edit `config.toml.example`; `config.toml` is local and untracked

## Stream Mode Architecture
When `launch_mode = "stream"`, sessions are distributed via Redis Streams:

```
Orchestrator                    Redis Stream                Stream Workers
    │                               │                            │
    │ ──XADD session──────────────► │                            │
    │   (status: Queued)            │                            │
    │                               │ ◄──XREADGROUP BLOCK─────── │
    │                               │ ───session────────────────►│
    │                               │                            │ (status: Launching)
    │                               │                            │ issue token
    │                               │                            │ (status: Running)
    │                               │                            │ process room
    │                               │                            │ (status: Stopped)
    │                               │ ◄──XACK───────────────────  │
```

**Session Status Flow:**
- `Queued`: Published to stream, waiting for worker
- `Launching`: Worker claimed, issuing token
- `Running`: Processing artifacts
- `Stopped/Failed`: Session complete

**Stream Worker Environment Variables:**
- `SYNCFLOW_SERVER_URL`: SyncFlow API URL (required)
- `SYNCFLOW_PROJECT_ID`: Project ID (required)
- `SYNCFLOW_API_KEY`: API key (required)
- `SYNCFLOW_API_SECRET`: API secret (required)
- `SYNCFLOW_PARTICIPANT_IDENTITY`: LiveKit identity (required)
- `SYNCFLOW_PARTICIPANT_NAME`: Display name (optional, defaults to identity)
- `ROOM_TOPICS`: Comma-separated artifact topics (optional, uses config)

## Commands
- Start local deps: `docker compose -f docker/docker-compose.redis-dev.yaml up -d` (Redis)
- Build: `cargo build`
- Run modes:
  - `cargo run -- server`: Start query API server
  - `cargo run -- orchestrator`: Start session listener (uses `launch_mode` from config)
  - `cargo run -- room`: Single room task (reads session from env vars)
  - `cargo run -- stream-worker`: Long-lived worker for stream mode
  - `cargo run -- seed`: Write test transcripts without TTL
- Test: `cargo test` (integration tests need Redis running)
- Lint/format: `cargo fmt` and `cargo clippy --all-targets -- -D warnings`
- Before finishing a task: run fmt, clippy and tests
- Frontend: `cd web && pnpm run dev` (proxies /api to the Rust server)
- Frontend checks: `cd web && pnpm run check && pnpm run lint && pnpm run check:design`
- Mirror client: `cd syncflow-artifacts-mirror && uv sync && uv run sfmirror --help`; checks: `uv run ruff check . && uv run ruff format --check . && uv run pytest`


## Rules
- Errors: add variants to `src/errors.rs`; no `unwrap()`/`expect()` outside tests.
- New Artifact topics are provided from config.toml
- Launch modes: implement the `RoomLauncher` trait; don't special-case modes elsewhere.
- **Config changes**: When adding new fields to `AppConfig` or its nested structs in `src/common/config.rs`, always update `config.toml.example` with the new option, its default value, and a comment explaining its purpose.

## graphify

This project has a knowledge graph at graphify-out/ with god nodes, community structure, and cross-file relationships.

Rules:
- For codebase questions, first run `graphify query "<question>"` when graphify-out/graph.json exists. Use `graphify path "<A>" "<B>"` for relationships and `graphify explain "<concept>"` for focused concepts. These return a scoped subgraph, usually much smaller than GRAPH_REPORT.md or raw grep output.
- If graphify-out/wiki/index.md exists, use it for broad navigation instead of raw source browsing.
- Read graphify-out/GRAPH_REPORT.md only for broad architecture review or when query/path/explain do not surface enough context.
- After modifying code, run `graphify update .` to keep the graph current (AST-only, no API cost).
