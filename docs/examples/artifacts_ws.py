"""Query SyncFlow Artifacts over WebSocket.

Usage:
    pip install websockets
    python artifacts_ws.py <session_id> <participant_id>

Set ARTIFACTS_URL to point at another server (default: https://artifacts.syncflow.live).
"""

import asyncio
import json
import os
import sys
import uuid
from typing import Any, Optional

import websockets

BASE_URL = os.environ.get("ARTIFACTS_URL", "https://artifacts.syncflow.live")


def ws_url(base_url: str) -> str:
    """https://host -> wss://host/api/artifacts/ws (http -> ws)."""
    scheme, rest = base_url.rstrip("/").split("://", 1)
    return f"{'wss' if scheme == 'https' else 'ws'}://{rest}/api/artifacts/ws"


class ArtifactRequestError(Exception):
    """The server answered a request with an error frame."""

    def __init__(self, status: int, message: str):
        super().__init__(f"{status}: {message}")
        self.status = status


class ArtifactsClient:
    """One WebSocket connection; many concurrent requests matched by packet_id."""

    def __init__(self, base_url: str = BASE_URL):
        self.url = ws_url(base_url)
        self._ws = None
        self._pending: dict[str, asyncio.Future] = {}
        self._reader: Optional[asyncio.Task] = None

    async def __aenter__(self) -> "ArtifactsClient":
        self._ws = await websockets.connect(self.url, max_size=None)
        self._reader = asyncio.create_task(self._read_loop())
        return self

    async def __aexit__(self, *exc) -> None:
        await self._ws.close()
        await self._reader

    async def query(
        self,
        session_id: str,
        participant_id: str,
        kind: str = "transcript",
        start_ts: Optional[int] = None,
        end_ts: Optional[int] = None,
        delay_ms: Optional[int] = None,
        timeout: float = 30.0,
    ) -> list[dict[str, Any]]:
        """Send one request and wait for its artifacts (same shape as POST /api/artifacts)."""
        packet_id = str(uuid.uuid4())
        message = {
            "packet_id": packet_id,
            "kind": kind,
            "session_id": session_id,
            "participant_id": participant_id,
            "start_ts": start_ts,
            "end_ts": end_ts,
        }
        if delay_ms is not None:
            message["delay_ms"] = delay_ms

        future = asyncio.get_running_loop().create_future()
        self._pending[packet_id] = future
        try:
            await self._ws.send(json.dumps(message))
            return await asyncio.wait_for(future, timeout)
        finally:
            self._pending.pop(packet_id, None)

    async def _read_loop(self) -> None:
        try:
            async for raw in self._ws:
                reply = json.loads(raw)
                future = self._pending.get(reply.get("packet_id"))
                if future is None or future.done():
                    continue  # e.g. an error for a frame that had no readable packet_id
                if reply["type"] == "artifacts":
                    future.set_result(reply["artifacts"])
                else:
                    future.set_exception(ArtifactRequestError(reply["status"], reply["error"]))
        except websockets.ConnectionClosed:
            pass
        finally:
            for future in self._pending.values():
                if not future.done():
                    future.set_exception(ConnectionError("WebSocket closed"))


async def main(session_id: str, participant_id: str) -> None:
    async with ArtifactsClient() as client:
        # 1. One request, using the server's default delay.
        artifacts = await client.query(session_id, participant_id)
        print(f"{len(artifacts)} artifacts")
        for a in artifacts[:5]:
            print(f"  {a['timestamp_utc']}  {a['transcript']}")

        # 2. Several requests at once on the same connection; replies are matched by packet_id.
        results = await asyncio.gather(
            client.query(session_id, participant_id, delay_ms=1000),
            client.query(session_id, participant_id, delay_ms=0),
        )
        print("concurrent:", [len(r) for r in results])


if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    asyncio.run(main(sys.argv[1], sys.argv[2]))
