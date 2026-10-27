---
paths:
  - "syncflow-artifacts-mirror/**"
---

# Python mirror client (syncflow-artifacts-mirror/)

Package notes and layout are in `syncflow-artifacts-mirror/CLAUDE.md`.

- Use uv only (`uv sync`, `uv run …`). Python 3.12, src layout, and the `sfmirror` entry point.
- Before finishing: `uv run ruff check . && uv run ruff format --check . && uv run pytest` (from `syncflow-artifacts-mirror/`).
- Prompts are package data in `src/syncflow_artifacts_mirror/prompts/<task>.toml`. Don't inline them in code.
- Payload TypedDicts in `models.py` follow `web/src/lib/api/bindings/`. Don't invent fields.
- Every long-running task is cancellable, and buffers and queues are bounded.
- Never log API keys or artifact text.
- New behavior gets a test that uses the fixtures in `syncflow-artifacts-mirror/tests/fixtures/`.
- Local data and run outputs go in the gitignored `data/`.
