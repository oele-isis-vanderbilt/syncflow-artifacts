//! `seed` subcommand: writes generated test transcripts to Redis with no TTL.
//!
//! Reruns are idempotent, so it can run before every orchestrator start: generated
//! artifacts use stable IDs (`seed-0001`, ...) and overwrite in place, then any other
//! transcripts of those participants in the session are removed. Existing data stays
//! queryable throughout.

pub mod transcripts;

use chrono::{DateTime, Utc};
use thiserror::Error;

use crate::{
    common::{ArtifactKind, ArtifactsCrud, ArtifactsCrudError, RedisConfig},
    redis::{ClientError, KeyTtl, RedisClient},
};
use transcripts::TranscriptPlan;

/// Session ID used when `--session-id` is not given.
pub const DEFAULT_SESSION_ID: &str = "test-session";
const DEFAULT_START: &str = "2026-10-15T14:00:00Z";
const DEFAULT_RNG_SEED: u64 = 42;
const ARTIFACTS_PER_PARTICIPANT: std::ops::RangeInclusive<usize> = 90..=100;

/// Errors from the `seed` subcommand.
#[derive(Debug, Error)]
pub enum SeedError {
    #[error("Invalid value for {flag}: {reason}")]
    InvalidArgument { flag: &'static str, reason: String },

    #[error("Unknown argument: {0}")]
    UnknownArgument(String),

    #[error(transparent)]
    Redis(#[from] ClientError),

    #[error(transparent)]
    Artifacts(#[from] ArtifactsCrudError),
}

/// Parses `seed` flags (everything after the subcommand) into a plan.
///
/// Flags: `--session-id <id>`, `--participants <a,b,...>`, `--start <RFC 3339>`, `--rng-seed <u64>`.
pub fn parse_args(args: &[String]) -> Result<TranscriptPlan, SeedError> {
    let mut plan = TranscriptPlan {
        session_id: DEFAULT_SESSION_ID.to_string(),
        participants: (2601..=2610).map(|n| format!("ssmv{n}")).collect(),
        session_start: parse_start(DEFAULT_START)?,
        per_participant: ARTIFACTS_PER_PARTICIPANT,
        rng_seed: DEFAULT_RNG_SEED,
    };

    let mut iter = args.iter();
    while let Some(flag) = iter.next() {
        let mut value = |flag: &'static str| {
            iter.next()
                .filter(|v| !v.trim().is_empty())
                .ok_or(SeedError::InvalidArgument {
                    flag,
                    reason: "missing value".to_string(),
                })
        };
        match flag.as_str() {
            "--session-id" => plan.session_id = value("--session-id")?.clone(),
            "--participants" => {
                plan.participants = value("--participants")?
                    .split(',')
                    .map(str::trim)
                    .filter(|p| !p.is_empty())
                    .map(str::to_string)
                    .collect();
            }
            "--start" => plan.session_start = parse_start(value("--start")?)?,
            "--rng-seed" => {
                plan.rng_seed =
                    value("--rng-seed")?
                        .parse()
                        .map_err(|e| SeedError::InvalidArgument {
                            flag: "--rng-seed",
                            reason: format!("{e}"),
                        })?;
            }
            other => return Err(SeedError::UnknownArgument(other.to_string())),
        }
    }
    Ok(plan)
}

fn parse_start(value: &str) -> Result<DateTime<Utc>, SeedError> {
    value
        .parse::<DateTime<Utc>>()
        .map_err(|e| SeedError::InvalidArgument {
            flag: "--start",
            reason: format!("{e} (expected RFC 3339, e.g. {DEFAULT_START})"),
        })
}

/// Generates the plan's transcripts and writes them without expiry; returns the total written.
pub async fn run(redis_config: &RedisConfig, plan: &TranscriptPlan) -> Result<usize, SeedError> {
    let crud = ArtifactsCrud::new(RedisClient::new_from_config(redis_config).await?);
    let kind = ArtifactKind::Transcript.to_string();
    let mut total = 0;

    for participant in transcripts::generate(plan) {
        for (artifact_id, artifact) in &participant.artifacts {
            crud.store_artifact_with(artifact, artifact_id, KeyTtl::Persist)
                .await?;
        }
        let ids: Vec<String> = participant
            .artifacts
            .iter()
            .map(|(id, _)| id.clone())
            .collect();
        let removed = crud
            .prune_participant_artifacts(&kind, &plan.session_id, &participant.participant_id, &ids)
            .await?;
        total += participant.artifacts.len();
        tracing::info!(
            session_id = %plan.session_id,
            participant = %participant.participant_id,
            written = participant.artifacts.len(),
            removed,
            "seeded transcripts"
        );
    }
    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn defaults_match_test_session() {
        let plan = parse_args(&[]).unwrap();
        assert_eq!(plan.session_id, "test-session");
        assert_eq!(plan.participants.len(), 10);
        assert_eq!(plan.participants[0], "ssmv2601");
        assert_eq!(plan.participants[9], "ssmv2610");
    }

    #[test]
    fn parses_flags() {
        let plan = parse_args(&args(&[
            "--session-id",
            "s1",
            "--participants",
            "a, b",
            "--start",
            "2026-01-02T03:04:05Z",
            "--rng-seed",
            "7",
        ]))
        .unwrap();
        assert_eq!(plan.session_id, "s1");
        assert_eq!(plan.participants, vec!["a", "b"]);
        assert_eq!(plan.session_start.to_rfc3339(), "2026-01-02T03:04:05+00:00");
        assert_eq!(plan.rng_seed, 7);
    }

    #[test]
    fn rejects_bad_flags() {
        assert!(matches!(
            parse_args(&args(&["--nope"])),
            Err(SeedError::UnknownArgument(_))
        ));
        assert!(parse_args(&args(&["--session-id"])).is_err());
        assert!(parse_args(&args(&["--start", "yesterday"])).is_err());
        assert!(parse_args(&args(&["--rng-seed", "-1"])).is_err());
    }
}
