"""Follow `/api/monitor/ws` for one session and hand batches of events to a callback.

The receive loop only parses frames and appends them to a bounded local deque, so
the socket never falls behind; a worker pops batches and awaits the callback.
Slow callbacks (LLM calls) back up here, not in the server's broadcast buffer.
The monitor has no replay: events served while disconnected are lost.
"""

import asyncio
import json
import logging
from collections import deque
from collections.abc import Awaitable, Callable
from urllib.parse import quote

from websockets.asyncio.client import connect
from websockets.exceptions import InvalidStatus, WebSocketException

from .models import MonitorEvent

log = logging.getLogger(__name__)

#: Callback for a batch of events: `await on_batch(session_id, events)`.
OnBatch = Callable[[str, list[MonitorEvent]], Awaitable[None]]


def monitor_ws_url(base_url: str, session_id: str) -> str:
    """https://host -> wss://host/api/monitor/ws?session_id=… (http -> ws)."""
    scheme, rest = base_url.rstrip("/").split("://", 1)
    ws_scheme = "wss" if scheme == "https" else "ws"
    return f"{ws_scheme}://{rest}/api/monitor/ws?session_id={quote(session_id, safe='')}"


def _stream_id(entry_id: str) -> tuple[int, int] | None:
    """Parse a Redis stream ID `ms-seq` for ordering; None if malformed."""
    ms, _, seq = entry_id.partition("-")
    try:
        return int(ms), int(seq or 0)
    except ValueError:
        return None


async def _wait_any(*events: asyncio.Event, timeout: float | None = None) -> None:
    """Return when any event is set or the timeout passes."""
    waiters = [asyncio.ensure_future(e.wait()) for e in events]
    try:
        await asyncio.wait(waiters, timeout=timeout, return_when=asyncio.FIRST_COMPLETED)
    finally:
        for w in waiters:
            w.cancel()


class MonitorFollower:
    """Mirrors one session's query traffic into batches.

    A batch is emitted when `batch_size` events are buffered, or `flush_after`
    seconds after the first buffered event, whichever comes first. When the
    buffer holds `max_buffer` events the oldest are dropped (counted in `dropped`).
    """

    def __init__(
        self,
        base_url: str,
        session_id: str,
        on_batch: OnBatch,
        *,
        batch_size: int = 5,
        flush_after: float = 10.0,
        max_buffer: int = 10_000,
        max_backoff: float = 30.0,
    ):
        if batch_size < 1 or max_buffer < batch_size:
            raise ValueError("need 1 <= batch_size <= max_buffer")
        self.url = monitor_ws_url(base_url, session_id)
        self.session_id = session_id
        self._on_batch = on_batch
        self._batch_size = batch_size
        self._flush_after = flush_after
        self._max_backoff = max_backoff
        self._buffer: deque[MonitorEvent] = deque()
        self._max_buffer = max_buffer
        self._has_data = asyncio.Event()
        self._last_id: tuple[int, int] | None = None
        #: Events dropped locally because the buffer was full.
        self.dropped = 0
        #: Events the server skipped for us (`lagged` frames).
        self.lagged = 0
        #: Events handed to the callback.
        self.delivered = 0

    async def run(self, stop: asyncio.Event | None = None) -> None:
        """Follow until `stop` is set (flushing buffered events first) or cancelled."""
        stop = stop or asyncio.Event()
        recv = asyncio.create_task(self._recv_forever())

        async def stop_recv() -> None:
            await stop.wait()
            recv.cancel()

        stopper = asyncio.create_task(stop_recv())
        try:
            await self._work(stop)
        finally:
            for task in (recv, stopper):
                task.cancel()
            await asyncio.gather(recv, stopper, return_exceptions=True)
            log.info(
                "monitor follower stopped session_id=%s delivered=%d dropped=%d lagged=%d",
                self.session_id,
                self.delivered,
                self.dropped,
                self.lagged,
            )

    async def _recv_forever(self) -> None:
        backoff = 1.0
        while True:
            try:
                async with connect(self.url, max_size=None) as ws:
                    log.info("monitor connected session_id=%s", self.session_id)
                    backoff = 1.0
                    async for raw in ws:
                        self._on_frame(raw)
                log.warning("monitor closed by server session_id=%s", self.session_id)
            except InvalidStatus as e:
                # 404 means monitoring is disabled on the server.
                log.error(
                    "monitor rejected session_id=%s status=%s",
                    self.session_id,
                    e.response.status_code,
                )
            except (OSError, TimeoutError, WebSocketException) as e:
                log.warning(
                    "monitor connection lost session_id=%s error=%s",
                    self.session_id,
                    type(e).__name__,
                )
            # Events served while we're disconnected are not replayed.
            await asyncio.sleep(backoff)
            backoff = min(backoff * 2, self._max_backoff)

    def _on_frame(self, raw: str | bytes) -> None:
        try:
            message = json.loads(raw)
        except (json.JSONDecodeError, UnicodeDecodeError):
            log.warning("monitor sent a non-JSON frame session_id=%s", self.session_id)
            return
        kind = message.get("type") if isinstance(message, dict) else None
        if kind == "lagged":
            missed = int(message.get("missed", 0))
            self.lagged += missed
            log.warning("monitor lagged session_id=%s missed=%d", self.session_id, missed)
        elif kind == "event":
            self._push(message)
        else:
            log.debug("ignoring monitor frame session_id=%s type=%s", self.session_id, kind)

    def _push(self, event: MonitorEvent) -> None:
        sid = _stream_id(str(event.get("id", "")))
        if sid is not None:
            if self._last_id is not None and sid <= self._last_id:
                return  # duplicate or out of order
            self._last_id = sid
        if len(self._buffer) >= self._max_buffer:
            self._buffer.popleft()
            self.dropped += 1
            if self.dropped == 1 or self.dropped % 100 == 0:
                log.warning(
                    "monitor buffer full, dropping oldest session_id=%s dropped=%d",
                    self.session_id,
                    self.dropped,
                )
        self._buffer.append(event)
        self._has_data.set()

    async def _work(self, stop: asyncio.Event) -> None:
        while True:
            batch = await self._next_batch(stop)
            if not batch:
                return  # stopped and drained
            try:
                await self._on_batch(self.session_id, batch)
            except Exception:
                # One failing batch shouldn't end the session's mirror.
                log.exception("batch callback failed session_id=%s", self.session_id)
            self.delivered += len(batch)

    async def _next_batch(self, stop: asyncio.Event) -> list[MonitorEvent]:
        """Wait for a full batch, the flush timeout, or stop; [] once stopped and empty."""
        while True:
            self._has_data.clear()
            if self._buffer or stop.is_set():
                break
            await _wait_any(self._has_data, stop)
        if not self._buffer:
            return []
        loop = asyncio.get_running_loop()
        deadline = loop.time() + self._flush_after
        while len(self._buffer) < self._batch_size and not stop.is_set():
            remaining = deadline - loop.time()
            if remaining <= 0:
                break
            self._has_data.clear()
            await _wait_any(self._has_data, stop, timeout=remaining)
        n = min(self._batch_size, len(self._buffer))
        return [self._buffer.popleft() for _ in range(n)]
