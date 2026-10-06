# Docker

Container setup for running SyncFlow Artifacts locally: the query API server, the orchestrator, a stream worker, and Redis.

| File | Purpose |
|------|---------|
| `Dockerfile` | Multi-stage build of the `syncflow-artifacts` binary and the SvelteKit frontend |
| `docker-compose.service-dev.yaml` | Full dev stack: Redis, RedisInsight, server, orchestrator, stream worker |
| `docker-compose.redis-dev.yaml` | Redis + RedisInsight only, for running the binary with `cargo run` on the host |
| `redis.conf` | **Template** Redis config shared by both compose files (ACL auth, AOF persistence). Overwrite the credentials before use; see [Redis credentials](#redis-credentials). |

## Quick start

All commands run from the **repository root**.

```bash
# 1. Create the config the containers will mount (see "Configuration" below)
cp config.toml.example config.dev.toml
$EDITOR config.dev.toml

# 2. Replace the template Redis credentials (see "Redis credentials" below)
$EDITOR docker/redis.conf

# 3. Build the image
docker build -f docker/Dockerfile -t syncflow-artifacts:latest .

# 4. Start the stack
docker compose -p sa-local-dev -f docker/docker-compose.service-dev.yaml up
```

`-p sa-local-dev` sets the compose project name, so the named volumes become `sa-local-dev_redis-data-dev` and `sa-local-dev_redisinsight-data-dev`. Use the same `-p` for every later command (`down`, `logs`, `ps`), or compose will not find the stack.

Once it is up:

| Service | URL on the host |
|---------|-----------------|
| Query API + web UI | http://localhost:3001 |
| Redis | `localhost:6377` (user `appuser`) |
| RedisInsight | http://localhost:5541 |

Stop with `Ctrl+C`, or from another shell:

```bash
docker compose -p sa-local-dev -f docker/docker-compose.service-dev.yaml down      # keep Redis data
docker compose -p sa-local-dev -f docker/docker-compose.service-dev.yaml down -v   # also delete volumes
```

## Dockerfile

`docker/Dockerfile` has three stages. Build it with the repo root as the context (`.`), because it copies `Cargo.toml`, `src/`, `web/` and `config.toml.example` from there.

### Stage 1: `rust-builder` (`rust:1.98-bookworm`)

- Installs `pkg-config`, `libssl-dev`, `build-essential`, and LLVM/Clang (`LLVM_VERSION`, default `22`) from apt.llvm.org. Clang is required to compile LiveKit's WebRTC dependency. `CC`, `CXX` and `LIBCLANG_PATH` point at that toolchain.
- Copies `Cargo.toml` and `Cargo.lock`, then builds against a dummy `main.rs`. This layer caches the compiled dependencies, so a change to `src/` alone does not rebuild them.
- Copies `src/` and runs `cargo build --release`.

To pin a different LLVM version: `docker build --build-arg LLVM_VERSION=<n> ...`. The `ENV` line also hardcodes `clang-22` and `llvm-22`, so update it to match.

### Stage 2: `web-builder` (`node:22-bookworm-slim`)

- Enables `pnpm` through corepack and installs dependencies from `web/pnpm-lock.yaml` (`--frozen-lockfile`).
- Runs `pnpm exec vite build`, which writes the static SPA to `web/build/`. It skips the type generation step, because the TypeScript bindings in `web/src/lib/api/` are committed. **If you change API payload types in Rust, regenerate and commit the bindings before you build the image.**

### Stage 3: `runtime` (`debian:bookworm-slim`)

- Installs only `ca-certificates` and `libssl3`.
- Runs as the non-root user `appuser`, with `WORKDIR` `/app`.
- Image layout:

  | Path | Contents |
  |------|----------|
  | `/usr/local/bin/syncflow-artifacts` | The release binary |
  | `/app/web/build/` | Frontend assets. The server serves them from the relative path `web/build`, so the working directory must stay `/app`. |
  | `/app/config.toml.example` | Reference config only. It is not loaded. |
  | `/app/config.toml` | **Not in the image.** You must mount it (see below). |

- `EXPOSE 3000`: the default server port.
- Default `CMD`: `syncflow-artifacts orchestrator`. Override the subcommand to run another role:

  ```bash
  docker run --rm -v "$PWD/config.dev.toml:/app/config.toml:ro" -p 3001:3000 \
    syncflow-artifacts:latest syncflow-artifacts server
  ```

  Subcommands: `server`, `orchestrator`, `room`, `stream-worker`.

`.dockerignore` (at the repo root) keeps `target/`, `node_modules/`, `web/build/`, `.git/`, `.env*`, and both `config.toml` and `config.dev.toml` out of the build context. Secrets in your config never enter the image.

## Compose stack (`docker-compose.service-dev.yaml`)

The three application services share the `x-syncflow-base` anchor:

```yaml
image: syncflow-artifacts:latest
restart: unless-stopped
volumes:
  - ../config.dev.toml:/app/config.toml
depends_on:
  - syncflow-artifacts-dev-redis
```

| Service | Container name | Command | Host port → container | Notes |
|---------|----------------|---------|-----------------------|-------|
| `syncflow-artifacts-dev-redis` | `syncflow-artifacts-dev-redis` | `redis-stack-server /usr/local/etc/redis/redis.conf` | `6377 → 6379` | `TZ=America/Chicago` |
| `syncflow-artifacts-dev-redisinsight` | `syncflow-artifacts-dev-redisinsight` | (image default) | `5541 → 5540` | Web UI for inspecting Redis |
| `syncflow-artifacts-dev-server` | `syncflow-artifacts-server` | `syncflow-artifacts server` | `3001 → 3000` | Query API and web UI. The only service with a `build:` section. |
| `syncflow-artifacts-dev-orchestrator` | `syncflow-artifacts-orchestrator` | `syncflow-artifacts orchestrator` | none | RabbitMQ consumer. In `stream` mode it publishes sessions to the Redis Stream. `pull_policy: never` |
| `syncflow-artifacts-dev-stream-worker` | `syncflow-artifacts-worker` | `syncflow-artifacts stream-worker` | none | Claims sessions from the stream and joins the LiveKit rooms. `pull_policy: never` |

`pull_policy: never` means compose never pulls `syncflow-artifacts:latest` from a registry. The image must already exist locally, built either by step 2 of the quick start or by the server service's `build:` section.

Because `container_name` is set on every service, you cannot `--scale` the stream worker, and only one copy of this stack can run on a host at a time.

The ports (6377, 5541, 3001) are offset from `docker-compose.redis-dev.yaml` (6378, 5540) and the default `cargo run -- server` port (3000). This stack can run alongside a host-based dev setup.

### Mounts and volumes

Relative paths in a compose file resolve against the directory **containing the compose file** (`docker/`), not your shell's working directory.

| Service(s) | Host source | Container target | Type | Mode |
|------------|-------------|------------------|------|------|
| server, orchestrator, stream-worker | `../config.dev.toml` → `<repo>/config.dev.toml` | `/app/config.toml` | bind | read-write |
| redis | `./redis.conf` → `<repo>/docker/redis.conf` | `/usr/local/etc/redis/redis.conf` | bind | read-only |
| redis | `redis-data-dev` | `/data` | named volume | read-write |
| redisinsight | `redisinsight-data-dev` | `/data` | named volume | read-write |

- **`config.dev.toml` must exist before you run `up`.** If the bind-mount source is missing, Docker creates an empty *directory* at that path. The app then fails to load its config, and you have to delete the directory by hand. (An empty `docker/config.toml/` directory left over from an earlier mount attempt is this artifact; delete it.)
- All three app containers read the **same** config file. Settings that must differ per role, such as `participant_identity`, have to be overridden with environment variables (see below).
- The app only reads the config, so you can safely add `:ro` to the mount.
- `/data` in the Redis container holds the AOF files (`appendonly yes`). Data survives `down` and is removed only by `down -v` or `docker volume rm sa-local-dev_redis-data-dev`.

## Configuration

The binary loads `config.toml` from its working directory (`/app`). Environment variables prefixed with `APP__`, with `__` between levels, are layered on top and win over the file:

```
APP__LOGGING__LEVEL=debug
APP__REDIS__PASSWORD=...
APP__SYNCFLOW__PARTICIPANT_IDENTITY=artifacts-worker-1
```

See `config.toml.example` for every key. Inside the compose network, these values matter:

```toml
host = "0.0.0.0"     # must not be 127.0.0.1, or the published port 3001 is unreachable
port = 3000          # must match the container side of "3001:3000"

[orchestrator]
launch_mode = "stream"   # the orchestrator publishes, the stream-worker service consumes

[redis]
host = "syncflow-artifacts-dev-redis"   # compose service name, not "localhost"
port = 6379                             # container port, not the published 6377
tls = false
username = "appuser"                    # must match the user you set in redis.conf
password = "password"                   # must match the password you set in redis.conf
```

With `launch_mode = "dispatcher"`, the orchestrator joins rooms itself and the stream-worker service sits idle. `process` mode also works in the container, because it re-executes the same binary.

The stream worker takes its SyncFlow credentials and topics from `[syncflow]` in the mounted config. `ROOM_TOPICS` (comma-separated) overrides `syncflow.topics` for that container only.

### Redis credentials

`docker/redis.conf` is a **template**. It ships with a placeholder user `appuser` and password `password`, and the `default` user disabled:

```
user default off
user appuser on >password ~* &* +@all
```

Overwrite the `user appuser ...` line with your own credentials before you start the stack:

```
user <your-username> on ><your-password> ~* &* +@all
```

- The `>` before the password is ACL syntax, not part of the password.
- Put the same values in `[redis].username` and `[redis].password` in `config.dev.toml` (or your host `config.toml` when using `docker-compose.redis-dev.yaml`). If they don't match, every app container fails to authenticate.
- Redis reads this file only at startup. After you edit it, restart Redis: `docker compose -p sa-local-dev -f docker/docker-compose.service-dev.yaml restart syncflow-artifacts-dev-redis`. Users are not stored in the data volume, so you don't need `down -v`.
- `redis.conf` is tracked in git. Don't commit real credentials. To keep your local edits out of `git status`, run `git update-index --skip-worktree docker/redis.conf` (undo it with `--no-skip-worktree`).

The examples below use the template's `appuser` / `password`. Replace them with your own values.

To connect from the host:

```bash
redis-cli -p 6377 --user appuser --pass password
```

In RedisInsight (http://localhost:5541), add a database with host `syncflow-artifacts-dev-redis`, port `6379`, username `appuser`, password `password`. RedisInsight runs inside the compose network, so it uses the service name, not `localhost:6377`.

## Redis only (`docker-compose.redis-dev.yaml`)

For running the binary on the host with `cargo run`:

```bash
docker compose -f docker/docker-compose.redis-dev.yaml up -d
```

This starts `redis` on `localhost:6378` and `redisinsight` on `localhost:5540`, with volumes `redis-data` and `redisinsight-data` and the same `redis.conf`. Point your host `config.toml` at `host = "localhost"`, `port = 6378`.
