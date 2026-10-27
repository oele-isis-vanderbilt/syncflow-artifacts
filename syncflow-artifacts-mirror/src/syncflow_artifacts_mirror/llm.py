"""Clients for the OpenAI-compatible edge LLM servers (Jetson / NVIDIA devices)."""

import asyncio
import ssl
import time
import uuid
from collections.abc import Callable
from dataclasses import dataclass

import httpx
import openai
from openai import AsyncOpenAI

from .errors import EdgeCallError, MirrorError
from .settings import EdgeServer


def edge_client(server: EdgeServer, *, timeout: float = 120.0) -> AsyncOpenAI:
    """Build a client for one server, trusting its CA certificate if one is set."""
    verify: ssl.SSLContext | bool = True
    if server.ca_cert:
        try:
            verify = ssl.create_default_context(cafile=server.ca_cert)
        except (OSError, ssl.SSLError) as e:
            raise MirrorError(f"cannot load CA certificate {server.ca_cert}: {e}") from e
    return AsyncOpenAI(
        base_url=server.url,
        api_key=server.api_key or "unset",
        http_client=httpx.AsyncClient(verify=verify, timeout=timeout),
    )


@dataclass(frozen=True)
class Completion:
    """A model reply, the server that produced it, and the call latency."""

    raw: str
    server: str
    latency_s: float


async def complete(client: AsyncOpenAI, model: str, system: str, user: str) -> tuple[str, float]:
    """One chat completion with a fresh `X-request-id`; returns (reply, latency in s)."""
    start = time.perf_counter()
    resp = await client.chat.completions.create(
        model=model,
        messages=[{"role": "system", "content": system}, {"role": "user", "content": user}],
        extra_headers={"X-request-id": str(uuid.uuid4())},
    )
    return resp.choices[0].message.content or "", time.perf_counter() - start


class EdgePool:
    """Distributes requests round robin over the edge servers.

    At most `max_in_flight` requests run at once (default: one per server), so a
    caller can fire a batch concurrently without overloading the devices.
    """

    def __init__(
        self,
        servers: list[EdgeServer],
        *,
        max_in_flight: int | None = None,
        client_factory: Callable[[EdgeServer], AsyncOpenAI] = edge_client,
    ):
        if not servers:
            raise MirrorError("no edge LLM servers configured")
        self.servers = list(servers)
        self._clients = [client_factory(s) for s in self.servers]
        self._next = 0
        self._slots = asyncio.Semaphore(max_in_flight or len(self.servers))

    def __len__(self) -> int:
        return len(self.servers)

    def _pick(self) -> int:
        i = self._next
        self._next = (i + 1) % len(self._clients)
        return i

    async def complete(
        self, model: str, system: str, user: str, *, server: int | None = None
    ) -> Completion:
        """Send one request to the next server in turn (or to index `server`).

        Raises `EdgeCallError` naming the server when the request fails.
        """
        async with self._slots:
            i = self._pick() if server is None else server
            try:
                raw, latency = await complete(self._clients[i], model, system, user)
            except (openai.OpenAIError, httpx.HTTPError) as e:
                raise EdgeCallError(self.servers[i].url, e) from e
        return Completion(raw=raw, server=self.servers[i].url, latency_s=latency)

    async def aclose(self) -> None:
        """Close every client."""
        await asyncio.gather(*(c.close() for c in self._clients), return_exceptions=True)
