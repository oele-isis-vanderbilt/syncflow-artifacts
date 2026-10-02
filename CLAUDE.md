# Syncflow Artifacts
Listens to SyncFlow sessions and stores the inference Artifacts they publish (transcripts, LLM results, vision model outputs) in Redis, to be served through a query API by session and participant.

## How it works
1. A RabbitMQ consumer receives session messages (per-vhost, filtered by binding keys).
2. For each new session, the Listener Orchestrator launches a Room Task.
3. The Room Task joins the session's LiveKit room as a client and subscribes to the Artifact topics of interest.
4. Each Artifact is written to Redis with a configured TTL.
5. The Server exposes a query API over the stored Artifacts. **Status: planned / in progress** 
   

## Terms
- **Session**: a SyncFlow session, backed by one LiveKit room.
- **Artifact**: a topical message published by an inference model in the session (transcript, LLM result, vision output). Not a file or build output, published to the LiveKit room's datachannel.
- **Topic subscription**: the set of Artifact topics a Room Task records.
- **Launch mode**: how the orchestrator runs a Room Task:
  `InProcess` (tokio task), `ChildProcess` (spawns this binary as
  `room-task`), or `ECS` (runs it as an ECS task **Status: planned / in progress**).
- API payload types are defined in Rust and exported to `web/src/lib/api/types.ts`; never hand-write them on the frontend.

## Binary
One binary, three roles selected by subcommand:
- `<bin> server`: query API
- `<bin> orchestrator`: RabbitMQ consumer + Room Task launcher
- `<bin> room-task`: a single room listener (used by ChildProcess and ECS)

## Layout
- `src/main.rs` – CLI entry; subcommands `server`, `orchestrator`, `room`
- `src/orchestrator` - The main orchestrator, sets up necessary resources/connections and waits to execute room tasks until cancelled
- `src/errors.rs` - Main application errors, consolidated via thiserror.
- `tests/` - The test fixtures.
- `src/dispatcher.rs` - In process queue based dispatcher (Used by DispatcherLauncher) for in process room launches
- `src/common` - Data models, CRUD utilities for sessions and artifacts, logging, in process queue for session messages
- `src/syncflow/` – SyncFlow Session Listener(RabbitMQ consumer) and API Client Utilities
- `src/launcher/` – InProcess / ChildProcess / ECS, behind the `Launcher` trait
- `src/livekit/` – LiveKit client; topic subscriptions → Artifacts
- `src/redis/` – Redis; owns redis connection
- `src/api` - Axum Query API for artifacts and sessions
- `web/` – - `web/` – SvelteKit SPA over the query API; built to `web/build/` and served by `src/api`. Frontend rules load from `.claude/rules/frontend.md`.
- `docker/` – local Redis
- Config: edit `config.toml.example`; `config.toml` is local and untracked

## Commands
- Start local deps: `docker compose -f docker/docker-compose.redis-dev.yaml up -d` (Redis)
- Build: `cargo build`
- Run: `cargo run -- server` | `cargo run -- orchestrator` | `cargo run -- room-task <args?>`
- Test: `cargo test` (integration tests need Redis running)
- Lint/format: `cargo fmt` and `cargo clippy --all-targets -- -D warnings`
- Before finishing a task: run fmt, clippy and tests
- Frontend: `cd web && pnpm run dev` (proxies /api to the Rust server)
- Frontend checks: `cd web && pnpm run check && pnpm run lint && pnpm run check:design`


## Rules
- Errors: add variants to `src/errors.rs`; no `unwrap()`/`expect()` outside tests.
- New Artifact topics are provided from config.toml
- Launch modes: implement the `Launcher` trait; don't special-case modes elsewhere.
