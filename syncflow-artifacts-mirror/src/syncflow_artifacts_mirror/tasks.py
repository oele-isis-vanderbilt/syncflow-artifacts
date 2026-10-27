"""Tasks: a system prompt plus a query template, shipped as `prompts/<name>.toml` package data."""

import tomllib
from dataclasses import dataclass
from importlib import resources
from pathlib import Path

from .errors import MirrorError

_PROMPTS = "syncflow_artifacts_mirror.prompts"


@dataclass(frozen=True)
class Task:
    """A named prompt pair. `query` must contain `{discourse}`."""

    name: str
    system: str
    query: str
    description: str = ""
    model: str | None = None

    def render(self, discourse: str) -> str:
        """Fill the query template with the discourse text."""
        return self.query.format(discourse=discourse)

    @classmethod
    def from_toml(cls, name: str, text: str) -> "Task":
        """Parse and validate a task file."""
        try:
            data = tomllib.loads(text)
        except tomllib.TOMLDecodeError as e:
            raise MirrorError(f"task {name!r}: invalid TOML: {e}") from e
        for field in ("system", "query"):
            if not isinstance(data.get(field), str) or not data[field].strip():
                raise MirrorError(f"task {name!r}: missing string field {field!r}")
        if "{discourse}" not in data["query"]:
            raise MirrorError(f"task {name!r}: query must contain {{discourse}}")
        return cls(
            name=name,
            system=data["system"].strip(),
            query=data["query"],
            description=data.get("description", ""),
            model=data.get("model"),
        )


def list_tasks() -> list[str]:
    """Names of the packaged tasks."""
    return sorted(
        p.name.removesuffix(".toml")
        for p in resources.files(_PROMPTS).iterdir()
        if p.name.endswith(".toml")
    )


def load_task(name: str) -> Task:
    """Load a packaged task by name."""
    path = resources.files(_PROMPTS) / f"{name}.toml"
    if not path.is_file():
        raise MirrorError(f"unknown task {name!r}; available: {', '.join(list_tasks()) or 'none'}")
    return Task.from_toml(name, path.read_text(encoding="utf-8"))


def load_task_file(path: str | Path) -> Task:
    """Load a task from a TOML file outside the package."""
    p = Path(path)
    try:
        text = p.read_text(encoding="utf-8")
    except OSError as e:
        raise MirrorError(f"cannot read task file {p}: {e}") from e
    return Task.from_toml(p.stem, text)
