import copy
import json
from pathlib import Path

import pytest

FIXTURES = Path(__file__).parent / "fixtures"


@pytest.fixture
def monitor_event() -> dict:
    """A fresh copy of a `type: "event"` frame for session `test-session`."""
    return json.loads((FIXTURES / "monitor_event.json").read_text())


@pytest.fixture
def edge_completion():
    """Build an edgeserve chat completion (with `metrics`), optionally with other reply text."""
    from openai.types.chat import ChatCompletion

    def make(content: str | None = None) -> ChatCompletion:
        body = json.loads((FIXTURES / "edge_completion.json").read_text())
        if content is not None:
            body["choices"][0]["message"]["content"] = content
        return ChatCompletion.model_validate(body)

    return make


@pytest.fixture
def make_event(monitor_event):
    """Build events from the fixture with a given stream id (and optional changes)."""

    def make(entry_id: str, **changes) -> dict:
        event = copy.deepcopy(monitor_event)
        event["id"] = entry_id
        event.update(changes)
        return event

    return make


def session_record(session_id: str, status: str = "running") -> dict:
    """A `SessionRecord` as `GET /api/sessions` returns it."""
    return {
        "sessionId": session_id,
        "status": status,
        "livekitServerUrl": "",
        "participantId": "",
        "participantName": None,
        "launchMode": "dispatcher",
        "startedAt": 1792073100000,
        "endedAt": None,
    }
