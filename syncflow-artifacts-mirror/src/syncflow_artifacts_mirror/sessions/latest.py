"""Discover sessions by polling `GET /api/sessions/latest`."""

import asyncio
import logging
from collections.abc import AsyncIterator

from ..errors import MirrorError
from ..query_service import QueryService

log = logging.getLogger(__name__)


class LatestSessionSource:
    """Yields each new latest active session. The server suggests a 120 s poll interval."""

    def __init__(self, query: QueryService, *, interval: float = 120.0):
        self._query = query
        self._interval = interval

    async def sessions(self) -> AsyncIterator[str]:
        """Poll forever; yield an ID the first time it becomes the latest session."""
        seen: set[str] = set()
        while True:
            try:
                record = await self._query.latest()
            except MirrorError as e:
                log.warning("latest session poll failed error=%s", e)
                record = None
            if record is None:
                log.debug("no active session")
            elif record["sessionId"] not in seen:
                seen.add(record["sessionId"])
                yield record["sessionId"]
            await asyncio.sleep(self._interval)
