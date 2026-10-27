# SyncFlow Artifacts Mirror (Python)
Edge mirror client for the Rust query service in the parent directory. It follows a session's `/api/monitor/ws` and hands batches of mirrored query events (each one a query plus the exact artifacts it returned) to a callback, typically an edge-LLM task. See `README.md` for usage.

## Flow
`SessionSource` (yields session IDs) → `QueryService.wait_for_session` (polls the Redis-backed `GET /api/sessions`) → `MonitorFollower` (receive loop → bounded deque → batch worker → `OnBatch`) → stops when the session's status is `stopped`/`failed`.

## Layout (`src/syncflow_artifacts_mirror/`)
- `cli.py`: argparse only (`sfmirror run|tasks|sessions|llm`). Keep it thin.
- `runner.py`: `Mirror`: one follower task per session, in a TaskGroup.
- `monitor.py`: `MonitorFollower`, `OnBatch = async (session_id, events) -> None`.
- `query_service.py`: session routes. Don't use `GET /api/sessions/{id}`: it proxies SyncFlow, not Redis.
- `sessions/`: `latest` (polls `/api/sessions/latest`), `static` (`--session-id`), `syncflow` (stub for syncflow-client-api, to be integrated later).
- `handlers.py`: `PrintHandler`, `JsonlHandler`, `LlmHandler`; `SessionJsonlWriter` appends to `<dir>/<session_id>.jsonl` (one file per session).
- `tasks.py` + `prompts/*.toml`: tasks as package data.
- `discourse.py`: artifacts → `SPEAKER:DISCOURSE` lines.
- `llm.py`: `EdgePool`, which sends requests round robin across the edge servers with one request per server in flight, and raises `EdgeCallError(server)`.
- `settings.py`: `validate_edge_servers()` parses the comma-separated `EDGESERVE_URL`, `EDGESERVE_API_KEY` and `CA_CERT_LOC`. Each key or certificate list holds one shared value or one per URL.
- `models.py`: TypedDicts that mirror the ts-rs bindings in `../web/src/lib/api/bindings/`. Update them from there when the Rust types change.

## Rules
- Prompts live in `prompts/<task>.toml` (`system`, `query` with `{discourse}`, optional `model`, `description`). Never inline prompts in code.
- Adding a session source means implementing `SessionSource.sessions()`. Don't special-case sources in the runner.
- The receive loop only parses and buffers. Slow work goes in the callback.
- User-facing failures raise `MirrorError` (the CLI prints them in one line).
- Never log API keys or artifact text. Log IDs and counts as `key=value`.
- Tests use the fixtures in `tests/fixtures/` and `conftest.py`. Fake servers are a local `websockets` server and `httpx.MockTransport`.

## Commands (run from this directory)
- `uv sync`
- `uv run sfmirror --help`
- Before finishing: `uv run ruff check . && uv run ruff format --check . && uv run pytest`
