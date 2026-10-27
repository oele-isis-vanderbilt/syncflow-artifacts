import asyncio
import io
import json
import uuid
from types import SimpleNamespace

import httpx
import openai
import pytest

from syncflow_artifacts_mirror.errors import MirrorError
from syncflow_artifacts_mirror.handlers import (
    JsonlHandler,
    LlmHandler,
    PrintHandler,
    SessionJsonlWriter,
)
from syncflow_artifacts_mirror.llm import EdgePool
from syncflow_artifacts_mirror.settings import EdgeServer
from syncflow_artifacts_mirror.tasks import load_task


class FakeLlm:
    """Stands in for AsyncOpenAI: records calls, replies with the edgeserve fixture response."""

    def __init__(self, reply=None, error=None):
        self.calls = []
        self.reply, self.error = reply, error
        self.chat = SimpleNamespace(completions=SimpleNamespace(create=self._create))

    async def _create(self, **kwargs):
        self.calls.append(kwargs)
        if self.error is not None:
            raise self.error
        return self.reply


def one_server_pool(llm):
    return EdgePool([EdgeServer("http://edge-a/v1", None, None)], client_factory=lambda s: llm)


def read_jsonl(path):
    return [json.loads(line) for line in path.read_text().splitlines()]


def test_llm_handler_writes_one_result_per_event(tmp_path, make_event, edge_completion):
    failed = make_event("2-0")
    failed["event"]["status"] = 500
    empty = make_event("3-0", artifacts=[])
    writer = SessionJsonlWriter(tmp_path)
    llm = FakeLlm(edge_completion())
    handler = LlmHandler(load_task("truck"), one_server_pool(llm), "edge-model", writer)

    asyncio.run(handler("test-session", [make_event("1-0"), failed, empty]))

    lines = read_jsonl(tmp_path / "test-session.jsonl")
    assert len(lines) == 1 and len(llm.calls) == 1
    result = lines[0]
    assert result["event_id"] == "1-0"
    assert result["participant_id"] == "ssmv2601"
    assert result["response"] == "They set the speed."
    assert "parsed" not in result
    assert result["error"] is None
    assert result["server"] == "http://edge-a/v1"
    call = llm.calls[0]
    assert call["model"] == "edge-model"
    assert call["messages"][1]["content"] == result["discourse"]
    assert call["extra_headers"]["X-request-id"] == "6f1c2b9e-1d2a-4c3b-9a8f-0e1d2c3b4a59"
    assert result["request_id"] == "6f1c2b9e-1d2a-4c3b-9a8f-0e1d2c3b4a59"
    assert result["llm_response"] == edge_completion().model_dump(mode="json")
    assert result["llm_response"]["metrics"]["ttft_ms"] == 181.0
    assert result["llm_response"]["request_id"] == result["request_id"]
    assert "extra_body" not in call


def test_results_go_to_one_file_per_session(tmp_path, make_event, edge_completion):
    writer = SessionJsonlWriter(tmp_path / "runs")
    handler = LlmHandler(
        load_task("truck"), one_server_pool(FakeLlm(edge_completion())), "m", writer
    )

    async def go():
        await handler("s1", [make_event("1-0")])
        await handler("s2", [make_event("1-0")])
        await handler("s1", [make_event("2-0")])

    asyncio.run(go())
    assert sorted(p.name for p in (tmp_path / "runs").iterdir()) == ["s1.jsonl", "s2.jsonl"]
    assert [r["event_id"] for r in read_jsonl(tmp_path / "runs" / "s1.jsonl")] == ["1-0", "2-0"]
    assert [r["session_id"] for r in read_jsonl(tmp_path / "runs" / "s2.jsonl")] == ["s2"]


@pytest.mark.parametrize("bad", ["../x", "a/b", "..", ""])
def test_session_writer_rejects_unsafe_ids(tmp_path, bad):
    with pytest.raises(MirrorError, match="file name"):
        SessionJsonlWriter(tmp_path).write(bad, {})


def test_rejected_call_keeps_the_error_body(tmp_path, make_event):
    body = {"error": {"code": "context_length", "message": "prompt has 1491 tokens"}}
    request = httpx.Request("POST", "http://edge-a/v1/chat/completions")
    error = openai.BadRequestError(
        "too long", response=httpx.Response(400, request=request), body=body
    )
    writer = SessionJsonlWriter(tmp_path)
    handler = LlmHandler(load_task("truck"), one_server_pool(FakeLlm(error=error)), "m", writer)

    asyncio.run(handler("s", [make_event("1-0")]))

    (result,) = read_jsonl(tmp_path / "s.jsonl")
    assert result["error"].startswith("BadRequestError")
    assert result["llm_response"] == body
    assert result["response"] is None


def test_return_record_is_requested_only_when_enabled(make_event, edge_completion):
    llm = FakeLlm(edge_completion())
    pool = EdgePool(
        [EdgeServer("http://edge-a/v1", None, None)],
        client_factory=lambda s: llm,
        return_record=True,
    )
    handler = LlmHandler(load_task("truck"), pool, "m", out=io.StringIO())
    asyncio.run(handler("s", [make_event("1-0")]))
    assert llm.calls[0]["extra_body"] == {"return_record": True}


def test_llm_handler_uses_fresh_request_id_without_packet_id(make_event, edge_completion):
    http_event = make_event("1-0")
    http_event["event"]["origin"].update(transport="http", packet_id=None)
    llm = FakeLlm(edge_completion())
    out = io.StringIO()

    handler = LlmHandler(load_task("truck"), one_server_pool(llm), "edge-model", out=out)
    asyncio.run(handler("s", [http_event]))

    sent = llm.calls[0]["extra_headers"]["X-request-id"]
    assert str(uuid.UUID(sent)) == sent
    assert json.loads(out.getvalue())["request_id"] == sent


def test_jsonl_handler_keeps_raw_events(tmp_path, make_event):
    asyncio.run(JsonlHandler(SessionJsonlWriter(tmp_path))("test-session", [make_event("1-0")]))
    record = json.loads((tmp_path / "test-session.jsonl").read_text())
    assert record["session_id"] == "test-session"
    assert len(record["artifacts"]) == 2


def test_print_handler_omits_transcript_text(make_event):
    out = io.StringIO()
    asyncio.run(PrintHandler(out)("test-session", [make_event("1-0")]))
    text = out.getvalue()
    assert "1-0 ssmv2601" in text and "artifacts=2" in text
    assert "truck" not in text
