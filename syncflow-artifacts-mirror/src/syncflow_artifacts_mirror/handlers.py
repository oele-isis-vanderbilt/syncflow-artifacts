"""Built-in batch callbacks. Each is `async handler(session_id, events) -> None`."""

import asyncio
import json
import logging
import sys
import uuid
from pathlib import Path
from typing import TextIO

import openai

from .discourse import build_discourse
from .errors import EdgeCallError, MirrorError
from .llm import EdgePool
from .models import MonitorEvent, TaskResult
from .tasks import Task

log = logging.getLogger(__name__)


class SessionJsonlWriter:
    """Appends one JSON object per line to `<directory>/<session_id>.jsonl`.

    The file is opened and closed on every write: records are infrequent, partial runs keep
    their output, and nothing stays open after a session ends.
    """

    def __init__(self, directory: str | Path):
        self.directory = Path(directory)
        self.directory.mkdir(parents=True, exist_ok=True)

    def path(self, session_id: str) -> Path:
        """The file for `session_id`; rejects IDs that would escape the directory."""
        if not session_id or session_id in (".", "..") or "/" in session_id or "\\" in session_id:
            raise MirrorError(f"session id can't be used as a file name: {session_id!r}")
        return self.directory / f"{session_id}.jsonl"

    def write(self, session_id: str, record: object) -> None:
        """Append one record to the session's file."""
        with self.path(session_id).open("a", encoding="utf-8") as f:
            f.write(json.dumps(record, ensure_ascii=False) + "\n")


def describe(event: MonitorEvent) -> str:
    """One line about an event, without artifact text."""
    ev = event["event"]
    req = ev["request"]
    return (
        f"{event['id']} {req['participant_id']} [{req['start_ts']}..{req['end_ts']}] "
        f"via {ev['origin']['transport']} status={ev['status']} "
        f"artifacts={len(event['artifacts'])} missing={len(event['missing'])}"
    )


class PrintHandler:
    """Prints a summary line per event (no LLM)."""

    def __init__(self, out: TextIO = sys.stdout):
        self._out = out

    async def __call__(self, session_id: str, events: list[MonitorEvent]) -> None:
        print(f"[{session_id}] batch of {len(events)}", file=self._out)
        for event in events:
            print(f"  {describe(event)}", file=self._out, flush=True)


class JsonlHandler:
    """Writes every mirrored event, with its artifacts, to its session's JSONL file (no LLM)."""

    def __init__(self, writer: SessionJsonlWriter):
        self._writer = writer

    async def __call__(self, session_id: str, events: list[MonitorEvent]) -> None:
        for event in events:
            self._writer.write(session_id, {"session_id": session_id, **event})


class LlmHandler:
    """Runs a task with `model` on each event's transcripts; writes one `TaskResult` per event.

    With a writer, results go to the session's JSONL file; otherwise they're printed.

    Each call's `X-request-id` is the query's WebSocket `packet_id` when it has one
    (so edge logs line up with the client's request), else a fresh UUID.

    Events that failed or returned no transcript text are skipped. A batch's calls
    run concurrently through the pool, which sends them to the servers round robin
    and caps in-flight requests (one per server by default). Results keep event order.
    """

    def __init__(
        self,
        task: Task,
        pool: EdgePool,
        model: str,
        writer: SessionJsonlWriter | None = None,
        out: TextIO = sys.stdout,
    ):
        self._task = task
        self._pool = pool
        self._model = model
        self._writer = writer
        self._out = out

    async def __call__(self, session_id: str, events: list[MonitorEvent]) -> None:
        results = await asyncio.gather(*(self._run_one(session_id, e) for e in events))
        for result in results:
            if result is None:
                continue
            if self._writer is not None:
                self._writer.write(session_id, result)
            else:
                print(json.dumps(result, ensure_ascii=False, indent=2), file=self._out, flush=True)

    async def _run_one(self, session_id: str, event: MonitorEvent) -> TaskResult | None:
        req = event["event"]["request"]
        if event["event"]["status"] != 200:
            log.debug("skipping failed query session_id=%s event_id=%s", session_id, event["id"])
            return None
        discourse = build_discourse(event["artifacts"])
        if not discourse:
            log.debug("skipping empty query session_id=%s event_id=%s", session_id, event["id"])
            return None
        request_id = event["event"]["origin"]["packet_id"] or str(uuid.uuid4())
        result: TaskResult = {
            "session_id": session_id,
            "event_id": event["id"],
            "participant_id": req["participant_id"],
            "start_ts": req["start_ts"],
            "end_ts": req["end_ts"],
            "task": self._task.name,
            "request_id": request_id,
            "discourse": discourse,
            "response": None,
            "server": None,
            "latency_s": None,
            "error": None,
            "llm_response": None,
        }
        try:
            reply = await self._pool.complete(
                self._model,
                self._task.system,
                self._task.render(discourse),
                request_id=request_id,
            )
        except EdgeCallError as e:
            log.warning(
                "llm call failed session_id=%s event_id=%s request_id=%s participant=%s server=%s "
                "error=%s",
                session_id,
                event["id"],
                request_id,
                req["participant_id"],
                e.server,
                type(e.cause).__name__,
            )
            body = e.cause.body if isinstance(e.cause, openai.APIStatusError) else None
            result.update(
                server=e.server,
                error=f"{type(e.cause).__name__}: {e.cause}",
                llm_response=body if isinstance(body, dict) else None,
            )
            return result
        result.update(
            response=reply.raw,
            server=reply.server,
            latency_s=round(reply.latency_s, 3),
            llm_response=reply.body,
        )
        log.info(
            "llm result session_id=%s event_id=%s request_id=%s participant=%s server=%s "
            "latency_s=%.2f",
            session_id,
            event["id"],
            request_id,
            req["participant_id"],
            reply.server,
            reply.latency_s,
        )
        return result
