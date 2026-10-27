import pytest

from syncflow_artifacts_mirror.errors import MirrorError
from syncflow_artifacts_mirror.tasks import Task, list_tasks, load_task, load_task_file


def test_truck_task_is_packaged():
    assert "truck" in list_tasks()
    task = load_task("truck")
    assert "C2STEM" in task.system
    assert task.render("S0:hello") == "S0:hello"
    assert task.model


def test_unknown_task():
    with pytest.raises(MirrorError, match="unknown task"):
        load_task("nope")


def test_query_must_take_discourse():
    with pytest.raises(MirrorError, match="discourse"):
        Task.from_toml("bad", 'system = "s"\nquery = "no placeholder"')


def test_missing_system():
    with pytest.raises(MirrorError, match="system"):
        Task.from_toml("bad", 'query = "{discourse}"')


def test_task_file(tmp_path):
    path = tmp_path / "custom.toml"
    path.write_text('system = "Be brief."\nquery = "Summarize:\\n{discourse}\\n{{json}}"\n')
    task = load_task_file(path)
    assert task.name == "custom"
    assert task.model is None
    assert task.render("S0:hi") == "Summarize:\nS0:hi\n{json}"
