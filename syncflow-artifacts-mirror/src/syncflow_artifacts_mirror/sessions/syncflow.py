"""Placeholder for a session listener built on syncflow-client-api.

It will yield session IDs as SyncFlow starts them, which can be before the
query service records them; the mirror's wait step covers that gap.
"""

from collections.abc import AsyncIterator

from ..errors import MirrorError


class SyncFlowSessionSource:
    """Not implemented yet: syncflow-client-api integration comes later."""

    def __init__(self, **_config: object):
        pass

    async def sessions(self) -> AsyncIterator[str]:
        """Always raises until the integration lands."""
        raise MirrorError(
            "the syncflow session source is not implemented yet; use --source latest or static"
        )
        yield  # pragma: no cover - makes this an async generator
