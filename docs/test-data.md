# Test data

`syncflow-artifacts seed` writes generated transcript artifacts to Redis **with no TTL**, so a
fixed test session is always available to query. Use it to try the HTTP and WebSocket APIs
without a live SyncFlow session.

## What gets written

| | Default |
|---|---|
| Session ID | `test-session` |
| Participants | `ssmv2601` … `ssmv2610` (10) |
| Artifacts per participant | 90–100 transcripts (950 in total with the default seed) |
| Session start | `2026-10-15T14:00:00Z` |
| Expiry | none (`TTL` = -1) |

Each transcript is a sentence of 3–14 common English words with per-word timings. Participants
join within the first 3 minutes; words take 0.2–0.55 s and utterances are 1.5–20 s apart, so
each participant's stream covers roughly 20–30 minutes.

Keys follow the normal layout (see the README):

```
{session:test-session}:idx:transcript:ssmv2601                ZSET, scored by timestamp (ms)
{session:test-session}:artifact:transcript:ssmv2601:seed-0001  JSON
```

The session ID is used inside the `{session:<id>}` hash tag, so it can't itself contain `{` or `}`.

Reruns are idempotent: the same `--rng-seed` produces the same data with the same keys, which
are overwritten in place; afterwards any other transcripts of those participants in the session
are removed. The data stays queryable while a reseed runs. Only the artifacts are written; the
session does not show up in `GET /api/sessions`.

## Running it

### Staging (on orchestrator start)

Staging ElastiCache is only reachable inside the VPC, so the seed runs like a migration in the
orchestrator's ECS container. The deploy workflow (`.github/workflows/ecs-deploy.yaml`) sets the
orchestrator command to:

```sh
printf '%s' "$CONFIG_TOML" > /app/config.toml \
  && syncflow-artifacts seed \
  && exec syncflow-artifacts orchestrator
```

So every deploy or restart of the orchestrator reseeds `test-session` with the defaults. If the
seed fails (for example, Redis is unreachable), the orchestrator does not start and ECS retries
the task; the error is in the orchestrator's CloudWatch logs.

### Locally, or from inside the VPC

The command uses the `[redis]` section of `config.toml` (or `APP__REDIS__*` env vars).

```bash
cargo run -- seed
cargo run -- seed --session-id test-session \
  --participants ssmv2601,ssmv2602 \
  --start 2026-10-15T14:00:00Z \
  --rng-seed 42
```

With the Docker image: `docker run --rm -v $PWD/config.toml:/app/config.toml <image> syncflow-artifacts seed`.

To remove the data: `redis-cli --scan --pattern '{session:test-session}:*' | xargs redis-cli del`
(keys share one slot, so a multi-key `DEL` works on ElastiCache Serverless too).

## Querying it

### Web UI

Open **Test data** on the sessions page (`/web/test-data`). The session is fixed to
`test-session` and no SyncFlow details are loaded. Pick a participant, optionally set a time
range, and query. **WebSocket console** (`/web/test-data/ws`) sends the same query over the
WebSocket, with the usual delay and burst options.

### Watching queries live

**Monitor** (`/web/test-data/monitor`) shows every query made against `test-session` as it is
served, from any client and any replica. It opens in a new tab from the test data pages, so you
can send traffic in one tab and watch it in the other.

- Each row is a client: one per WebSocket connection (`127.0.0.1 · ws 3f2a`) and one per IP for
  HTTP (`127.0.0.1 · http`). A second console tab gets its own row.
- Dots are placed by the time the query was served. Dots in the primary color are WebSocket
  queries, the secondary color is HTTP, and red means the query failed.
- Zoom sets how many recent requests fill the view (10 up to all). The slider scrolls back, and
  **Follow live** jumps to the newest.
- Click a dot, or use the left and right arrow keys, to see the mirrored packet as JSON: the
  request, client, replica, latency and the exact artifacts it returned.
- Only queries made after the page connects appear. Reloading starts empty.

A query for a participant with no data still shows up, with 0 artifacts, so the monitor works
before `seed` has run.

### Request format

Both endpoints take the same query. `start_ts` and `end_ts` are optional Unix milliseconds,
inclusive, matched against each transcript's `track_timestamp_start_utc` (or `timestamp_utc`
when that is missing). Results are in that time order.

```json
{
  "kind": "transcript",
  "session_id": "test-session",
  "participant_id": "ssmv2601",
  "start_ts": 1792073100000,
  "end_ts": 1792073400000
}
```

`1792073100000` and `1792073400000` are 14:05 and 14:10 UTC on 2026-10-15. Omit both to get a
participant's whole stream.

### HTTP

```bash
curl -s -X POST https://artifacts.syncflow.live/api/artifacts \
  -H 'content-type: application/json' \
  -d '{"kind":"transcript","session_id":"test-session","participant_id":"ssmv2601",
       "start_ts":1792073100000,"end_ts":1792073400000}' \
  | jq '.[] | {timestamp_utc, transcript}'
```

Locally, use `http://localhost:3000/api/artifacts`.

The response is a JSON array of artifacts:

```json
[
  {
    "session_id": "test-session",
    "topic": "agent-artifacts",
    "kind": "transcript",
    "provider": "aws-transcribe",
    "timestamp_utc": "2026-10-15T14:05:02.417Z",
    "participant_id": "ssmv2601",
    "participant_identity": "ssmv2601",
    "track_id": "TR_...",
    "room_name": "test-session",
    "audio_start_time": 151.204,
    "audio_end_time": 154.873,
    "track_timestamp_start": 151204000.0,
    "track_timestamp_end": 154873000.0,
    "track_timestamp_start_utc": "2026-10-15T14:04:58.181Z",
    "track_timestamp_end_utc": "2026-10-15T14:05:01.850Z",
    "transcript": "We think the water graph should change.",
    "confidence": 0.912,
    "is_final": true,
    "language_code": "en-US",
    "detected_language": null,
    "speaker_label": "spk_0",
    "channel": null,
    "words": [{ "word": "We", "start_time": 151.204, "end_time": 151.53, "confidence": 0.934 }]
  }
]
```

(Values above are illustrative; the generated text is random combinations of common words.)

### WebSocket

Send the same query plus a `packet_id` (a UUID you choose) and, optionally, `delay_ms`. Each
reply carries the request's `packet_id`; replies can arrive out of order.

With [websocat](https://github.com/vi/websocat):

```bash
websocat wss://artifacts.syncflow.live/api/artifacts/ws
{"packet_id":"6f1c2b9e-1d2a-4c3b-9a8f-0e1d2c3b4a59","kind":"transcript","session_id":"test-session","participant_id":"ssmv2601","start_ts":1792073100000,"end_ts":1792073400000}
```

Reply:

```json
{ "type": "artifacts", "packet_id": "6f1c2b9e-1d2a-4c3b-9a8f-0e1d2c3b4a59", "artifacts": [ ... ] }
```

Errors come back as `{"type":"error","packet_id":...,"status":400,"error":"..."}`.

With Python (`pip install websockets`), querying every test participant over one connection:

```python
import asyncio, json, uuid
import websockets

URL = "wss://artifacts.syncflow.live/api/artifacts/ws"  # ws://localhost:3000/api/artifacts/ws locally


async def main():
    async with websockets.connect(URL, max_size=None) as ws:
        pending = {}
        for n in range(2601, 2611):
            packet_id = str(uuid.uuid4())
            pending[packet_id] = f"ssmv{n}"
            await ws.send(json.dumps({
                "packet_id": packet_id,
                "kind": "transcript",
                "session_id": "test-session",
                "participant_id": f"ssmv{n}",
                "start_ts": 1792073100000,
                "end_ts": 1792073400000,
            }))

        while pending:
            reply = json.loads(await ws.recv())
            participant = pending.pop(reply["packet_id"])
            if reply["type"] == "error":
                print(participant, "error", reply["status"], reply["error"])
            else:
                print(participant, len(reply["artifacts"]), "transcripts")


asyncio.run(main())
```

See [python-websocket-client.md](python-websocket-client.md) for the full WebSocket protocol.
