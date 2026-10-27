import asyncio

import httpx
import pytest
from conftest import session_record

from syncflow_artifacts_mirror.errors import MirrorError
from syncflow_artifacts_mirror.query_service import QueryService
from syncflow_artifacts_mirror.sessions import (
    LatestSessionSource,
    StaticSessionSource,
    SyncFlowSessionSource,
)


def service(handler) -> QueryService:
    return QueryService("http://query.test", transport=httpx.MockTransport(handler))


def test_latest_none_on_404():
    async def go():
        async with service(lambda r: httpx.Response(404, json={"error": "No active session"})) as q:
            return await q.latest()

    assert asyncio.run(go()) is None


def test_latest_error_status():
    async def go():
        async with service(lambda r: httpx.Response(500, json={"error": "x"})) as q:
            await q.latest()

    with pytest.raises(MirrorError, match="500"):
        asyncio.run(go())


def test_wait_for_session_polls_the_redis_backed_list():
    calls = []

    def handler(request: httpx.Request) -> httpx.Response:
        calls.append(request.url.path)
        sessions = [session_record("s1", "queued")] if len(calls) >= 3 else []
        return httpx.Response(200, json=sessions)

    async def go():
        async with service(handler) as q:
            return await q.wait_for_session("s1", timeout=5, interval=0.01)

    record = asyncio.run(go())
    assert record["sessionId"] == "s1"
    assert calls == ["/api/sessions"] * 3


def test_wait_for_session_times_out():
    async def go():
        async with service(lambda r: httpx.Response(200, json=[])) as q:
            return await q.wait_for_session("s1", timeout=0.05, interval=0.01)

    assert asyncio.run(go()) is None


def test_is_finished():
    sessions = [session_record("live"), session_record("done", "stopped")]

    async def go():
        async with service(lambda r: httpx.Response(200, json=sessions)) as q:
            return [await q.is_finished(s) for s in ("live", "done", "expired")]

    assert asyncio.run(go()) == [False, True, True]


def test_latest_source_yields_each_session_once():
    latest = iter(["a", None, "a", "b", "b"])

    def handler(request: httpx.Request) -> httpx.Response:
        sid = next(latest, "b")
        if sid is None:
            return httpx.Response(404, json={"error": "No active session"})
        return httpx.Response(200, json=session_record(sid))

    async def go():
        seen = []
        async with service(handler) as q:
            async for sid in LatestSessionSource(q, interval=0).sessions():
                seen.append(sid)
                if len(seen) == 2:
                    return seen

    assert asyncio.run(go()) == ["a", "b"]


def test_static_source():
    async def go():
        return [s async for s in StaticSessionSource("x", "y").sessions()]

    assert asyncio.run(go()) == ["x", "y"]


def test_syncflow_source_not_implemented():
    async def go():
        async for _ in SyncFlowSessionSource().sessions():
            pass

    with pytest.raises(MirrorError, match="not implemented"):
        asyncio.run(go())
