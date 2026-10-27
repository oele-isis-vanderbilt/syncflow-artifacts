import asyncio
from types import SimpleNamespace

import httpx
import pytest

from syncflow_artifacts_mirror.errors import EdgeCallError, MirrorError
from syncflow_artifacts_mirror.handlers import LlmHandler
from syncflow_artifacts_mirror.llm import EdgePool
from syncflow_artifacts_mirror.settings import EdgeServer, validate_edge_servers
from syncflow_artifacts_mirror.tasks import load_task

# --- validation ---------------------------------------------------------------


def test_single_server():
    assert validate_edge_servers("https://a:8000/v1", "k", None) == [
        EdgeServer("https://a:8000/v1", "k", None)
    ]


def test_one_key_and_cert_are_shared(tmp_path):
    cert = tmp_path / "ca.crt"
    cert.write_text("x")
    servers = validate_edge_servers("https://a/v1, https://b/v1", "k", str(cert))
    assert [(s.url, s.api_key, s.ca_cert) for s in servers] == [
        ("https://a/v1", "k", str(cert)),
        ("https://b/v1", "k", str(cert)),
    ]


def test_per_server_values_and_empty_entries(tmp_path):
    cert = tmp_path / "b.crt"
    cert.write_text("x")
    servers = validate_edge_servers("https://a/v1,https://b/v1", "ka,", f",{cert}")
    assert [(s.api_key, s.ca_cert) for s in servers] == [("ka", None), (None, str(cert))]


def test_unset_url():
    with pytest.raises(MirrorError, match="EDGESERVE_URL is not set"):
        validate_edge_servers("  ", "k", None)


def test_reports_every_problem():
    with pytest.raises(MirrorError) as exc:
        validate_edge_servers("https://a/v1,,ftp://c", "k1,k2", "/nope/ca.crt")
    msg = str(exc.value)
    assert "entry 2 is not an http(s) URL" in msg
    assert "entry 3 is not an http(s) URL" in msg
    assert "EDGESERVE_API_KEY has 2 values but EDGESERVE_URL has 3" in msg
    assert "CA_CERT_LOC file not found: /nope/ca.crt" in msg


# --- pool ---------------------------------------------------------------------


class FakeClient:
    """AsyncOpenAI stand-in that replies with its server URL and tracks concurrency."""

    def __init__(self, server, stats, reply, delay=0.0, fail=False):
        self.server, self.stats, self.delay, self.fail = server, stats, delay, fail
        self.reply = reply
        self.chat = SimpleNamespace(completions=SimpleNamespace(create=self._create))

    async def _create(self, **kwargs):
        self.stats["in_flight"] += 1
        self.stats["peak"] = max(self.stats["peak"], self.stats["in_flight"])
        try:
            await asyncio.sleep(self.delay)
            if self.fail:
                raise httpx.ConnectError("down")
            return self.reply(self.server.url)
        finally:
            self.stats["in_flight"] -= 1

    async def close(self):
        self.stats["closed"] += 1


@pytest.fixture
def make_pool(edge_completion):
    def make(n, delay=0.0, fail=()):
        stats = {"in_flight": 0, "peak": 0, "closed": 0}
        servers = [EdgeServer(f"http://edge-{i}/v1", None, None) for i in range(n)]
        pool = EdgePool(
            servers,
            client_factory=lambda s: FakeClient(s, stats, edge_completion, delay, s.url in fail),
        )
        return pool, stats

    return make


def test_round_robin(make_pool):
    pool, stats = make_pool(3)

    async def go():
        return [(await pool.complete("m", "s", "u")).server for _ in range(7)]

    used = asyncio.run(go())
    assert used == [f"http://edge-{i % 3}/v1" for i in range(7)]
    asyncio.run(pool.aclose())
    assert stats["closed"] == 3


def test_in_flight_capped_at_one_per_server(make_pool):
    pool, stats = make_pool(2, delay=0.02)

    async def go():
        return await asyncio.gather(*(pool.complete("m", "s", "u") for _ in range(6)))

    replies = asyncio.run(go())
    assert stats["peak"] == 2
    assert sorted(r.server for r in replies) == ["http://edge-0/v1"] * 3 + ["http://edge-1/v1"] * 3


def test_pinned_server(make_pool):
    pool, _ = make_pool(3)
    assert asyncio.run(pool.complete("m", "s", "u", server=2)).server == "http://edge-2/v1"


def test_failure_names_the_server(make_pool):
    pool, _ = make_pool(2, fail={"http://edge-1/v1"})

    async def go():
        await pool.complete("m", "s", "u")
        await pool.complete("m", "s", "u")

    with pytest.raises(EdgeCallError) as exc:
        asyncio.run(go())
    assert exc.value.server == "http://edge-1/v1"


def test_handler_spreads_batch_and_keeps_order(make_event, tmp_path, make_pool):
    from syncflow_artifacts_mirror.handlers import SessionJsonlWriter

    pool, stats = make_pool(2, delay=0.02, fail={"http://edge-1/v1"})
    writer = SessionJsonlWriter(tmp_path)
    handler = LlmHandler(load_task("truck"), pool, "m", writer)
    events = [make_event(f"{i}-0") for i in range(4)]
    asyncio.run(handler("s", events))

    import json

    rows = [json.loads(line) for line in (tmp_path / "s.jsonl").read_text().splitlines()]
    assert [r["event_id"] for r in rows] == ["0-0", "1-0", "2-0", "3-0"]
    assert stats["peak"] == 2
    ok = [r for r in rows if r["error"] is None]
    bad = [r for r in rows if r["error"] is not None]
    assert {r["server"] for r in ok} == {"http://edge-0/v1"}
    assert {r["server"] for r in bad} == {"http://edge-1/v1"}
    assert len(ok) == len(bad) == 2
    assert all(r["llm_response"]["metrics"] for r in ok)
    assert all(r["llm_response"] is None for r in bad)  # connection errors have no body
