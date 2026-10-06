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

## API

```http
GET  /sessions              # List all sessions
POST /artifacts             # Query artifacts with filters
```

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
