"""Runtime settings: CLI flags override env vars (and `.env`), which override defaults."""

import os
from dataclasses import dataclass
from pathlib import Path
from urllib.parse import urlsplit

from .errors import MirrorError

DEFAULT_ARTIFACTS_URL = "https://artifacts.syncflow.live"
DEFAULT_EDGESERVE_MODEL = "generic_prompt_reduced_vocab_model"


@dataclass(frozen=True)
class EdgeServer:
    """One OpenAI-compatible edge LLM server."""

    url: str
    api_key: str | None
    #: CA certificate file; None uses the system trust store.
    ca_cert: str | None


@dataclass(frozen=True)
class EdgeLlmSettings:
    """Edge LLM configuration as given (comma-separated lists); see `validate_edge_servers`."""

    urls: str | None
    api_keys: str | None
    ca_certs: str | None
    model: str

    @classmethod
    def from_env(cls) -> "EdgeLlmSettings":
        """Read `EDGESERVE_URL`, `EDGESERVE_API_KEY`, `CA_CERT_LOC`, `EDGESERVE_MODEL`."""
        return cls(
            urls=os.getenv("EDGESERVE_URL"),
            api_keys=os.getenv("EDGESERVE_API_KEY"),
            ca_certs=os.getenv("CA_CERT_LOC"),
            model=os.getenv("EDGESERVE_MODEL", DEFAULT_EDGESERVE_MODEL),
        )

    def servers(self) -> list[EdgeServer]:
        """The validated server list (raises `MirrorError`)."""
        return validate_edge_servers(self.urls, self.api_keys, self.ca_certs)


def _split(value: str | None) -> list[str]:
    return [] if value is None or not value.strip() else [v.strip() for v in value.split(",")]


def _per_server(name: str, values: list[str], n: int, errors: list[str]) -> list[str | None]:
    """Expand a list to one value per server: none → all None, one → shared, n → as given."""
    if not values:
        return [None] * n
    if len(values) == 1:
        return [values[0] or None] * n
    if len(values) != n:
        errors.append(f"{name} has {len(values)} values but EDGESERVE_URL has {n}")
        return [None] * n
    return [v or None for v in values]


def validate_edge_servers(
    urls: str | None, api_keys: str | None = None, ca_certs: str | None = None
) -> list[EdgeServer]:
    """Parse comma-separated server settings and check them; all problems in one `MirrorError`.

    - `urls`: required; each must be an http(s) URL with a host.
    - `api_keys`, `ca_certs`: unset, one value (shared by every server), or one per URL.
      An empty entry means none for that server (no key / system trust store).
    - Every named CA certificate file must exist.
    """
    errors: list[str] = []
    url_list = _split(urls)
    if not url_list:
        raise MirrorError("EDGESERVE_URL is not set (e.g. https://<edge-host>:8000/v1[,https://…])")
    for i, url in enumerate(url_list, 1):
        parts = urlsplit(url)
        if parts.scheme not in ("http", "https") or not parts.hostname:
            errors.append(f"EDGESERVE_URL entry {i} is not an http(s) URL: {url!r}")
    n = len(url_list)
    keys = _per_server("EDGESERVE_API_KEY", _split(api_keys), n, errors)
    certs = _per_server("CA_CERT_LOC", _split(ca_certs), n, errors)
    for cert in sorted({c for c in certs if c}):
        if not Path(cert).is_file():
            errors.append(f"CA_CERT_LOC file not found: {cert}")
    if errors:
        raise MirrorError("invalid edge LLM settings: " + "; ".join(errors))
    return [EdgeServer(u, k, c) for u, k, c in zip(url_list, keys, certs, strict=True)]


def artifacts_url(cli_value: str | None) -> str:
    """Query service base URL from `--base-url`, `ARTIFACTS_URL`, or the production default."""
    return (cli_value or os.getenv("ARTIFACTS_URL") or DEFAULT_ARTIFACTS_URL).rstrip("/")
