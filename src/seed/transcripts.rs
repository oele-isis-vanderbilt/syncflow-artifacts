//! Deterministic generator of fake transcript artifacts for test sessions.
//!
//! Each participant speaks a series of short utterances made of common English words.
//! Timing mimics a live group session: participants join a few minutes apart, words
//! take 0.2–0.55 s, and utterances are separated by pauses of a few seconds while
//! others talk. The same `TranscriptPlan` (including `rng_seed`) always produces the
//! same artifacts, so reseeding overwrites instead of adding duplicates.

use chrono::{DateTime, Duration, Utc};
use rand::{RngExt, SeedableRng, distr::Alphanumeric, rngs::StdRng};

use crate::common::{Artifact, ArtifactKind, BaseArtifact, TranscriptArtifact, WordInfo};

/// Common English words that utterances are built from.
const WORDS: &[&str] = &[
    "the",
    "be",
    "to",
    "of",
    "and",
    "a",
    "in",
    "that",
    "have",
    "it",
    "for",
    "not",
    "on",
    "with",
    "he",
    "as",
    "you",
    "do",
    "at",
    "this",
    "but",
    "his",
    "by",
    "from",
    "they",
    "we",
    "say",
    "her",
    "she",
    "or",
    "an",
    "will",
    "my",
    "one",
    "all",
    "would",
    "there",
    "their",
    "what",
    "so",
    "up",
    "out",
    "if",
    "about",
    "who",
    "get",
    "which",
    "go",
    "me",
    "when",
    "make",
    "can",
    "like",
    "time",
    "no",
    "just",
    "him",
    "know",
    "take",
    "people",
    "into",
    "year",
    "your",
    "good",
    "some",
    "could",
    "them",
    "see",
    "other",
    "than",
    "then",
    "now",
    "look",
    "only",
    "come",
    "its",
    "over",
    "think",
    "also",
    "back",
    "after",
    "use",
    "two",
    "how",
    "our",
    "work",
    "first",
    "well",
    "way",
    "even",
    "new",
    "want",
    "because",
    "any",
    "these",
    "give",
    "day",
    "most",
    "us",
    "is",
    "are",
    "was",
    "were",
    "had",
    "did",
    "said",
    "made",
    "found",
    "here",
    "where",
    "why",
    "really",
    "maybe",
    "yeah",
    "okay",
    "right",
    "idea",
    "question",
    "answer",
    "problem",
    "group",
    "number",
    "water",
    "plant",
    "light",
    "energy",
    "sun",
    "earth",
    "model",
    "data",
    "graph",
    "line",
    "change",
    "start",
    "finish",
    "next",
    "last",
    "same",
    "different",
    "together",
    "should",
    "might",
    "need",
    "try",
    "show",
    "write",
    "read",
    "point",
    "part",
    "place",
    "thing",
    "much",
    "more",
    "less",
    "big",
    "small",
    "long",
    "little",
    "great",
    "sure",
    "team",
    "class",
    "teacher",
    "student",
    "page",
    "picture",
    "experiment",
    "result",
    "test",
    "measure",
    "build",
    "move",
];

/// Inputs for generating one session's transcripts.
#[derive(Debug, Clone)]
pub struct TranscriptPlan {
    /// Session the artifacts belong to; also used as the LiveKit room name.
    pub session_id: String,
    /// Participant IDs, one transcript stream each.
    pub participants: Vec<String>,
    /// When the session started; participants join shortly after.
    pub session_start: DateTime<Utc>,
    /// Inclusive range of artifacts per participant.
    pub per_participant: std::ops::RangeInclusive<usize>,
    /// Seed for all randomness, so output is reproducible.
    pub rng_seed: u64,
}

/// One participant's generated artifacts, in time order, with stable IDs.
#[derive(Debug, Clone)]
pub struct ParticipantTranscripts {
    pub participant_id: String,
    /// `(artifact_id, artifact)` pairs, ordered by `timestamp_utc`.
    pub artifacts: Vec<(String, Artifact)>,
}

/// Generates transcripts for every participant in the plan.
pub fn generate(plan: &TranscriptPlan) -> Vec<ParticipantTranscripts> {
    plan.participants
        .iter()
        .enumerate()
        .map(|(index, participant_id)| {
            // One RNG per participant keeps each stream stable if the list changes.
            let mut rng = StdRng::seed_from_u64(plan.rng_seed ^ ((index as u64 + 1) * 0x9E37_79B9));
            generate_participant(plan, participant_id, &mut rng)
        })
        .collect()
}

fn generate_participant(
    plan: &TranscriptPlan,
    participant_id: &str,
    rng: &mut StdRng,
) -> ParticipantTranscripts {
    let count = rng.random_range(plan.per_participant.clone());
    // Participants join within the first three minutes; their audio track starts then.
    let track_start = plan.session_start + millis(rng.random_range(5_000..180_000));
    let track_id = format!(
        "TR_{}",
        (0..14)
            .map(|_| char::from(rng.sample(Alphanumeric)))
            .collect::<String>()
    );

    // Seconds since the track started.
    let mut cursor = rng.random_range(1.0..6.0);
    let artifacts = (0..count)
        .map(|n| {
            let words = utterance_words(rng, &mut cursor);
            let artifact = transcript(plan, participant_id, &track_id, track_start, words, rng);
            // Pause while others in the group talk.
            cursor += rng.random_range(1.5..20.0);
            (format!("seed-{:04}", n + 1), artifact)
        })
        .collect();

    ParticipantTranscripts {
        participant_id: participant_id.to_string(),
        artifacts,
    }
}

/// Builds one utterance's words starting at `cursor`, advancing it past the last word.
fn utterance_words(rng: &mut StdRng, cursor: &mut f64) -> Vec<WordInfo> {
    let len = rng.random_range(3..=14);
    let question = rng.random_range(0..100) < 15;
    (0..len)
        .map(|i| {
            let mut word = WORDS[rng.random_range(0..WORDS.len())].to_string();
            if i == 0 {
                word = capitalize(&word);
            }
            if i == len - 1 {
                word.push(if question { '?' } else { '.' });
            }
            let start_time = *cursor;
            let end_time = start_time + rng.random_range(0.18..0.55);
            *cursor = end_time + rng.random_range(0.02..0.12);
            WordInfo {
                word,
                start_time: round3(start_time),
                end_time: round3(end_time),
                confidence: round3(rng.random_range(0.80..0.995)),
            }
        })
        .collect()
}

fn transcript(
    plan: &TranscriptPlan,
    participant_id: &str,
    track_id: &str,
    track_start: DateTime<Utc>,
    words: Vec<WordInfo>,
    rng: &mut StdRng,
) -> Artifact {
    let audio_start = words.first().map_or(0.0, |w| w.start_time);
    let audio_end = words.last().map_or(0.0, |w| w.end_time);
    let start_utc = track_start + millis((audio_start * 1_000.0) as i64);
    let end_utc = track_start + millis((audio_end * 1_000.0) as i64);
    let confidence = words.iter().map(|w| w.confidence).sum::<f64>() / words.len().max(1) as f64;
    let text = words
        .iter()
        .map(|w| w.word.as_str())
        .collect::<Vec<_>>()
        .join(" ");

    Artifact::Transcript(TranscriptArtifact {
        base: BaseArtifact {
            session_id: Some(plan.session_id.clone()),
            topic: "agent-artifacts".to_string(),
            kind: ArtifactKind::Transcript,
            provider: "aws-transcribe".to_string(),
            // The final transcript arrives shortly after the speaker stops.
            timestamp_utc: end_utc + millis(rng.random_range(150..700)),
            participant_id: participant_id.to_string(),
            participant_identity: Some(participant_id.to_string()),
            track_id: track_id.to_string(),
            room_name: plan.session_id.clone(),
        },
        audio_start_time: audio_start,
        audio_end_time: audio_end,
        // Track timestamps are microseconds since the track started.
        track_timestamp_start: Some((audio_start * 1_000_000.0).round()),
        track_timestamp_end: Some((audio_end * 1_000_000.0).round()),
        track_timestamp_start_utc: Some(start_utc),
        track_timestamp_end_utc: Some(end_utc),
        transcript: text,
        confidence: round3(confidence) as f32,
        is_final: true,
        language_code: "en-US".to_string(),
        detected_language: None,
        speaker_label: Some("spk_0".to_string()),
        channel: None,
        words,
    })
}

fn millis(ms: i64) -> Duration {
    Duration::milliseconds(ms)
}

fn round3(value: f64) -> f64 {
    (value * 1_000.0).round() / 1_000.0
}

fn capitalize(word: &str) -> String {
    let mut chars = word.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(chars).collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan() -> TranscriptPlan {
        TranscriptPlan {
            session_id: "test-session".to_string(),
            participants: (2601..=2610).map(|n| format!("ssmv{n}")).collect(),
            session_start: "2026-10-15T14:00:00Z".parse().unwrap(),
            per_participant: 90..=100,
            rng_seed: 42,
        }
    }

    #[test]
    fn generates_90_to_100_ordered_transcripts_per_participant() {
        let plan = plan();
        let generated = generate(&plan);
        assert_eq!(generated.len(), 10);
        assert_eq!(generated[0].participant_id, "ssmv2601");
        assert_eq!(generated[9].participant_id, "ssmv2610");

        for p in &generated {
            assert!(
                (90..=100).contains(&p.artifacts.len()),
                "{}",
                p.participant_id
            );
            let mut last = plan.session_start;
            for (_, artifact) in &p.artifacts {
                let Artifact::Transcript(t) = artifact;
                assert_eq!(t.base.session_id.as_deref(), Some("test-session"));
                assert_eq!(t.base.participant_id, p.participant_id);
                assert!(t.base.timestamp_utc > last, "timestamps must increase");
                assert!(t.audio_end_time > t.audio_start_time);
                assert!((3..=14).contains(&t.words.len()));
                assert_eq!(t.transcript.split(' ').count(), t.words.len());
                last = t.base.timestamp_utc;
            }
            // Whole stream fits a realistic session length (well under two hours).
            assert!(last - plan.session_start < Duration::hours(2));
        }
    }

    #[test]
    fn same_seed_gives_same_output() {
        let a = serde_json::to_string(&generate(&plan())[3].artifacts).unwrap();
        let b = serde_json::to_string(&generate(&plan())[3].artifacts).unwrap();
        assert_eq!(a, b);
    }

    #[test]
    fn artifacts_round_trip_through_serde() {
        let generated = generate(&plan());
        let (_, artifact) = &generated[0].artifacts[0];
        let json = serde_json::to_string(artifact).unwrap();
        let parsed: Artifact = serde_json::from_str(&json).unwrap();
        assert_eq!(serde_json::to_string(&parsed).unwrap(), json);
    }
}
