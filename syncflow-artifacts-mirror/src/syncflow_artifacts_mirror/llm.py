"""Clients for the OpenAI-compatible edge LLM servers (Jetson / NVIDIA devices)."""

import asyncio
import ssl
import time
import uuid
from collections.abc import Callable
from dataclasses import dataclass, field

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
    #: Full response body, including edgeserve's `metrics` (and `record` if requested).
    body: dict = field(default_factory=dict)


@dataclass(frozen=True)
class Reply:
    """What one chat completion returned: text, latency in s, and the full body."""

    raw: str
    latency_s: float
    body: dict


async def complete(
    client: AsyncOpenAI,
    model: str,
    system: str,
    user: str,
    *,
    request_id: str | None = None,
    return_record: bool = False,
) -> Reply:
    """One chat completion sent with `X-request-id: request_id` (a fresh UUID if None).

    With `return_record`, edgeserve adds its full per-request record to the body as `record`.
    """
    start = time.perf_counter()
    resp = await client.chat.completions.create(
        model=model,
        messages=[{"role": "system", "content": system}, {"role": "user", "content": user}],
        extra_headers={"X-request-id": request_id or str(uuid.uuid4())},
        **({"extra_body": {"return_record": True}} if return_record else {}),
    )
    latency = time.perf_counter() - start
    # The SDK keeps unknown fields, so this includes edgeserve's `metrics` and `request_id`.
    return Reply(resp.choices[0].message.content or "", latency, resp.model_dump(mode="json"))


class EdgePool:
    """Distributes requests round robin over the edge servers.

    At most `max_in_flight` requests run at once (default: one per server), so a
    caller can fire a batch concurrently without overloading the devices.
    With `return_record`, every response carries edgeserve's full record (large).
    """

    def __init__(
        self,
        servers: list[EdgeServer],
        *,
        max_in_flight: int | None = None,
        client_factory: Callable[[EdgeServer], AsyncOpenAI] = edge_client,
        return_record: bool = False,
    ):
        if not servers:
            raise MirrorError("no edge LLM servers configured")
        self.servers = list(servers)
        self._clients = [client_factory(s) for s in self.servers]
        self._next = 0
        self._slots = asyncio.Semaphore(max_in_flight or len(self.servers))
        self._return_record = return_record

    def __len__(self) -> int:
        return len(self.servers)

    def _pick(self) -> int:
        i = self._next
        self._next = (i + 1) % len(self._clients)
        return i

    async def complete(
        self,
        model: str,
        system: str,
        user: str,
        *,
        server: int | None = None,
        request_id: str | None = None,
    ) -> Completion:
        """Send one request to the next server in turn (or to index `server`).

        `request_id` becomes the `X-request-id` header (a fresh UUID if None).

        Raises `EdgeCallError` naming the server when the request fails.
        """
        async with self._slots:
            i = self._pick() if server is None else server
            try:
                reply = await complete(
                    self._clients[i],
                    model,
                    system,
                    user,
                    request_id=request_id,
                    return_record=self._return_record,
                )
            except (openai.OpenAIError, httpx.HTTPError) as e:
                raise EdgeCallError(self.servers[i].url, e) from e
        return Completion(
            raw=reply.raw, server=self.servers[i].url, latency_s=reply.latency_s, body=reply.body
        )

    async def aclose(self) -> None:
        """Close every client."""
        await asyncio.gather(*(c.close() for c in self._clients), return_exceptions=True)
