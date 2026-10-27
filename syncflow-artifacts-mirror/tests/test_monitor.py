import asyncio
import json
from contextlib import asynccontextmanager

import httpx
from conftest import session_record
from websockets.asyncio.server import serve

from syncflow_artifacts_mirror.monitor import MonitorFollower, monitor_ws_url
from syncflow_artifacts_mirror.query_service import QueryService
from syncflow_artifacts_mirror.runner import Mirror, MirrorOptions
from syncflow_artifacts_mirror.sessions import StaticSessionSource


@asynccontextmanager
async def monitor_server(frames: list):
    """A fake `/api/monitor/ws` that sends `frames` to each client, then stays open."""
    paths = []

    async def handler(ws):
        paths.append(ws.request.path)
        for frame in frames:
            await ws.send(frame if isinstance(frame, str) else json.dumps(frame))
        await ws.wait_closed()

    async with serve(handler, "127.0.0.1", 0) as server:
        port = server.sockets[0].getsockname()[1]
        yield f"http://127.0.0.1:{port}", paths


def test_ws_url():
    assert monitor_ws_url("https://a.b/", "s 1") == "wss://a.b/api/monitor/ws?session_id=s%201"
    assert monitor_ws_url("http://localhost:3000", "s") == (
        "ws://localhost:3000/api/monitor/ws?session_id=s"
    )


def test_batches_dedupes_and_flushes(make_event):
    frames = [
        make_event("100-0"),
        make_event("100-1"),
        make_event("100-1"),  # duplicate
        "not json",
        {"type": "lagged", "missed": 3},
        make_event("99-0"),  # older than seen
        make_event("101-0"),  # partial batch: flushed by flush_after
    ]
    batches = []
    got_all = asyncio.Event()

    async def on_batch(session_id, events):
        batches.append((session_id, [e["id"] for e in events]))
        if sum(len(b) for _, b in batches) == 3:
            got_all.set()

    async def go():
        async with monitor_server(frames) as (base, paths):
            follower = MonitorFollower(
                base, "test-session", on_batch, batch_size=2, flush_after=0.1
            )
            stop = asyncio.Event()
            task = asyncio.create_task(follower.run(stop))
            await asyncio.wait_for(got_all.wait(), 5)
            stop.set()
            await asyncio.wait_for(task, 5)
            return follower, paths

    follower, paths = asyncio.run(go())
    assert batches == [("test-session", ["100-0", "100-1"]), ("test-session", ["101-0"])]
    assert follower.lagged == 3
    assert follower.delivered == 3
    assert paths == ["/api/monitor/ws?session_id=test-session"]


def test_buffer_drops_oldest_when_full(make_event):
    follower = MonitorFollower("http://x", "s", None, batch_size=1, max_buffer=2)  # type: ignore[arg-type]
    for i in range(4):
        follower._push(make_event(f"{i}-0"))
    assert [e["id"] for e in follower._buffer] == ["2-0", "3-0"]
    assert follower.dropped == 2


def test_callback_error_does_not_stop_follower(make_event):
    seen = []
    done = asyncio.Event()

    async def on_batch(session_id, events):
        seen.append(events[0]["id"])
        if len(seen) == 1:
            raise RuntimeError("boom")
        done.set()

    async def go():
        async with monitor_server([make_event("1-0"), make_event("2-0")]) as (base, _):
            follower = MonitorFollower(base, "s", on_batch, batch_size=1)
            task = asyncio.create_task(follower.run())
            await asyncio.wait_for(done.wait(), 5)
            task.cancel()
            await asyncio.gather(task, return_exceptions=True)

    asyncio.run(go())
    assert seen == ["1-0", "2-0"]


def test_mirror_waits_follows_and_stops_when_session_finishes(make_event):
    """End to end: wait for the record, follow the monitor, stop once the status is `stopped`."""
    lists = 0

    def sessions(request: httpx.Request) -> httpx.Response:
        nonlocal lists
        lists += 1
        status = {1: None, 2: "running"}.get(lists, "stopped")
        return httpx.Response(200, json=[session_record("s1", status)] if status else [])

    batches = []

    async def on_batch(session_id, events):
        batches.append((session_id, [e["id"] for e in events]))

    async def go():
        async with monitor_server([make_event("1-0"), make_event("2-0")]) as (base, _):
            query = QueryService(base, transport=httpx.MockTransport(sessions))
            opts = MirrorOptions(
                wait_interval=0.01, status_interval=0.3, batch_size=5, flush_after=0.05
            )
            async with query:
                await asyncio.wait_for(
                    Mirror(query, StaticSessionSource("s1"), on_batch, opts).run(), 5
                )

    asyncio.run(go())
    assert batches == [("s1", ["1-0", "2-0"])]
    assert lists >= 3  # two waits, then at least one status check
