# Querying artifacts from Python over WebSocket

SyncFlow Artifacts stores the transcripts and other inference results produced in SyncFlow sessions. Besides `POST /api/artifacts`, it offers a WebSocket endpoint that lets you send many queries over one connection. This guide shows how to use it from Python.

| | |
|---|---|
| Base URL | `https://artifacts.syncflow.live` |
| WebSocket endpoint | `wss://artifacts.syncflow.live/api/artifacts/ws` |
| Python | 3.9+ with [`websockets`](https://websockets.readthedocs.io/) (`pip install websockets`) |
| Runnable example | [`examples/artifacts_ws.py`](examples/artifacts_ws.py) (`ArtifactsListener`) |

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
| `start_ts` | int or null | yes (may be null) | Inclusive lower bound, unix **milliseconds**, on the speech start (`track_timestamp_start_utc`, or `timestamp_utc` if missing) |
| `end_ts` | int or null | yes (may be null) | Inclusive upper bound, unix **milliseconds**, on the same time as `start_ts` |
| `delay_ms` | int | no | How long to wait before querying. Defaults to the server setting (250 ms) and is capped by the server's maximum (10 000 ms). |

### Success reply

```json
{ "type": "artifacts", "packet_id": "…", "artifacts": [ { … }, … ] }
```

`artifacts` has exactly the same content as the `POST /api/artifacts` response. A transcript artifact looks like this (abridged):

```json
{
  "session_id": "e92aa31e-…", "participant_id": "umesh",
  "participant_identity": "PA_umesh_livekit", "kind": "transcript",
  "topic": "agent-artifacts", "provider": "aws-transcribe",
  "timestamp_utc": "2026-09-23T18:12:06.178707Z",
  "transcript": "I", "is_final": false, "confidence": 0.0342,
  "audio_start_time": 291.75, "audio_end_time": 292.05,
  "words": [ { "word": "I", "start_time": 291.75, "end_time": 292.05, "confidence": 0.03 } ]
}
```

`participant_id` is the stable id that artifacts are stored and queried by. `participant_identity` is the publisher's raw LiveKit identity, included for debugging. It is `null` when the publisher didn't send it.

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

## Sending and receiving independently

Real clients usually send queries on their own schedule and handle replies as they arrive. For example, they poll every few seconds and update a display whenever results land. [`examples/artifacts_ws.py`](examples/artifacts_ws.py) provides `ArtifactsListener` for this. It runs one connection with two independent loops, each driven by a callback you supply:

| Callback | Called | Purpose |
|---|---|---|
| `send_queries(sender)` | once, as an async task | Send queries with `await sender.send(...)`, which returns the `packet_id` right away without waiting for the reply. Loop, sleep or react to anything you like. |
| `on_recv_message(message, request)` | for every reply, as it arrives | `message` is the reply (`type` `"artifacts"` or `"error"`). `request` is the query you sent with that `packet_id`, or `None` if the server could not read the frame. It can be a plain function or `async`. |

```python
import asyncio
from artifacts_ws import ArtifactsListener

SESSION, PARTICIPANT = "SESSION-ID", "PARTICIPANT-ID"


async def send_queries(sender):
    # Fire queries without waiting; replies go to on_recv_message.
    await sender.send(SESSION, PARTICIPANT, delay_ms=1000)
    await sender.send(SESSION, PARTICIPANT, delay_ms=0)


def on_recv_message(message, request):
    if message["type"] == "artifacts":
        print(message["packet_id"], len(message["artifacts"]), "artifacts")
    else:
        print(message["packet_id"], "error", message["status"], message["error"])


asyncio.run(ArtifactsListener(send_queries, on_recv_message,
                              base_url="https://artifacts.syncflow.live").run())
```

The `delay_ms=0` reply usually arrives first, even though it was sent second.

### When `run()` returns

- **Normal finish:** `send_queries` returns and every query it sent has been answered. If replies are still missing after `drain_timeout` seconds (default 30), `run()` returns anyway.
- **`listener.stop()`:** you can call it from either callback, or from anywhere else. Unanswered queries are dropped.
- **Errors:** an exception in `send_queries` or `on_recv_message`, or the connection dropping, stops both loops. The exception is raised from `run()`.

`sender.pending` gives the number of queries that have not been answered yet. You can use it in `send_queries` to slow down, for example to stay under the server's per-connection limits.

Run the example directly:

```bash
pip install websockets
python docs/examples/artifacts_ws.py <session_id> <participant_id>
# point at another server (e.g. local dev):
ARTIFACTS_URL=http://localhost:3000 python docs/examples/artifacts_ws.py <session_id> <participant_id>
```

## Following a live session

Each query returns **every** artifact in the time range. To follow a live session, the send loop polls for artifacts newer than the newest one seen so far, and the receive callback advances that point:

```python
import asyncio
from datetime import datetime

from artifacts_ws import ArtifactsListener


def score_ms(artifact) -> int:
    # The server orders and filters by speech start, falling back to publish time.
    ts = artifact.get("track_timestamp_start_utc") or artifact["timestamp_utc"]
    return int(datetime.fromisoformat(ts.replace("Z", "+00:00")).timestamp() * 1000)


async def follow(session_id, participant_id, interval=2.0):
    since = None  # newest artifact seen so far (ms), shared by both callbacks

    async def send_queries(sender):
        while True:
            await sender.send(session_id, participant_id, start_ts=since)
            await asyncio.sleep(interval)

    def on_recv_message(message, request):
        nonlocal since
        if message["type"] == "error":
            print("error", message["status"], message["error"])
            return
        for artifact in message["artifacts"]:
            print(artifact["timestamp_utc"], artifact["transcript"])
        if message["artifacts"]:
            # start_ts is inclusive, so step past the newest artifact.
            newest = max(score_ms(a) for a in message["artifacts"]) + 1
            since = max(since or 0, newest)

    await ArtifactsListener(send_queries, on_recv_message).run()  # runs until stopped or an error
```

Artifacts are ordered by when the speech started, not when they were published. A transcript can therefore arrive after a later poll has already moved past its start time. To avoid missing it, query from a little before `since` (e.g. `since - 5000`) and skip artifacts you have already seen.

Replies can arrive out of order, so `since` only ever moves forward (`max(...)`). Then a late reply to an older query can't make the loop fetch the same artifacts again. The server-side `delay_ms` already gives late artifacts time to arrive, so keep `interval` at or above your delay.

## Following the latest session

A long-running client often doesn't know the session ID in advance. It should start once a session begins. `GET /api/sessions/latest` returns the most recently started **active** session as a session record (`sessionId`, `status`, `startedAt`, …), or `404` when no session is active. Poll it every **2 minutes**. The response carries `Cache-Control: max-age=120` as a reminder.

The flow:
1. Poll until a session is active.
2. Open one WebSocket and query that session.
3. Keep polling. When a newer session appears, send the following queries with the new `session_id`. You don't need to reconnect: each request names its own session. If you stay on the old session instead, its queries come back empty once its data expires.

```python
import asyncio
import json
import urllib.error
import urllib.request

from artifacts_ws import BASE_URL, ArtifactsListener

POLL_INTERVAL_SECS = 120  # how often to check for a newer session


def latest_session_id():
    """ID of the latest active session, or None when no session is active."""
    try:
        with urllib.request.urlopen(f"{BASE_URL}/api/sessions/latest") as response:
            return json.load(response)["sessionId"]
    except urllib.error.HTTPError as e:
        if e.code == 404:
            return None
        raise


async def follow_latest(participant_id, query_interval=2.0):
    # 1. Wait for a session before opening the WebSocket.
    session_id = await asyncio.to_thread(latest_session_id)
    while session_id is None:
        await asyncio.sleep(POLL_INTERVAL_SECS)
        session_id = await asyncio.to_thread(latest_session_id)
    print("following", session_id)

    async def send_queries(sender):
        nonlocal session_id
        loop = asyncio.get_running_loop()
        next_poll = loop.time() + POLL_INTERVAL_SECS
        while True:
            # 3. Every 2 minutes, switch to a newer session if there is one.
            if loop.time() >= next_poll:
                next_poll = loop.time() + POLL_INTERVAL_SECS
                latest = await asyncio.to_thread(latest_session_id)
                if latest and latest != session_id:
                    print("switching to", latest)
                    session_id = latest
            # 2. Query the current session over the same connection.
            await sender.send(session_id, participant_id)
            await asyncio.sleep(query_interval)

    def on_recv_message(message, request):
        if message["type"] == "error":
            print("error", message["status"], message["error"])
            return
        print(request["session_id"], len(message["artifacts"]), "artifacts")

    await ArtifactsListener(send_queries, on_recv_message).run()
```

This sketch fetches the whole session on every query. Combine it with the `since` tracking from [Following a live session](#following-a-live-session) to fetch only new artifacts, and reset `since` to `None` when you switch sessions.

### Closing the connection

Close the WebSocket normally when you are done: call `listener.stop()`, or `await ws.close()` with a raw `websockets` connection. Leaving an `async with websockets.connect(...)` block closes it too. The server stops on the close frame and drops any queries it hasn't answered yet.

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

- **Keepalive:** the server pings every 30 s (`websocket.ping_interval_seconds`), and `websockets` answers automatically. `websockets` also sends its own ping every 20 s by default, which keeps the connection alive through load balancers that drop idle connections. Leave it on; it also detects a dead server.
- **Reconnects:** if `run()` raises `ConnectionClosed`, call `run()` again with backoff. Any query that had no reply is lost, so `send_queries` should start by sending whatever it still needs. Every request is a self-contained query, so re-sending is safe.
- **Timestamps:** `start_ts` and `end_ts` are unix **milliseconds**. Python's `time.time()` returns seconds, so multiply by 1000.
- **Authentication:** the endpoint currently requires none.
