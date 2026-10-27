from syncflow_artifacts_mirror.discourse import build_discourse


def test_orders_by_speech_start(monitor_event):
    # The fixture lists the later utterance first.
    assert build_discourse(monitor_event["artifacts"]) == (
        "S0:Set x velocity to fifteen.\nS1:Then the truck has to slow down."
    )


def test_merges_consecutive_turns_and_skips_blank(monitor_event):
    a, b = monitor_event["artifacts"]
    b = {**b, "speaker_label": "1"}
    blank = {**a, "transcript": "  "}
    assert build_discourse([a, b, blank]) == (
        "S1:Set x velocity to fifteen. Then the truck has to slow down."
    )


def test_qualifies_speakers_across_tracks(monitor_event):
    a, b = monitor_event["artifacts"]
    a = {**a, "track_id": "TR_z"}
    assert build_discourse([a, b]) == (
        "S0T1:Set x velocity to fifteen.\nS1T2:Then the truck has to slow down."
    )


def test_missing_speaker_label(monitor_event):
    a = {**monitor_event["artifacts"][0], "speaker_label": None}
    assert build_discourse([a]).startswith("S?:")


def test_empty():
    assert build_discourse([]) == ""


def test_strips_spk_prefix(monitor_event):
    a = {**monitor_event["artifacts"][0], "speaker_label": "spk_3"}
    assert build_discourse([a]).startswith("S3:")
