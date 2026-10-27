"""Glue: session source → wait for the query service → one monitor follower per session."""

import asyncio
import logging
from dataclasses import dataclass

from .errors import MirrorError
from .models import FINISHED_STATUSES
from .monitor import MonitorFollower, OnBatch
from .query_service import QueryService
from .sessions import SessionSource

log = logging.getLogger(__name__)


@dataclass(frozen=True)
class MirrorOptions:
    """Tuning for `Mirror`."""

    wait: bool = True
    wait_timeout: float | None = 300.0
    wait_interval: float = 10.0
    #: How often to check whether a followed session has finished.
    status_interval: float = 60.0
    max_sessions: int = 4
    batch_size: int = 5
    flush_after: float = 10.0
    max_buffer: int = 10_000


class Mirror:
    """Follows every session a source yields until the session finishes or the task is cancelled."""

    def __init__(
        self,
        query: QueryService,
        source: SessionSource,
        on_batch: OnBatch,
        options: MirrorOptions | None = None,
    ):
        self._query = query
        self._source = source
        self._on_batch = on_batch
        self._opts = options or MirrorOptions()
        self._active: set[str] = set()

    async def run(self) -> None:
        """Run until the source ends and all followers finish, or until cancelled."""
        async with asyncio.TaskGroup() as tg:
            async for session_id in self._source.sessions():
                if session_id in self._active:
                    continue
                if len(self._active) >= self._opts.max_sessions:
                    log.warning(
                        "skipping session, at max_sessions session_id=%s max_sessions=%d",
                        session_id,
                        self._opts.max_sessions,
                    )
                    continue
                self._active.add(session_id)
                tg.create_task(self._follow(session_id), name=f"mirror:{session_id}")

    async def _follow(self, session_id: str) -> None:
        try:
            if self._opts.wait:
                record = await self._query.wait_for_session(
                    session_id,
                    timeout=self._opts.wait_timeout,
                    interval=self._opts.wait_interval,
                )
                if record is None:
                    log.warning("session never appeared in query service session_id=%s", session_id)
                    return
                if record["status"] in FINISHED_STATUSES:
                    log.info(
                        "session already finished session_id=%s status=%s",
                        session_id,
                        record["status"],
                    )
                    return
            log.info("following session session_id=%s", session_id)
            follower = MonitorFollower(
                self._query.base_url,
                session_id,
                self._on_batch,
                batch_size=self._opts.batch_size,
                flush_after=self._opts.flush_after,
                max_buffer=self._opts.max_buffer,
            )
            stop = asyncio.Event()
            # Without a session record there is nothing to watch: follow until cancelled.
            watcher = (
                asyncio.create_task(self._watch_finished(session_id, stop))
                if self._opts.wait
                else None
            )
            try:
                await follower.run(stop)
            finally:
                if watcher is not None:
                    watcher.cancel()
                    await asyncio.gather(watcher, return_exceptions=True)
        finally:
            self._active.discard(session_id)

    async def _watch_finished(self, session_id: str, stop: asyncio.Event) -> None:
        while True:
            await asyncio.sleep(self._opts.status_interval)
            try:
                finished = await self._query.is_finished(session_id)
            except MirrorError as e:
                log.warning("status check failed session_id=%s error=%s", session_id, e)
                continue
            if finished:
                log.info("session finished session_id=%s", session_id)
                stop.set()
                return
