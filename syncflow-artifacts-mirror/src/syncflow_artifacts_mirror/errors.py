"""Errors the CLI reports as a one-line message instead of a traceback."""


class MirrorError(Exception):
    """A user-facing error (bad config, unknown task, unreachable service)."""


class EdgeCallError(MirrorError):
    """An edge LLM request failed; `server` is the URL it was sent to."""

    def __init__(self, server: str, cause: Exception):
        super().__init__(f"edge LLM call to {server} failed: {type(cause).__name__}: {cause}")
        self.server = server
        self.cause = cause
