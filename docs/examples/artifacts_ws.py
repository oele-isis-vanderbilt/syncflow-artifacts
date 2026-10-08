"""Query SyncFlow Artifacts over WebSocket, sending and receiving independently.

Usage:
    pip install websockets
    python artifacts_ws.py <session_id> <participant_id>

Set ARTIFACTS_URL to point at another server (default: https://artifacts.syncflow.live).
"""

import asyncio
import inspect
import json
import os
import sys
import uuid
from typing import Any, Awaitable, Callable, Dict, Optional, Union

import websockets

BASE_URL = os.environ.get("ARTIFACTS_URL", "https://artifacts.syncflow.live")

Message = Dict[str, Any]
SendQueries = Callable[["QuerySender"], Awaitable[None]]
OnRecvMessage = Callable[[Message, Optional[Message]], Union[None, Awaitable[None]]]


def ws_url(base_url: str) -> str:
    """https://host -> wss://host/api/artifacts/ws (http -> ws)."""
    scheme, rest = base_url.rstrip("/").split("://", 1)
    return f"{'wss' if scheme == 'https' else 'ws'}://{rest}/api/artifacts/ws"


class QuerySender:
    """Sends queries without waiting for replies; replies go to `on_recv_message`."""

    def __init__(self, ws, pending: Dict[str, Message]):
        self._ws = ws
        self._pending = pending

    @property
    def pending(self) -> int:
        """Number of sent queries that have not been answered yet."""
        return len(self._pending)

    async def send(
        self,
        session_id: str,
        participant_id: str,
        kind: str = "transcript",
        start_ts: Optional[int] = None,
        end_ts: Optional[int] = None,
        delay_ms: Optional[int] = None,
    ) -> str:
        """Send one query and return its packet_id immediately."""
        packet_id = str(uuid.uuid4())
        request: Message = {
            "packet_id": packet_id,
            "kind": kind,
            "session_id": session_id,
            "participant_id": participant_id,
            "start_ts": start_ts,
            "end_ts": end_ts,
        }
        if delay_ms is not None:
            request["delay_ms"] = delay_ms
        self._pending[packet_id] = request
        try:
            await self._ws.send(json.dumps(request))
        except Exception:
            self._pending.pop(packet_id, None)
            raise
        return packet_id


class ArtifactsListener:
    """One connection with an independent send loop and receive loop.

    - `send_queries(sender)` is an async callback that sends queries with
      `await sender.send(...)` whenever it likes; it never waits for replies.
    - `on_recv_message(message, request)` is called for every reply as it arrives,
      in arrival order (which may differ from send order). `request` is the query
      that produced it, or None for an error about a frame the server couldn't read.

    `run()` returns once `send_queries` has finished and every sent query has been
    answered (or `drain_timeout` passes), or after `stop()`. An exception in either
    callback, or a dropped connection, stops both loops and is raised from `run()`.
    """

    def __init__(
        self,
        send_queries: SendQueries,
        on_recv_message: OnRecvMessage,
        base_url: str = BASE_URL,
        drain_timeout: float = 30.0,
    ):
        self.url = ws_url(base_url)
        self._send_queries = send_queries
        self._on_recv_message = on_recv_message
        self._drain_timeout = drain_timeout
        self._pending: Dict[str, Message] = {}
        # Created in run() so it binds to the running event loop (needed on Python 3.9).
        self._stopped: Optional[asyncio.Event] = None
        self._stop_requested = False

    def stop(self) -> None:
        """Stop both loops and close the connection; unanswered queries are dropped."""
        self._stop_requested = True
        if self._stopped is not None:
            self._stopped.set()

    async def run(self) -> None:
        answered = asyncio.Event()
        self._stopped = stopped = asyncio.Event()
        if self._stop_requested:
            stopped.set()
        async with websockets.connect(self.url, max_size=None) as ws:
            sender = QuerySender(ws, self._pending)
            send_task = asyncio.ensure_future(self._send_and_drain(sender, answered))
            recv_task = asyncio.ensure_future(self._recv_loop(ws, answered))
            stop_task = asyncio.ensure_future(stopped.wait())
            tasks = [send_task, recv_task, stop_task]
            try:
                # Done when the sender has finished and drained, either loop fails, or stop().
                await asyncio.wait(tasks, return_when=asyncio.FIRST_COMPLETED)
                for task in (recv_task, send_task):
                    error = task.exception() if task.done() and not task.cancelled() else None
                    if error is not None:
                        raise error
            finally:
                for task in tasks:
                    task.cancel()
                await asyncio.gather(*tasks, return_exceptions=True)

    async def _send_and_drain(self, sender: QuerySender, answered: asyncio.Event) -> None:
        await self._send_queries(sender)
        # Wait for replies to everything already sent, up to drain_timeout.
        if self._pending:
            answered.clear()
            try:
                await asyncio.wait_for(answered.wait(), self._drain_timeout)
            except asyncio.TimeoutError:
                pass

    async def _recv_loop(self, ws, answered: asyncio.Event) -> None:
        async for raw in ws:
            message = json.loads(raw)
            request = self._pending.pop(message.get("packet_id"), None)
            result = self._on_recv_message(message, request)
            if inspect.isawaitable(result):
                await result
            if not self._pending:
                answered.set()
        raise ConnectionError("WebSocket closed by the server")


async def main(session_id: str, participant_id: str) -> None:
    async def send_queries(sender: QuerySender) -> None:
        # Fire a few queries without waiting for any of them; replies arrive below.
        await sender.send(session_id, participant_id, delay_ms=1000)
        await sender.send(session_id, participant_id, delay_ms=0)
        await sender.send(session_id, participant_id)  # server default delay

    def on_recv_message(message: Message, request: Optional[Message]) -> None:
        delay = request.get("delay_ms", "default") if request else None
        if message["type"] == "artifacts":
            print(f"{message['packet_id'][:8]} (delay={delay}): {len(message['artifacts'])} artifacts")
            for a in message["artifacts"][:3]:
                print(f"    {a['timestamp_utc']}  {a['transcript']}")
        else:
            print(f"{message['packet_id']} error {message['status']}: {message['error']}")

    await ArtifactsListener(send_queries, on_recv_message).run()


if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    asyncio.run(main(sys.argv[1], sys.argv[2]))
