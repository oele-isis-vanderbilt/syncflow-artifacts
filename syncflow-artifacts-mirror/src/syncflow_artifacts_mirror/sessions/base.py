"""The interface every session source implements."""

from collections.abc import AsyncIterator
from typing import Protocol


class SessionSource(Protocol):
    """Yields the ID of each new session once, in the order they are discovered.

    The iterator may end (one-shot sources) or run until cancelled (listeners).
    The mirror waits for each ID to appear in the query service before following it,
    so a source may yield IDs the query service hasn't recorded yet.
    """

    def sessions(self) -> AsyncIterator[str]:
        """Async iterator of new session IDs."""
        ...
