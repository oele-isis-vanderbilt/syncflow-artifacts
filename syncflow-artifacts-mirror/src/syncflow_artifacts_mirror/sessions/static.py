"""A fixed list of sessions, for testing and for following a known session."""

from collections.abc import AsyncIterator


class StaticSessionSource:
    """Yields the given session IDs, then ends."""

    def __init__(self, *session_ids: str):
        self._ids = session_ids

    async def sessions(self) -> AsyncIterator[str]:
        """Yield each configured ID once."""
        for session_id in self._ids:
            yield session_id
