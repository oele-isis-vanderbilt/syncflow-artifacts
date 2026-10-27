import asyncio
import io
import json
from types import SimpleNamespace

from syncflow_artifacts_mirror.handlers import JsonlHandler, JsonlWriter, LlmHandler, PrintHandler
from syncflow_artifacts_mirror.llm import EdgePool
from syncflow_artifacts_mirror.settings import EdgeServer
from syncflow_artifacts_mirror.tasks import load_task


class FakeLlm:
    """Stands in for AsyncOpenAI: records calls, replies with a fixed summary."""

    def __init__(self):
        self.calls = []
        self.chat = SimpleNamespace(completions=SimpleNamespace(create=self._create))

    async def _create(self, **kwargs):
        self.calls.append(kwargs)
        content = "They set the speed."
        return SimpleNamespace(choices=[SimpleNamespace(message=SimpleNamespace(content=content))])


def test_llm_handler_writes_one_result_per_event(tmp_path, make_event):
    failed = make_event("2-0")
    failed["event"]["status"] = 500
    empty = make_event("3-0", artifacts=[])
    writer = JsonlWriter(tmp_path / "out.jsonl")
    llm = FakeLlm()
    pool = EdgePool([EdgeServer("http://edge-a/v1", None, None)], client_factory=lambda s: llm)
    handler = LlmHandler(load_task("truck"), pool, "edge-model", writer)

    asyncio.run(handler("test-session", [make_event("1-0"), failed, empty]))
    writer.close()

    lines = [json.loads(line) for line in (tmp_path / "out.jsonl").read_text().splitlines()]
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
    assert "X-request-id" in call["extra_headers"]


def test_jsonl_handler_keeps_raw_events(tmp_path, make_event):
    writer = JsonlWriter(tmp_path / "events.jsonl")
    asyncio.run(JsonlHandler(writer)("test-session", [make_event("1-0")]))
    writer.close()
    record = json.loads((tmp_path / "events.jsonl").read_text())
    assert record["session_id"] == "test-session"
    assert len(record["artifacts"]) == 2


def test_print_handler_omits_transcript_text(make_event):
    out = io.StringIO()
    asyncio.run(PrintHandler(out)("test-session", [make_event("1-0")]))
    text = out.getvalue()
    assert "1-0 ssmv2601" in text and "artifacts=2" in text
    assert "truck" not in text
