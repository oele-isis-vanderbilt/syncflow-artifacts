"""Built-in batch callbacks. Each is `async handler(session_id, events) -> None`."""

import asyncio
import json
import logging
import sys
from pathlib import Path
from typing import TextIO

from .discourse import build_discourse
from .errors import EdgeCallError
from .llm import EdgePool
from .models import MonitorEvent, TaskResult
from .tasks import Task

log = logging.getLogger(__name__)


class JsonlWriter:
    """Appends one JSON object per line and flushes, so partial runs keep their output."""

    def __init__(self, path: str | Path):
        self.path = Path(path)
        self.path.parent.mkdir(parents=True, exist_ok=True)
        self._file: TextIO = self.path.open("a", encoding="utf-8")

    def write(self, record: object) -> None:
        """Write one record."""
        self._file.write(json.dumps(record, ensure_ascii=False) + "\n")
        self._file.flush()

    def close(self) -> None:
        """Close the file."""
        self._file.close()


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
    """Writes every mirrored event, with its artifacts, to a JSONL file (no LLM)."""

    def __init__(self, writer: JsonlWriter):
        self._writer = writer

    async def __call__(self, session_id: str, events: list[MonitorEvent]) -> None:
        for event in events:
            self._writer.write({"session_id": session_id, **event})


class LlmHandler:
    """Runs a task with `model` on each event's transcripts; writes one `TaskResult` per event.

    Events that failed or returned no transcript text are skipped. A batch's calls
    run concurrently through the pool, which sends them to the servers round robin
    and caps in-flight requests (one per server by default). Results keep event order.
    """

    def __init__(
        self,
        task: Task,
        pool: EdgePool,
        model: str,
        writer: JsonlWriter | None = None,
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
                self._writer.write(result)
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
        result: TaskResult = {
            "session_id": session_id,
            "event_id": event["id"],
            "participant_id": req["participant_id"],
            "start_ts": req["start_ts"],
            "end_ts": req["end_ts"],
            "task": self._task.name,
            "discourse": discourse,
            "response": None,
            "server": None,
            "latency_s": None,
            "error": None,
        }
        try:
            reply = await self._pool.complete(
                self._model, self._task.system, self._task.render(discourse)
            )
        except EdgeCallError as e:
            log.warning(
                "llm call failed session_id=%s event_id=%s participant=%s server=%s error=%s",
                session_id,
                event["id"],
                req["participant_id"],
                e.server,
                type(e.cause).__name__,
            )
            result.update(server=e.server, error=f"{type(e.cause).__name__}: {e.cause}")
            return result
        result.update(response=reply.raw, server=reply.server, latency_s=round(reply.latency_s, 3))
        log.info(
            "llm result session_id=%s event_id=%s participant=%s server=%s latency_s=%.2f",
            session_id,
            event["id"],
            req["participant_id"],
            reply.server,
            reply.latency_s,
        )
        return result
