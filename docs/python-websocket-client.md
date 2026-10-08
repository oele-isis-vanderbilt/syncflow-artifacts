# Querying artifacts from Python over WebSocket

SyncFlow Artifacts stores the transcripts and other inference results produced in SyncFlow sessions. Besides `POST /api/artifacts`, it offers a WebSocket endpoint that lets you send many queries over one connection. This guide shows how to use it from Python.

| | |
|---|---|
| Base URL | `https://artifacts.syncflow.live` |
| WebSocket endpoint | `wss://artifacts.syncflow.live/api/artifacts/ws` |
| Python | 3.9+ with [`websockets`](https://websockets.readthedocs.io/) (`pip install websockets`) |
| Runnable example | [`examples/artifacts_ws.py`](examples/artifacts_ws.py) |

## How it works

1. You open one WebSocket connection.
2. Each message you send is an artifact query plus a `packet_id` (a UUID you generate).
3. The server waits a short delay (250 ms by default, so artifacts still in flight can be stored), then runs the query.
4. It replies with the matching artifacts and the same `packet_id`.

You can send many requests without waiting for replies. Replies can arrive **out of order** (a request with a shorter delay can finish first), so always match replies to requests by `packet_id`.

## Quick start

```python
import asyncio
import json
import uuid

import websockets

URL = "wss://artifacts.syncflow.live/api/artifacts/ws"


async def main():
    async with websockets.connect(URL, max_size=None) as ws:
        packet_id = str(uuid.uuid4())
        await ws.send(json.dumps({
            "packet_id": packet_id,
            "kind": "transcript",
            "session_id": "YOUR-SESSION-ID",
            "participant_id": "YOUR-PARTICIPANT-ID",
            "start_ts": None,   # optional, unix ms
            "end_ts": None,     # optional, unix ms
        }))

        reply = json.loads(await ws.recv())
        assert reply["packet_id"] == packet_id
        if reply["type"] == "error":
            raise RuntimeError(f"{reply['status']}: {reply['error']}")

        for artifact in reply["artifacts"]:
            print(artifact["timestamp_utc"], artifact["transcript"])


asyncio.run(main())
```

`max_size=None` removes the client's 1 MiB message limit. Replies for long sessions can be larger than that.

To find session IDs, call `GET https://artifacts.syncflow.live/api/sessions`. Each session record includes `sessionId` and `participantId`.

## Message reference

### Request (client → server)

| Field | Type | Required | Notes |
|---|---|---|---|
| `packet_id` | string (UUID) | yes | Must be a valid UUID; it is echoed back in the reply |
| `kind` | string | yes | Artifact kind, e.g. `"transcript"` |
| `session_id` | string | yes | SyncFlow session ID |
| `participant_id` | string | yes | Participant whose artifacts you want |
| `start_ts` | int or null | yes (may be null) | Inclusive lower bound, unix **milliseconds** |
| `end_ts` | int or null | yes (may be null) | Inclusive upper bound, unix **milliseconds** |
| `delay_ms` | int | no | How long to wait before querying. Defaults to the server setting (250 ms) and is capped by the server's maximum (10 000 ms). |

### Success reply

```json
{ "type": "artifacts", "packet_id": "…", "artifacts": [ { … }, … ] }
```

`artifacts` has exactly the same content as the `POST /api/artifacts` response. A transcript artifact looks like this (abridged):

```json
{
  "session_id": "e92aa31e-…", "participant_id": "umesh", "kind": "transcript",
  "topic": "agent-artifacts", "provider": "aws-transcribe",
  "timestamp_utc": "2026-09-23T18:12:06.178707Z",
  "transcript": "I", "is_final": false, "confidence": 0.0342,
  "audio_start_time": 291.75, "audio_end_time": 292.05,
  "words": [ { "word": "I", "start_time": 291.75, "end_time": 292.05, "confidence": 0.03 } ]
}
```

### Error reply

```json
{ "type": "error", "packet_id": "…" | null, "status": 400, "error": "…" }
```

| `status` | Meaning | What to do |
|---|---|---|
| 400 | Malformed message (bad JSON, missing field, invalid UUID or session ID) | Fix the request. `packet_id` is `null` if it couldn't be read. |
| 429 | This connection's request queue is full | Back off and retry, slow down, or spread requests over more connections |
| 5xx | Server or Redis problem (details are hidden) | Retry later |

The connection stays open after an error reply. If the connection closes, any request still waiting for a reply is lost and must be re-sent.

## A reusable client

Most programs send many queries, often concurrently. [`examples/artifacts_ws.py`](examples/artifacts_ws.py) contains `ArtifactsClient`, which does the following:

- keeps one connection open,
- reads replies in a background task,
- resolves one `asyncio.Future` per `packet_id`,
- raises an error on error replies, timeouts and closed connections.

```python
from artifacts_ws import ArtifactsClient

async with ArtifactsClient("https://artifacts.syncflow.live") as client:
    artifacts = await client.query("SESSION-ID", "PARTICIPANT-ID")

    # Concurrent requests on one connection
    a, b = await asyncio.gather(
        client.query("SESSION-ID", "PARTICIPANT-A", delay_ms=1000),
        client.query("SESSION-ID", "PARTICIPANT-B", delay_ms=0),
    )
```

Run it directly:

```bash
pip install websockets
python docs/examples/artifacts_ws.py <session_id> <participant_id>
# point at another server (e.g. local dev):
ARTIFACTS_URL=http://localhost:3000 python docs/examples/artifacts_ws.py <session_id> <participant_id>
```

## Following a live session

Each query returns **every** artifact in the time range. To follow a live session without fetching the same artifacts again, ask only for artifacts newer than the last one you have seen:

```python
from datetime import datetime


def to_ms(timestamp_utc: str) -> int:
    return int(datetime.fromisoformat(timestamp_utc.replace("Z", "+00:00")).timestamp() * 1000)


async def follow(client, session_id, participant_id, interval=2.0):
    since = None
    while True:
        artifacts = await client.query(session_id, participant_id, start_ts=since)
        for artifact in artifacts:
            print(artifact["timestamp_utc"], artifact["transcript"])
        if artifacts:
            # start_ts is inclusive, so step past the newest artifact we have.
            since = max(to_ms(a["timestamp_utc"]) for a in artifacts) + 1
        await asyncio.sleep(interval)
```

The server-side `delay_ms` already gives late artifacts time to arrive. Keep the polling interval at or above your delay.

## Limits and throughput

These are the server defaults. They are set in the `[websocket]` section of the server's `config.toml`.

| Setting | Default | Effect |
|---|---|---|
| `delay_ms` | 250 | Delay used when a request has no `delay_ms` |
| `max_delay_ms` | 10 000 | Larger `delay_ms` values are capped to this |
| `queue_capacity` | 64 | Requests waiting per connection; beyond this you get `429` |
| `max_in_flight` | 16 | Requests processed at once per connection |

A request occupies a slot for its whole delay. So one connection can sustain roughly `(queue_capacity + max_in_flight) / delay` requests per second:

- **250 ms delay:** about 320/s.
- **5 s delay:** about 16/s.

For high rates with long delays, open several connections and spread requests across them, or ask for the server limits to be raised. The limits are per connection.

## Tips

- **Keepalive:** `websockets` sends a ping every 20 s by default. That keeps the connection alive through load balancers that drop idle connections. Leave it on.
- **Reconnects:** on `ConnectionClosed`, reconnect with backoff and re-send any requests that had no reply. Every request is a self-contained query, so re-sending is safe.
- **Timestamps:** `start_ts` and `end_ts` are unix **milliseconds**. Python's `time.time()` returns seconds, so multiply by 1000.
- **Authentication:** the endpoint currently requires none.
