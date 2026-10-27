import pytest

from syncflow_artifacts_mirror.cli import build_parser, main


def test_tasks_list(capsys):
    assert main(["tasks", "list"]) == 0
    assert capsys.readouterr().out.startswith("truck\t")


def test_tasks_show_query(capsys):
    assert main(["tasks", "show", "truck", "--query"]) == 0
    assert "{discourse}" in capsys.readouterr().out


def test_unknown_task_is_a_clean_error(capsys):
    assert main(["tasks", "show", "nope"]) == 1
    assert "unknown task" in capsys.readouterr().err


def test_session_id_conflicts_with_latest_source(capsys):
    assert main(["run", "--source", "latest", "--session-id", "x"]) == 1
    assert "can't be combined" in capsys.readouterr().err


def test_syncflow_source_reports_not_implemented(capsys):
    assert main(["--base-url", "http://127.0.0.1:9", "run", "--source", "syncflow"]) == 1
    assert "not implemented" in capsys.readouterr().err


def test_task_without_edge_url(monkeypatch, capsys):
    monkeypatch.setenv("EDGESERVE_URL", "")
    assert main(["run", "--session-id", "x", "--task", "truck"]) == 1
    assert "EDGESERVE_URL" in capsys.readouterr().err


def test_durations():
    args = build_parser().parse_args(["run", "--poll-interval", "2m", "--flush-after", "5s"])
    assert (args.poll_interval, args.flush_after) == (120.0, 5.0)


def test_task_flags_are_exclusive():
    with pytest.raises(SystemExit):
        build_parser().parse_args(["run", "--task", "truck", "--task-file", "x.toml"])


def test_model_precedence(monkeypatch):
    from syncflow_artifacts_mirror.cli import _model
    from syncflow_artifacts_mirror.settings import EdgeLlmSettings
    from syncflow_artifacts_mirror.tasks import load_task

    monkeypatch.setenv("EDGESERVE_MODEL", "env-model")
    settings = EdgeLlmSettings.from_env()
    truck = load_task("truck")
    parse = build_parser().parse_args
    assert _model(parse(["run", "--model", "cli-model"]), truck, settings) == "cli-model"
    assert _model(parse(["run"]), truck, settings) == truck.model
    assert _model(parse(["run"]), None, settings) == "env-model"


def test_llm_check(monkeypatch, capsys, tmp_path):
    cert = tmp_path / "ca.crt"
    cert.write_text("x")
    monkeypatch.setenv("EDGESERVE_URL", "https://a/v1,https://b/v1")
    monkeypatch.setenv("EDGESERVE_API_KEY", "secret-a,secret-b")
    monkeypatch.setenv("CA_CERT_LOC", str(cert))
    assert main(["llm", "check"]) == 0
    out = capsys.readouterr()
    assert "0\thttps://a/v1\tapi_key=set" in out.out and "1\thttps://b/v1" in out.out
    assert "secret" not in out.out + out.err
    assert "2 edge server(s) OK" in out.err


def test_llm_check_invalid(monkeypatch, capsys):
    monkeypatch.setenv("EDGESERVE_URL", "https://a/v1,https://b/v1")
    monkeypatch.setenv("EDGESERVE_API_KEY", "k1,k2,k3")
    monkeypatch.setenv("CA_CERT_LOC", "")
    assert main(["llm", "check"]) == 1
    assert "EDGESERVE_API_KEY has 3 values" in capsys.readouterr().err


def test_run_output_flags():
    args = build_parser().parse_args(["run", "--out-dir", "data/runs", "--return-record"])
    assert (args.out_dir, args.return_record) == ("data/runs", True)
    assert build_parser().parse_args(["run"]).return_record is False
