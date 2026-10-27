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
- Live mirror of every artifact query, from every replica, over WebSocket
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
GET  /api/sessions/latest       # Most recently started active session (404 if none)
GET  /api/sessions/{id}         # Session details from SyncFlow
POST /api/artifacts             # Query artifacts with filters
GET  /api/artifacts/ws          # WebSocket: the same query, many requests per connection
GET  /api/monitor/ws?session_id=S  # WebSocket: live mirror of every query for a session
```

### Following the latest session

Every artifact query names one `session_id`. A client that should follow whatever session is live polls `GET /api/sessions/latest`. It returns the newest session in `sessions:active` as a session record, or `404` when none is active. The recommended poll interval is 2 minutes, and the response sends `Cache-Control: max-age=120` as a hint. The server doesn't enforce it.

Once it has an ID, the client queries that session over its WebSocket. When a newer session appears, it can send later queries with the new ID over the same connection, or stay on the old one. A session counts as active from `Queued` onward, so check `status` if you need `Running`. Close the connection with a normal WebSocket close frame. See [docs/python-websocket-client.md](docs/python-websocket-client.md#following-the-latest-session) for an example.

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

The connection stays open after an error. When the socket closes, pending requests are dropped. Both WebSocket routes send a ping every `websocket.ping_interval_seconds` (default 30, 0 turns it off), so quiet connections, including browser ones, aren't dropped by proxies with an idle timeout. The web UI includes a test console at `/web/<sessionId>/ws`. For a Python client, see [docs/python-websocket-client.md](docs/python-websocket-client.md).

### Query traffic mirroring

`GET /api/monitor/ws?session_id=S` streams every artifact query served for session `S`, over HTTP or WebSocket and from any replica, together with the artifacts it returned. Downstream tasks use it to compare and summarize what clients received, or to build timelines of active clients.

How it works:

1. **Record.** Every query appends a metadata-only event to the session's Redis stream `{session:S}:api_events` before its response goes out. The event holds the replica, transport, client IP, WebSocket `connection_id`/`packet_id`/`delay_ms`, the request, status, latency and the keys of the returned artifacts. A failed write is logged and doesn't fail the query. The stream is capped at about `monitor.stream_maxlen` entries and expires after `monitor.stream_ttl_seconds`.
2. **Follow.** Each replica runs one follower per session that has mirror clients connected to it. The follower reads the stream with `XREAD BLOCK`, fetches the exact artifacts each event lists (not a re-run of the query, which could pick up transcripts that arrived later), and broadcasts the result to that replica's clients. It stops within `monitor.block_ms` of its last client leaving.
3. **Mirror.** Clients get only what is broadcast after they connect. There is no replay: a client that connects late, or reconnects, misses the queries in between.

The web UI has a live timeline of a session's queries at `/web/<sessionId>/monitor`, one row per client, with each packet viewable as JSON. For the seeded test session it's at `/web/test-data/monitor`; see [docs/test-data.md](docs/test-data.md#watching-queries-live).

```json
{ "type": "event", "id": "1729850000123-0",
  "event": { "replica_id": "api-1", "origin": { "transport": "ws", "client_ip": "203.0.113.9",
             "connection_id": "…", "packet_id": "…", "delay_ms": 250 },
             "request": { "kind": "transcript", "session_id": "S", "participant_id": "…", "start_ts": null, "end_ts": null },
             "served_at": "…", "latency_ms": 3, "status": 200, "error": null, "artifact_keys": [ … ] },
  "artifacts": [ … ], "missing": [] }
{ "type": "lagged", "missed": 12 }
```

- `id` is the stream entry ID. It is unique and increases within a session, so it can be used to order and deduplicate events.
- `missing` lists artifact keys that expired before the mirror read them.
- A client more than `monitor.broadcast_capacity` messages behind skips the oldest and gets a `lagged` frame with the count. The connection stays open.
- Behind a load balancer, set `monitor.trust_forwarded_for = true` so `client_ip` comes from `X-Forwarded-For`.

Edge clients are expected to:

1. Run their own session listener, for example by polling `GET /api/sessions/latest`.
2. Connect to the mirror as soon as the session shows up, before its queries start.
3. Push each `event` onto a local deque in the receive loop and do nothing else there, so the socket never falls behind.
4. Have a worker pop events in batches (say 5) for the LLM.

Slow LLM calls then back up in the client's deque, not in the server's buffer.

[`syncflow-artifacts-mirror/`](syncflow-artifacts-mirror/README.md) is a Python client (`sfmirror`) that follows this pattern and runs edge-LLM tasks on each mirrored query.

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
- `src/monitor/` — Query event recording and per-session mirror followers
- `syncflow-artifacts-mirror/` — Python edge mirror client (`sfmirror`)
- `web/` — SvelteKit frontend

## Acknowledgments

This work is supported by the National Science Foundation under Grant No. DRL-2112635.

## License

See LICENSE file for details.
