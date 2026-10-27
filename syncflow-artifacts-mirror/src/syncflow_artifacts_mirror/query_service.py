"""HTTP client for the Redis-backed session routes of the query service.

`GET /api/sessions/{id}` is deliberately not used: it proxies the SyncFlow API,
so a 200 there doesn't mean the query service has recorded the session.
"""

import asyncio
import logging
import time

import httpx

from .errors import MirrorError
from .models import FINISHED_STATUSES, SessionRecord

log = logging.getLogger(__name__)


class QueryService:
    """Reads session records from the query service."""

    def __init__(
        self,
        base_url: str,
        *,
        timeout: float = 10.0,
        transport: httpx.AsyncBaseTransport | None = None,
    ):
        self.base_url = base_url.rstrip("/")
        self._client = httpx.AsyncClient(
            base_url=self.base_url, timeout=timeout, transport=transport
        )

    async def __aenter__(self) -> "QueryService":
        return self

    async def __aexit__(self, *exc: object) -> None:
        await self.aclose()

    async def aclose(self) -> None:
        """Close the underlying HTTP client."""
        await self._client.aclose()

    async def _get(self, path: str) -> httpx.Response:
        try:
            return await self._client.get(path)
        except httpx.HTTPError as e:
            raise MirrorError(f"GET {self.base_url}{path} failed: {type(e).__name__}") from e

    async def latest(self) -> SessionRecord | None:
        """The most recently started active session, or None when none is active."""
        resp = await self._get("/api/sessions/latest")
        if resp.status_code == 404:
            return None
        if resp.status_code != 200:
            raise MirrorError(f"GET /api/sessions/latest returned {resp.status_code}")
        return resp.json()

    async def list(self) -> list[SessionRecord]:
        """Every session record still in Redis."""
        resp = await self._get("/api/sessions")
        if resp.status_code != 200:
            raise MirrorError(f"GET /api/sessions returned {resp.status_code}")
        return resp.json()

    async def find(self, session_id: str) -> SessionRecord | None:
        """The record for `session_id`, or None if the query service doesn't have it (yet)."""
        return next((s for s in await self.list() if s["sessionId"] == session_id), None)

    async def wait_for_session(
        self, session_id: str, *, timeout: float | None = 300.0, interval: float = 10.0
    ) -> SessionRecord | None:
        """Poll until the session is recorded (status `queued` or later); None on timeout.

        Errors from the service are logged and retried until the timeout.
        """
        deadline = None if timeout is None else time.monotonic() + timeout
        while True:
            try:
                record = await self.find(session_id)
            except MirrorError as e:
                log.warning("session lookup failed session_id=%s error=%s", session_id, e)
                record = None
            if record is not None:
                return record
            if deadline is not None and time.monotonic() >= deadline:
                return None
            log.info("waiting for query service session_id=%s", session_id)
            sleep = interval if deadline is None else min(interval, deadline - time.monotonic())
            await asyncio.sleep(max(sleep, 0))

    async def is_finished(self, session_id: str) -> bool:
        """True when the session is stopped/failed or its record has expired."""
        record = await self.find(session_id)
        return record is None or record["status"] in FINISHED_STATUSES
