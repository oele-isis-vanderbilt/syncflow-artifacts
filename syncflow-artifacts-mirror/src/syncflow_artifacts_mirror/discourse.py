"""Turn transcript artifacts into `SPEAKER:DISCOURSE` lines for a prompt."""

from collections.abc import Iterable

from .models import Artifact


def _start(artifact: Artifact) -> str:
    # Same ordering as the server: speech start, falling back to publish time (both RFC 3339 UTC).
    return artifact.get("track_timestamp_start_utc") or artifact["timestamp_utc"]


def _speaker(label: str | None) -> str:
    """`spk_0` (AWS Transcribe) or `0` → `0`; missing → `?`."""
    return (label or "?").removeprefix("spk_")


def build_discourse(artifacts: Iterable[Artifact]) -> str:
    """One line per speaker turn, consecutive turns by the same speaker merged.

    Diarization labels restart per track, so they are qualified with a track
    number (`S0T2`) only when the artifacts span more than one track.
    """
    rows = sorted((a for a in artifacts if a.get("transcript", "").strip()), key=_start)
    tracks = sorted({a["track_id"] for a in rows})
    multi = len(tracks) > 1
    lines: list[tuple[str, list[str]]] = []
    for a in rows:
        who = f"S{_speaker(a.get('speaker_label'))}"
        if multi:
            who += f"T{tracks.index(a['track_id']) + 1}"
        if lines and lines[-1][0] == who:
            lines[-1][1].append(a["transcript"].strip())
        else:
            lines.append((who, [a["transcript"].strip()]))
    return "\n".join(f"{who}:{' '.join(parts)}" for who, parts in lines)
