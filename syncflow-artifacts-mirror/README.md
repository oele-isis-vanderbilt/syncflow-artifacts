# SyncFlow Artifacts Mirror

A mirror client for [SyncFlow Artifacts](../README.md). It runs edge LLMs on Jetson and other NVIDIA devices over the same transcript windows that the C2STEM (cloud) client queries, so the two models' outputs can be compared.

How it works:

1. **Discover sessions.** It polls `GET /api/sessions/latest`. A listener built on syncflow-client-api will be added later.
2. **Wait for the query service.** It polls `GET /api/sessions` until the session's record exists.
3. **Follow the mirror.** It connects to `GET /api/monitor/ws?session_id=…`. Every query any client makes for that session arrives as an event that includes the exact artifacts that client received.
4. **Handle batches.** Events are queued in a local bounded buffer. A worker passes them to a callback in batches: print them, write them to a JSONL file, or run an LLM task on each one.

It stops following a session once the session's status turns `stopped` or `failed`. The monitor has no replay, so events served while the client is disconnected are lost.

## Setup

```bash
uv sync
cp .env.example .env   # fill in EDGESERVE_URL, EDGESERVE_API_KEY, CA_CERT_LOC
```

| Variable | Purpose |
|---|---|
| `ARTIFACTS_URL` | Query service URL (default `https://artifacts.syncflow.live`; `--base-url` overrides) |
| `EDGESERVE_URL` | OpenAI-compatible edge LLM base URL(s), comma-separated, e.g. `https://<host>:8000/v1` |
| `EDGESERVE_API_KEY` | API key(s): one shared by every server, or one per URL |
| `CA_CERT_LOC` | CA certificate(s) for the servers' TLS: one shared, or one per URL |
| `EDGESERVE_MODEL` | Model used when neither `--model` nor the task names one |

### Multiple edge servers

List several servers and requests are sent to them in turn (round robin):

```bash
EDGESERVE_URL=https://jetson-1:8000/v1,https://jetson-2:8000/v1
EDGESERVE_API_KEY=key-1,key-2                       # or a single key for both
CA_CERT_LOC=./jetson-1-ca.crt,./jetson-2-ca.crt     # or a single file for both
```

- An empty entry (`key-1,`) means that server has no API key, or uses the system trust store for TLS.
- `sfmirror llm check` validates these settings without making any requests:
  - every URL is an http(s) URL with a host;
  - each list has one value or one per URL;
  - every certificate file exists.
- `run --task` validates them before it starts.
- A batch's LLM calls run concurrently, one request per server at a time, and results keep the batch's order.
- Each result records the `server` that answered it, including failed calls.

## CLI

```text
sfmirror [--base-url URL] [-v] <command>

  run                    follow sessions and hand mirrored events to a handler
  tasks list             packaged tasks
  tasks show NAME        a task's system prompt (--query for the query template)
  sessions latest|list   one-shot reads of the query service
  sessions wait ID       wait until a session appears in the query service
  llm check              validate the edge server settings (no requests)
  llm ping               one request to each edge server; prints replies and latency
```

`run` picks its handler from the flags:

| Flags | Handler |
|---|---|
| neither | prints one line per event (no artifact text) |
| `--out-dir DIR` | writes each raw event, with its artifacts, to `DIR/<session_id>.jsonl` |
| `--task NAME` | runs the task on each event and prints the result |
| `--task NAME --out-dir DIR` | runs the task and writes one result per line to `DIR/<session_id>.jsonl` |

Examples:

```bash
# Follow whatever session goes live, summarizing with the truck task
uv run sfmirror run --task truck --out-dir data/runs

# Follow a known session
uv run sfmirror run --session-id <SESSION_ID> --task truck

# The seeded test-session has no session record, so skip the wait
uv run sfmirror run --session-id test-session --no-wait

# Local server
uv run sfmirror --base-url http://localhost:3000 run --session-id test-session --no-wait
```

Other `run` flags:

| Flag | Default | Meaning |
|---|---|---|
| `--source` | `latest` | `latest`, `static` (implied by `--session-id`), or `syncflow` (not implemented yet) |
| `--batch-size` | 5 | Events per callback |
| `--flush-after` | 10s | Send a partial batch after this long |
| `--poll-interval` | 2m | Latest-session poll interval |
| `--wait-timeout` | 5m | Give up on a session that never appears (`0` waits forever) |
| `--status-interval` | 1m | How often to check whether a session has finished |
| `--max-sessions` | 4 | Sessions followed at once |
| `--model` | | Overrides the task's model |
| `--return-record` | off | Ask edgeserve for its full per-request record (adds `record`, with per-token steps; large) |

Durations accept `30`, `30s`, or `2m`. Ctrl-C and SIGTERM stop the client cleanly.

## Output

With `--out-dir DIR`, each session gets its own file, `DIR/<session_id>.jsonl`, and lines are appended as results arrive. A result line (`TaskResult` in `models.py`) has:

| Field | Meaning |
|---|---|
| `session_id`, `event_id`, `participant_id`, `start_ts`, `end_ts` | The mirrored query |
| `task`, `discourse` | The task and the `SPEAKER:DISCOURSE` text sent |
| `request_id` | `X-request-id` sent: the query's `packet_id`, or a fresh UUID for HTTP queries |
| `response` | Reply text (`null` on failure) |
| `server`, `latency_s`, `error` | Which edge server answered, client-side latency, failure message |
| `llm_response` | Full response body from edgeserve, or its error body when the call was rejected |

`llm_response` includes `id`, `choices`, `usage`, `request_id` and edgeserve's `metrics` summary (`queue_ms`, `prefill_ms`, `ttft_ms`, `decode_ms`, `e2e_ms`, `tpot_ms`, `itl_p50_ms`, `itl_p99_ms`, `prefill_tokens_per_s`, `decode_tokens_per_s`, `prefill_mfu`, `decode_mbu`, `energy_j`, `energy_per_output_token_mj`, `avg_power_w`, `batch_size`). With `--return-record` it also has `record`. See edgeserve's [METRICS.md](https://github.com/Surya-Rayala/edgeserve/blob/main/docs/METRICS.md) for definitions.

## Tasks

A task is a TOML file in `src/syncflow_artifacts_mirror/prompts/`, shipped as package data:

```toml
description = "One line shown by `sfmirror tasks list`"
model = "generic_prompt_reduced_vocab_model"   # optional
system = """System prompt."""
query = """{discourse}"""                       # must contain {discourse}; double literal braces
```

`{discourse}` is filled with `SPEAKER:DISCOURSE` lines built from the event's transcripts:
- Lines are ordered by speech start.
- Consecutive turns by the same speaker are merged.
- When the event spans more than one track, speaker labels get a track suffix (`S0T2`).

To try a prompt without adding it to the package, use `--task-file path.toml`.

## Using it as a library

```python
import asyncio
from syncflow_artifacts_mirror import Mirror
from syncflow_artifacts_mirror.query_service import QueryService
from syncflow_artifacts_mirror.sessions import LatestSessionSource


async def on_batch(session_id, events):  # events: list[MonitorEvent]
    for e in events:
        print(session_id, e["event"]["request"]["participant_id"], len(e["artifacts"]))


async def main():
    async with QueryService("https://artifacts.syncflow.live") as q:
        await Mirror(q, LatestSessionSource(q), on_batch).run()


asyncio.run(main())
```

## Development

```bash
uv run ruff check . && uv run ruff format --check . && uv run pytest
```

`data/` is gitignored. It holds local datasets (the 2026-10-20 transcripts and C2STEM summaries) and run outputs.
