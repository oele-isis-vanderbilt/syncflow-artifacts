//! Redis key layout.
//!
//! Every per-session key starts with the `{session:<sid>}` hash tag, so a session's
//! record, artifacts and indexes share one cluster slot and can be written in a single
//! `MULTI`. Global keys carry no tag and must never share a `MULTI` with session keys.

use crate::redis::ClientError;

/// Global sorted set of active (queued, launching, running) session keys, scored by start time.
pub const SESSIONS_ACTIVE_KEY: &str = "sessions:active";

/// Global sorted set of all session keys within TTL, scored by start time.
pub const SESSIONS_ALL_KEY: &str = "sessions:all";

/// Returns the `{session:<sid>}` hash tag, rejecting IDs that would break it.
fn session_tag(session_id: &str) -> Result<String, ClientError> {
    if session_id.is_empty() || session_id.contains(['{', '}']) {
        return Err(ClientError::InvalidKeyComponent {
            field: "session_id",
        });
    }
    Ok(format!("{{session:{session_id}}}"))
}

/// Key of a session's record: `{session:<sid>}:meta`.
pub fn session_key(session_id: &str) -> Result<String, ClientError> {
    Ok(format!("{}:meta", session_tag(session_id)?))
}

/// Session ID from a session record key (`{session:<sid>}:meta`); `None` for any other key.
pub fn session_id_from_key(key: &str) -> Option<&str> {
    let sid = key.strip_prefix("{session:")?.strip_suffix("}:meta")?;
    (!sid.is_empty() && !sid.contains(['{', '}'])).then_some(sid)
}

/// Key of one artifact:`{session:<sid>}:artifact:<kind>:<pid>:<artifact_id>`.
pub fn artifact_key(
    session_id: &str,
    kind: &str,
    participant_id: &str,
    artifact_id: &str,
) -> Result<String, ClientError> {
    Ok(format!(
        "{}:artifact:{kind}:{participant_id}:{artifact_id}",
        session_tag(session_id)?
    ))
}

/// Key of a participant's time-ordered artifact index: `{session:<sid>}:idx:<kind>:<pid>`.
pub fn artifact_index_key(
    session_id: &str,
    kind: &str,
    participant_id: &str,
) -> Result<String, ClientError> {
    Ok(format!(
        "{}:idx:{kind}:{participant_id}",
        session_tag(session_id)?
    ))
}

/// Hash tag of a key per the cluster spec: from the first `{` to the next `}`, if non-empty.
pub(crate) fn hash_tag(key: &str) -> Option<&str> {
    let start = key.find('{')? + 1;
    let len = key[start..].find('}')?;
    (len > 0).then(|| &key[start..start + len])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_expected_keys() {
        assert_eq!(session_key("abc").unwrap(), "{session:abc}:meta");
        assert_eq!(
            artifact_key("abc", "transcript", "p42", "u1").unwrap(),
            "{session:abc}:artifact:transcript:p42:u1"
        );
        assert_eq!(
            artifact_index_key("abc", "transcript", "p42").unwrap(),
            "{session:abc}:idx:transcript:p42"
        );
    }

    #[test]
    fn session_id_round_trips_through_session_key() {
        for sid in ["abc", "test-session", "a:b"] {
            assert_eq!(session_id_from_key(&session_key(sid).unwrap()), Some(sid));
        }
        for other in [
            "{session:}:meta",
            "{session:abc}:idx:transcript:p",
            "sessions:active",
            "{session:a}b}:meta",
        ] {
            assert_eq!(session_id_from_key(other), None, "{other}");
        }
    }

    #[test]
    fn session_keys_share_one_hash_tag() {
        let keys = [
            session_key("abc").unwrap(),
            artifact_key("abc", "transcript", "p:{42}", "u1").unwrap(),
            artifact_index_key("abc", "transcript", "p:{42}").unwrap(),
        ];
        for key in &keys {
            assert_eq!(hash_tag(key), Some("session:abc"), "{key}");
        }
    }

    #[test]
    fn rejects_session_ids_that_break_the_tag() {
        for bad in ["", "ab}c", "a{bc", "{x}"] {
            assert!(
                matches!(
                    session_key(bad),
                    Err(ClientError::InvalidKeyComponent {
                        field: "session_id"
                    })
                ),
                "{bad:?}"
            );
            assert!(artifact_key(bad, "transcript", "p", "u").is_err());
            assert!(artifact_index_key(bad, "transcript", "p").is_err());
        }
    }

    #[test]
    fn global_keys_have_no_hash_tag() {
        assert_eq!(hash_tag(SESSIONS_ACTIVE_KEY), None);
        assert_eq!(hash_tag(SESSIONS_ALL_KEY), None);
    }

    #[test]
    fn hash_tag_follows_cluster_rules() {
        assert_eq!(hash_tag("{a}:b"), Some("a"));
        assert_eq!(hash_tag("x{a}{b}"), Some("a"));
        assert_eq!(hash_tag("{}:b"), None);
        assert_eq!(hash_tag("{a:b"), None);
        assert_eq!(hash_tag("plain"), None);
    }
}
