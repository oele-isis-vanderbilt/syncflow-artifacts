use chrono::{TimeZone, Utc};
use dotenvy::dotenv;
use syncflow_artifacts::common::{
    AppConfig, ArtifactKind, BaseArtifact, HasArtifactMeta, TranscriptArtifact, WordInfo,
};
use syncflow_artifacts::error::AppError;
use syncflow_artifacts::redis::RedisClient;

use rand::RngExt;
use rand::seq::IndexedRandom;

pub fn random_transcript_artifacts(n: usize) -> Vec<TranscriptArtifact> {
    let speakers = [
        "participant_alice",
        "participant_bob",
        "participant_carol",
        "participant_dave",
        "participant_erin",
    ];
    let providers = ["deepgram", "assemblyai", "whisper-local", "google-stt"];
    let rooms = [
        "standup-room-1",
        "sales-call-42",
        "support-ticket-9081",
        "town-hall",
    ];
    let languages = ["en-US", "en-GB", "es-ES", "fr-FR"];
    let phrases = [
        "Can everyone hear me okay before we get started",
        "I think we should push that deadline back a week",
        "The numbers from last quarter look pretty solid",
        "Let's circle back on that after the demo",
        "Sorry, my connection dropped for a second there",
        "I'll send the follow-up notes right after this",
        "Does anyone have questions about the new pricing",
        "We're seeing a lot of traffic from the mobile app",
        "That's a great point, let's put it on the roadmap",
        "Can you share your screen so we can take a look",
        "I don't think that approach is going to scale well",
        "Let's take five minutes and reconvene after the break",
        "The client mentioned they want faster turnaround times",
        "I'm going to mute myself so the dog stops barking",
        "This is exactly the kind of feedback we needed",
        "Can we get an update on the migration timeline",
        "I'll loop in the design team before we finalize this",
        "That bug seems to only happen on the staging environment",
        "Let's make sure the release notes are ready by Friday",
        "Thanks everyone, I think that covers today's agenda",
    ];

    let mut rng = rand::rng();
    let mut cursor_secs: i64 = 0;

    (0..n)
        .map(|_i| {
            let transcript = phrases.choose(&mut rng).unwrap().to_string();

            // Randomize word timings: variable per-word duration and gap
            let mut t = 0.0f64;
            let words: Vec<WordInfo> = transcript
                .split_whitespace()
                .map(|w| {
                    let gap = rng.random_range(0.0..0.25);
                    let dur = rng.random_range(0.2..0.6);
                    let start = t + gap;
                    let end = start + dur;
                    t = end;
                    WordInfo {
                        word: w.to_string(),
                        start_time: start,
                        end_time: end,
                        confidence: rng.random_range(0.55..0.99),
                    }
                })
                .collect();

            // Random gap between artifacts so timestamps aren't perfectly periodic
            cursor_secs += rng.random_range(5..120);
            let base_ts = Utc.with_ymd_and_hms(2026, 9, 18, 9, 0, 0).unwrap()
                + chrono::Duration::seconds(cursor_secs);

            let audio_start = rng.random_range(0.0..3600.0);
            let audio_dur = rng.random_range(1.0..8.0);
            let audio_end = audio_start + audio_dur;

            let has_track_ts = rng.random_bool(0.85); // occasionally missing, like real data
            let track_start = if has_track_ts {
                Some(audio_start)
            } else {
                None
            };
            let track_end = if has_track_ts { Some(audio_end) } else { None };
            let track_start_utc = if has_track_ts { Some(base_ts) } else { None };
            let track_end_utc = if has_track_ts {
                Some(base_ts + chrono::Duration::milliseconds((audio_dur * 1000.0) as i64))
            } else {
                None
            };

            TranscriptArtifact {
                base: BaseArtifact {
                    topic: "agent-artifacts".to_string(),
                    kind: ArtifactKind::Transcript,
                    provider: providers.choose(&mut rng).unwrap().to_string(),
                    timestamp_utc: base_ts,
                    participant_id: speakers.choose(&mut rng).unwrap().to_string(),
                    track_id: format!("track_{:04}", rng.random_range(0..10_000)),
                    room_name: rooms.choose(&mut rng).unwrap().to_string(),
                    session_id: Some(format!("session_{:04}", rng.random_range(0..100))),
                },
                audio_start_time: audio_start,
                audio_end_time: audio_end,
                track_timestamp_start: track_start,
                track_timestamp_end: track_end,
                track_timestamp_start_utc: track_start_utc,
                track_timestamp_end_utc: track_end_utc,
                transcript,
                confidence: rng.random_range(0.6f32..0.99f32),
                is_final: rng.random_bool(0.75), // ~75% final, rest interim
                language_code: languages.choose(&mut rng).unwrap().to_string(),
                detected_language: None,
                speaker_label: None,
                channel: None,
                words,
            }
        })
        .collect()
}

#[tokio::main]
async fn main() -> Result<(), AppError> {
    dotenv().ok();
    let app_config = AppConfig::build(None)?;
    let mut redis_client = RedisClient::new_from_config(&app_config.redis).await?;
    let transcripts = random_transcript_artifacts(100);
    println!(
        "Generated {} random transcript artifacts.",
        transcripts.len()
    );

    for (i, artifact) in transcripts.iter().enumerate() {
        println!("Artifact {}: {:?}", i + 1, artifact);
    }
    for artifact in transcripts.iter() {
        // Only commit finalized segments
        if !artifact.is_final {
            continue;
        }

        let score = artifact
            .track_timestamp_start
            .unwrap_or(artifact.audio_start_time)
            * 1000.0; // ms, consistent with timestamp_millis elsewhere

        // One JSON object stored once, referenced by both ZSETs
        let object_key = format!(
            "transcript:obj:{}:{}:{}",
            artifact.room_name(),
            artifact.participant_id(),
            artifact.timestamp_utc().timestamp_millis()
        ) + &format!(":{}", artifact.base.timestamp_utc.timestamp_millis());

        // Track-level ZSET (per connection)
        let track_zset_key = format!(
            "transcript:{}:{}:{}",
            artifact.base.room_name, artifact.base.participant_id, artifact.base.track_id
        );

        // Participant-level ZSET (merged across reconnects)
        let participant_zset_key = format!(
            "transcript:{}:{}",
            artifact.base.room_name, artifact.base.participant_id
        );

        redis_client
            .put_json_with_zset(&track_zset_key, &object_key, score, artifact, Some(60))
            .await?;

        // Second ZSET just needs the member added, not the JSON re-stored —
        // but if put_json_with_zset always writes the JSON too, this call
        // will harmlessly overwrite the same object_key with identical data.
        redis_client
            .put_json_with_zset(
                &participant_zset_key,
                &object_key,
                score,
                artifact,
                Some(60),
            )
            .await?;
    }
    Ok(())
}
