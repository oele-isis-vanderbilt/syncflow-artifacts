"""`sfmirror` command line. Parses flags and calls into the package; no logic of its own."""

import argparse
import asyncio
import json
import logging
import signal
import sys
from collections.abc import Awaitable, Callable, Iterator

from dotenv import load_dotenv

from . import tasks as task_registry
from .errors import MirrorError
from .handlers import JsonlHandler, LlmHandler, PrintHandler, SessionJsonlWriter
from .llm import EdgePool
from .monitor import OnBatch
from .query_service import QueryService
from .runner import Mirror, MirrorOptions
from .sessions import (
    LatestSessionSource,
    SessionSource,
    StaticSessionSource,
    SyncFlowSessionSource,
)
from .settings import EdgeLlmSettings, artifacts_url
from .tasks import Task

PING_MESSAGE = "Reply with one short sentence saying hello."


def _seconds(value: str) -> float:
    """Accept `30`, `30s`, `2m`."""
    v = value.strip().lower()
    scale = 60.0 if v.endswith("m") else 1.0
    try:
        n = float(v.rstrip("sm"))
    except ValueError as e:
        raise argparse.ArgumentTypeError(f"not a duration: {value!r}") from e
    if n < 0:
        raise argparse.ArgumentTypeError("duration must be >= 0")
    return n * scale


def _add_task_args(p: argparse.ArgumentParser, required: bool = False) -> None:
    g = p.add_mutually_exclusive_group(required=required)
    g.add_argument("--task", metavar="NAME", help="packaged task (see `sfmirror tasks list`)")
    g.add_argument("--task-file", metavar="PATH", help="task TOML file outside the package")
    p.add_argument("--model", help="override the task's / EDGESERVE_MODEL model name")


def _resolve_task(args: argparse.Namespace) -> Task | None:
    if getattr(args, "task", None):
        return task_registry.load_task(args.task)
    if getattr(args, "task_file", None):
        return task_registry.load_task_file(args.task_file)
    return None


def _model(args: argparse.Namespace, task: Task | None, settings: EdgeLlmSettings) -> str:
    """--model, then the task's model, then EDGESERVE_MODEL / default."""
    return args.model or (task.model if task else None) or settings.model


def build_parser() -> argparse.ArgumentParser:
    """The full argument parser."""
    parser = argparse.ArgumentParser(
        prog="sfmirror",
        description="Mirror SyncFlow Artifacts query traffic and run edge-LLM tasks on it.",
    )
    parser.add_argument(
        "--base-url", help="query service URL (default: $ARTIFACTS_URL or production)"
    )
    parser.add_argument("-v", "--verbose", action="store_true", help="debug logging")
    sub = parser.add_subparsers(dest="command", required=True)

    run = sub.add_parser("run", help="follow sessions and hand mirrored events to a handler")
    run.add_argument(
        "--source",
        choices=["latest", "static", "syncflow"],
        help="how to discover sessions (default: latest, or static with --session-id)",
    )
    run.add_argument(
        "--session-id",
        action="append",
        default=[],
        metavar="ID",
        help="follow this session (repeatable); implies --source static",
    )
    _add_task_args(run)
    run.add_argument(
        "--out-dir",
        metavar="DIR",
        help="append results (or raw events) to DIR/<session_id>.jsonl, one file per session",
    )
    run.add_argument(
        "--return-record",
        action="store_true",
        help="ask edgeserve for its full per-request record (large: per-token steps)",
    )
    run.add_argument("--batch-size", type=int, default=5, help="events per callback (default 5)")
    run.add_argument(
        "--flush-after",
        type=_seconds,
        default=10.0,
        help="emit a partial batch after this long (default 10s)",
    )
    run.add_argument(
        "--poll-interval",
        type=_seconds,
        default=120.0,
        help="latest-session poll interval (default 2m)",
    )
    run.add_argument(
        "--wait-timeout",
        type=_seconds,
        default=300.0,
        help="max wait for a session to appear in the query service; 0 = forever (default 5m)",
    )
    run.add_argument(
        "--no-wait",
        action="store_true",
        help="follow without a session record (e.g. seeded test-session); runs until Ctrl-C",
    )
    run.add_argument(
        "--status-interval",
        type=_seconds,
        default=60.0,
        help="how often to check whether a followed session has finished (default 1m)",
    )
    run.add_argument("--max-sessions", type=int, default=4, help="sessions followed at once")
    run.set_defaults(func=cmd_run)

    tasks = sub.add_parser("tasks", help="inspect packaged task prompts")
    tsub = tasks.add_subparsers(dest="tasks_command", required=True)
    tsub.add_parser("list", help="list packaged tasks").set_defaults(func=cmd_tasks_list)
    show = tsub.add_parser("show", help="print a task's system prompt")
    show.add_argument("name")
    show.add_argument("--query", action="store_true", help="print the query template instead")
    show.set_defaults(func=cmd_tasks_show)

    sessions = sub.add_parser("sessions", help="one-shot checks against the query service")
    ssub = sessions.add_subparsers(dest="sessions_command", required=True)
    ssub.add_parser("latest", help="print the latest active session").set_defaults(
        func=cmd_sessions_latest
    )
    ssub.add_parser("list", help="print every recorded session").set_defaults(
        func=cmd_sessions_list
    )
    wait = ssub.add_parser("wait", help="wait until a session appears in the query service")
    wait.add_argument("session_id")
    wait.add_argument("--timeout", type=_seconds, default=300.0, help="0 = forever (default 5m)")
    wait.add_argument("--interval", type=_seconds, default=10.0, help="poll interval (default 10s)")
    wait.set_defaults(func=cmd_sessions_wait)

    llm = sub.add_parser("llm", help="edge LLM utilities")
    lsub = llm.add_subparsers(dest="llm_command", required=True)
    lsub.add_parser(
        "check", help="validate EDGESERVE_URL / EDGESERVE_API_KEY / CA_CERT_LOC (no requests)"
    ).set_defaults(func=cmd_llm_check)
    ping = lsub.add_parser("ping", help="send one message to every server; print replies")
    _add_task_args(ping)
    ping.add_argument("--message", default=PING_MESSAGE, help="user message to send")
    ping.set_defaults(func=cmd_llm_ping)
    return parser


def _print_json(value: object) -> None:
    print(json.dumps(value, indent=2, ensure_ascii=False))


def _source(args: argparse.Namespace, query: QueryService) -> SessionSource:
    source = args.source or ("static" if args.session_id else "latest")
    if source == "static":
        if not args.session_id:
            raise MirrorError("--source static needs at least one --session-id")
        return StaticSessionSource(*args.session_id)
    if args.session_id:
        raise MirrorError(f"--session-id can't be combined with --source {source}")
    if source == "syncflow":
        return SyncFlowSessionSource()
    return LatestSessionSource(query, interval=args.poll_interval)


def _handler(args: argparse.Namespace) -> tuple[OnBatch, Callable[[], Awaitable[None]]]:
    """The batch callback for `run`, and an async cleanup function."""
    task = _resolve_task(args)
    settings = EdgeLlmSettings.from_env()
    # Validate the edge servers before opening any file or connection.
    pool = EdgePool(settings.servers(), return_record=args.return_record) if task else None
    writer = SessionJsonlWriter(args.out_dir) if args.out_dir else None

    async def close() -> None:
        if pool is not None:
            await pool.aclose()

    if task is None or pool is None:
        return (JsonlHandler(writer) if writer else PrintHandler()), close
    logging.getLogger(__name__).info("edge LLM servers=%d", len(pool))
    return LlmHandler(task, pool, _model(args, task, settings), writer), close


async def _run(args: argparse.Namespace) -> None:
    # SIGTERM (systemd, docker stop) shuts down like Ctrl-C.
    main_task = asyncio.current_task()
    if main_task is not None:
        asyncio.get_running_loop().add_signal_handler(signal.SIGTERM, main_task.cancel)
    on_batch, close = _handler(args)
    options = MirrorOptions(
        wait=not args.no_wait,
        wait_timeout=args.wait_timeout or None,
        status_interval=args.status_interval,
        max_sessions=args.max_sessions,
        batch_size=args.batch_size,
        flush_after=args.flush_after,
    )
    try:
        async with QueryService(artifacts_url(args.base_url)) as query:
            await Mirror(query, _source(args, query), on_batch, options).run()
    finally:
        await close()


def cmd_run(args: argparse.Namespace) -> int:
    """`sfmirror run`."""
    try:
        asyncio.run(_run(args))
    except asyncio.CancelledError:
        return 143  # stopped by SIGTERM
    return 0


def cmd_tasks_list(args: argparse.Namespace) -> int:
    """`sfmirror tasks list`."""
    for name in task_registry.list_tasks():
        print(f"{name}\t{task_registry.load_task(name).description}")
    return 0


def cmd_tasks_show(args: argparse.Namespace) -> int:
    """`sfmirror tasks show NAME`."""
    task = task_registry.load_task(args.name)
    print(task.query if args.query else task.system)
    return 0


async def _with_query(args: argparse.Namespace, fn):
    async with QueryService(artifacts_url(args.base_url)) as query:
        return await fn(query)


def cmd_sessions_latest(args: argparse.Namespace) -> int:
    """`sfmirror sessions latest`."""
    record = asyncio.run(_with_query(args, lambda q: q.latest()))
    if record is None:
        print("no active session", file=sys.stderr)
        return 1
    _print_json(record)
    return 0


def cmd_sessions_list(args: argparse.Namespace) -> int:
    """`sfmirror sessions list`."""
    _print_json(asyncio.run(_with_query(args, lambda q: q.list())))
    return 0


def cmd_sessions_wait(args: argparse.Namespace) -> int:
    """`sfmirror sessions wait ID`."""
    record = asyncio.run(
        _with_query(
            args,
            lambda q: q.wait_for_session(
                args.session_id, timeout=args.timeout or None, interval=args.interval
            ),
        )
    )
    if record is None:
        print(f"session {args.session_id} did not appear", file=sys.stderr)
        return 1
    _print_json(record)
    return 0


def cmd_llm_check(args: argparse.Namespace) -> int:
    """`sfmirror llm check`."""
    servers = EdgeLlmSettings.from_env().servers()
    for i, server in enumerate(servers):
        key = "set" if server.api_key else "none"
        print(f"{i}\t{server.url}\tapi_key={key}\tca_cert={server.ca_cert or 'system'}")
    print(f"{len(servers)} edge server(s) OK", file=sys.stderr)
    return 0


def cmd_llm_ping(args: argparse.Namespace) -> int:
    """`sfmirror llm ping`: one request per server, in order."""
    task = _resolve_task(args)
    settings = EdgeLlmSettings.from_env()
    model = _model(args, task, settings)
    system = task.system if task else "You are a helpful assistant."
    pool = EdgePool(settings.servers())

    async def ping() -> int:
        failed = 0
        try:
            for i in range(len(pool)):
                try:
                    reply = await pool.complete(model, system, args.message, server=i)
                except MirrorError as e:
                    failed += 1
                    print(f"error: {e}", file=sys.stderr)
                    continue
                print(f"[{reply.server}] {reply.raw}")
                print(f"model={model} latency_s={reply.latency_s:.3f}", file=sys.stderr)
        finally:
            await pool.aclose()
        return 1 if failed else 0

    return asyncio.run(ping())


def _leaves(group: BaseExceptionGroup) -> Iterator[BaseException]:
    for exc in group.exceptions:
        if isinstance(exc, BaseExceptionGroup):
            yield from _leaves(exc)
        else:
            yield exc


def main(argv: list[str] | None = None) -> int:
    """Entry point for `sfmirror` and `python -m syncflow_artifacts_mirror`."""
    load_dotenv()
    args = build_parser().parse_args(argv)
    logging.basicConfig(
        level=logging.DEBUG if args.verbose else logging.INFO,
        format="%(asctime)s %(levelname)s %(name)s %(message)s",
    )
    # Keep request logs (which include URLs) out of normal output.
    for noisy in ("httpx", "openai"):
        logging.getLogger(noisy).setLevel(logging.DEBUG if args.verbose else logging.WARNING)
    try:
        return args.func(args)
    except MirrorError as e:
        print(f"error: {e}", file=sys.stderr)
        return 1
    except BaseExceptionGroup as eg:
        # Errors from inside the mirror's TaskGroup arrive grouped.
        errors = [e for e in _leaves(eg) if isinstance(e, MirrorError)]
        if not errors:
            raise
        print(f"error: {errors[0]}", file=sys.stderr)
        return 1
    except KeyboardInterrupt:
        return 130
