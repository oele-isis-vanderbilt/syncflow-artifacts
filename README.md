# SyncFlow Artifacts

A Rust service that listens to [SyncFlow](https://github.com/oele-isis-vanderbilt/SyncFlow) sessions and persists inference artifacts (transcripts, LLM outputs, vision model results) to Redis for retrieval via a query API.

<p align="center">
	<img src="docs/architecture.png" alt="SyncFlow artifacts listener architecture">
</p>

## Features

- Real-time artifact capture from LiveKit data channels
- Multiple launch modes: in-process, child process, or AWS ECS
- Session lifecycle management with configurable TTL
- RESTful query API with SvelteKit frontend
- WebSocket artifact queries with a configurable reply delay
- Configurable topic subscriptions

## Quick Start

```bash
# Start local Redis
docker compose -f docker/docker-compose.redis-dev.yaml up -d

# Configure
cp config.toml.example config.toml
# Edit config.toml with your SyncFlow credentials

# Run
cargo run -- server        # API server on :3000
cargo run -- orchestrator  # Session listener
```

## Configuration

Key settings in `config.toml`:

| Key | Description |
|-----|-------------|
| `host`, `port` | HTTP server bind address |
| `redis.*` | Redis connection and TTL settings |
| `syncflow.*` | SyncFlow API and RabbitMQ credentials |
| `syncflow.topics` | Artifact topics to subscribe to |

Environment variables override config using `APP__` prefix (e.g., `APP__REDIS__HOST`). See [`config.toml.example`](./config.toml.example) for a full list of configuration variables.

### Redis key layout

Keys are cluster-safe: everything for one session shares the `{session:<sid>}` hash tag, so it lives in one cluster slot and can be written in a single `MULTI` (ElastiCache Serverless and other cluster-mode Redis/Valkey reject cross-slot transactions).

Keys are built only in `src/redis/keys.rs`.

| Key | Type | Purpose |
|-----|------|---------|
| `{session:<sid>}:meta` | JSON | Session record |
| `{session:<sid>}:artifact:<kind>:<pid>:<uuid>` | JSON | One artifact |
| `{session:<sid>}:idx:<kind>:<pid>` | ZSET | Artifact keys for a participant, scored by timestamp (ms) |
| `sessions:active`, `sessions:all` | ZSET | Session keys, scored by start time (global, untagged) |
| `sessions:stream` | Stream | Session distribution in stream mode (global, untagged) |

Global keys never share a `MULTI` with session keys. Session IDs containing `{` or `}` are rejected.

### Test data

`cargo run -- seed` writes 90–100 generated transcripts (no TTL) for each of `ssmv2601`…`ssmv2610` in session `test-session`. On staging it runs before the orchestrator starts, and the web UI has a *Test data* page for it. See [docs/test-data.md](docs/test-data.md) for options and HTTP/WebSocket query examples.

## API

```http
GET  /api/sessions              # List all sessions
GET  /api/sessions/{id}         # Session details from SyncFlow
POST /api/artifacts             # Query artifacts with filters
GET  /api/artifacts/ws          # WebSocket: the same query, many requests per connection
```

### Artifact queries

`POST /api/artifacts` takes `kind`, `participant_id`, an optional `session_id` and an optional time range (`start_ts`, `end_ts`, Unix ms, inclusive):

```json
{ "kind": "transcript", "session_id": "…", "participant_id": "…", "start_ts": null, "end_ts": null }
```

If `session_id` is left out (or is `""`), the query reads every active session (`sessions:active`) and returns their artifacts merged in time order. Each artifact keeps its `session_id`, so results can be told apart. Things to know:
- Only active sessions are read. Once a session stops, its artifacts drop out of merged results, even though they stay in Redis until their TTL. Name the session to read them.
- At most `api.max_merged_sessions` sessions are read (default 50, most recently started first).
- Each session is a separate Redis read, since sessions live in different cluster slots. Cost grows with the number of active sessions, so pass a time range where you can.
- `participant_id` is matched in each session, so the same id in two sessions is merged into one list.

### WebSocket artifact queries

`/api/artifacts/ws` takes the same body as `POST /api/artifacts`, plus a `packet_id` (UUID) and an optional `delay_ms`:

```json
{ "packet_id": "6f1c2b9e-…", "delay_ms": 500, "kind": "transcript",
  "session_id": "…", "participant_id": "…", "start_ts": null, "end_ts": null }
```

Each request goes into a bounded per-connection queue. It waits its delay, measured from when it was received (`websocket.delay_ms` by default, with overrides capped at `websocket.max_delay_ms`), so artifacts still in flight have time to reach Redis. Then it runs the same query as the HTTP route. Requests are processed concurrently, up to `websocket.max_in_flight`, so replies can arrive out of order. Match them by `packet_id`:

```json
{ "type": "artifacts", "packet_id": "6f1c2b9e-…", "artifacts": [ … ] }
{ "type": "error", "packet_id": "6f1c2b9e-…" | null, "status": 400, "error": "…" }
```

Error replies:
- A malformed frame gets a `400`. Its `packet_id` is `null` if the id could not be read.
- A full queue gets a `429`.
- Query errors use the same status codes as the HTTP API.

The connection stays open after an error. When the socket closes, pending requests are dropped. The web UI includes a test console at `/web/<sessionId>/ws`. For a Python client, see [docs/python-websocket-client.md](docs/python-websocket-client.md).

## Development

```bash
# Backend
cargo build && cargo test
cargo fmt && cargo clippy --all-targets -- -D warnings

# Frontend
cd web && pnpm install && pnpm dev
```

## Project Layout

- `src/api/` — Axum REST endpoints
- `src/orchestrator.rs` — RabbitMQ consumer + room launcher
- `src/launcher/` — InProcess, ChildProcess, ECS strategies
- `src/livekit/` — LiveKit room subscription
- `src/redis/` — Persistence layer
- `web/` — SvelteKit frontend

## Acknowledgments

This work is supported by the National Science Foundation under Grant No. DRL-2112635.

## License

See LICENSE file for details.
