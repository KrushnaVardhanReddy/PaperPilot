use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use thiserror::Error;

const GENESIS_PREV_HASH: &str =
    "0000000000000000000000000000000000000000000000000000000000000000";

/// A single tamper-evident audit log entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuditEvent {
    pub seq: u64,
    pub timestamp_unix: u64,
    pub actor: String,
    pub action: String,
    pub resource: String,
    pub outcome: String,
    pub metadata: serde_json::Value,
    pub prev_hash: String,
    pub entry_hash: String,
}

/// Errors produced by audit log operations.
#[derive(Debug, Error)]
pub enum AuditError {
    #[error("audit I/O error: {0}")]
    IoError(String),
    #[error("audit parse error: {0}")]
    ParseError(String),
    #[error("tampered audit chain at seq {seq}: expected {expected}, actual {actual}")]
    TamperedChain {
        seq: u64,
        expected: String,
        actual: String,
    },
}

/// Append-only, SHA-256 hash-chained audit log.
#[derive(Debug, Clone, Default)]
pub struct AuditLog {
    events: Vec<AuditEvent>,
}

impl AuditLog {
    /// Creates an empty audit log.
    pub fn new() -> Self {
        Self { events: Vec::new() }
    }

    /// Returns a slice of all recorded audit events.
    pub fn events(&self) -> &[AuditEvent] {
        &self.events
    }

    /// Returns a mutable reference to the underlying events vector.
    pub fn events_mut(&mut self) -> &mut Vec<AuditEvent> {
        &mut self.events
    }

    /// Appends a new event to the chain, computing its `seq`, `prev_hash`, and `entry_hash`.
    pub fn append(
        &mut self,
        timestamp_unix: u64,
        actor: impl Into<String>,
        action: impl Into<String>,
        resource: impl Into<String>,
        outcome: impl Into<String>,
        metadata: serde_json::Value,
    ) -> &AuditEvent {
        let seq = self.events.len() as u64;
        let prev_hash = self
            .events
            .last()
            .map(|e| e.entry_hash.clone())
            .unwrap_or_else(|| GENESIS_PREV_HASH.to_string());

        let actor = actor.into();
        let action = action.into();
        let resource = resource.into();
        let outcome = outcome.into();

        let entry_hash = compute_entry_hash(
            seq,
            timestamp_unix,
            &actor,
            &action,
            &resource,
            &outcome,
            &metadata,
            &prev_hash,
        );

        self.events.push(AuditEvent {
            seq,
            timestamp_unix,
            actor,
            action,
            resource,
            outcome,
            metadata,
            prev_hash,
            entry_hash,
        });

        self.events.last().expect("event just pushed")
    }

    /// Verifies the integrity of the entire hash chain.
    pub fn verify_chain(&self) -> Result<(), AuditError> {
        let mut expected_prev = GENESIS_PREV_HASH.to_string();

        for (idx, event) in self.events.iter().enumerate() {
            let expected_seq = idx as u64;
            if event.seq != expected_seq {
                return Err(AuditError::TamperedChain {
                    seq: expected_seq,
                    expected: expected_seq.to_string(),
                    actual: event.seq.to_string(),
                });
            }

            if event.prev_hash != expected_prev {
                return Err(AuditError::TamperedChain {
                    seq: event.seq,
                    expected: expected_prev,
                    actual: event.prev_hash.clone(),
                });
            }

            let expected_hash = compute_entry_hash(
                event.seq,
                event.timestamp_unix,
                &event.actor,
                &event.action,
                &event.resource,
                &event.outcome,
                &event.metadata,
                &event.prev_hash,
            );

            if event.entry_hash != expected_hash {
                return Err(AuditError::TamperedChain {
                    seq: event.seq,
                    expected: expected_hash,
                    actual: event.entry_hash.clone(),
                });
            }

            expected_prev = event.entry_hash.clone();
        }

        Ok(())
    }

    /// Serializes the audit log as a SIEM-compatible JSON array.
    pub fn to_siem_json(&self) -> Result<String, AuditError> {
        serde_json::to_string_pretty(&self.events)
            .map_err(|e| AuditError::ParseError(e.to_string()))
    }

    /// Persists the audit log as newline-delimited JSON (JSONL).
    #[cfg(not(target_arch = "wasm32"))]
    pub fn save_jsonl(&self, path: &std::path::Path) -> Result<(), AuditError> {
        use std::io::Write;

        let mut file =
            std::fs::File::create(path).map_err(|e| AuditError::IoError(e.to_string()))?;
        for event in &self.events {
            let line =
                serde_json::to_string(event).map_err(|e| AuditError::ParseError(e.to_string()))?;
            writeln!(file, "{line}").map_err(|e| AuditError::IoError(e.to_string()))?;
        }
        Ok(())
    }

    /// Loads an audit log from a JSONL file.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn load_jsonl(path: &std::path::Path) -> Result<Self, AuditError> {
        let content =
            std::fs::read_to_string(path).map_err(|e| AuditError::IoError(e.to_string()))?;
        let mut events = Vec::new();
        for (line_idx, line) in content.lines().enumerate() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            let event: AuditEvent = serde_json::from_str(trimmed).map_err(|e| {
                AuditError::ParseError(format!("line {}: {}", line_idx + 1, e))
            })?;
            events.push(event);
        }
        Ok(Self { events })
    }
}

#[allow(clippy::too_many_arguments)]
fn compute_entry_hash(
    seq: u64,
    timestamp_unix: u64,
    actor: &str,
    action: &str,
    resource: &str,
    outcome: &str,
    metadata: &serde_json::Value,
    prev_hash: &str,
) -> String {
    let mut hasher = Sha256::new();
    let payload = format!(
        "{}|{}|{}|{}|{}|{}|{}|{}",
        seq, timestamp_unix, actor, action, resource, outcome, metadata, prev_hash
    );
    hasher.update(payload.as_bytes());
    let digest = hasher.finalize();
    hex_lower(&digest)
}

fn hex_lower(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn append_and_verify_chain_passes() {
        let mut log = AuditLog::new();
        log.append(
            1_700_000_000,
            "alice@corp.io",
            "license.verify",
            "license.key",
            "allow",
            json!({"seats": 50}),
        );
        log.append(
            1_700_000_005,
            "bob@corp.io",
            "pdf.sign",
            "contract.pdf",
            "success",
            json!({"pages": 12}),
        );
        log.append(
            1_700_000_010,
            "system",
            "audit.export",
            "siem",
            "success",
            json!({}),
        );

        assert_eq!(log.events().len(), 3);
        assert!(log.verify_chain().is_ok());
    }

    #[test]
    fn tampering_middle_action_or_actor_fails() {
        let mut log = AuditLog::new();
        log.append(100, "alice", "login", "auth", "ok", json!({}));
        log.append(101, "bob", "read", "doc.pdf", "ok", json!({}));
        log.append(102, "carol", "logout", "auth", "ok", json!({}));

        log.events_mut()[1].action = "delete".to_string();
        let err = log.verify_chain().unwrap_err();
        assert!(matches!(err, AuditError::TamperedChain { seq: 1, .. }));

        // Restore action, tamper actor instead
        log.events_mut()[1].action = "read".to_string();
        log.events_mut()[1].actor = "mallory".to_string();
        let err = log.verify_chain().unwrap_err();
        assert!(matches!(err, AuditError::TamperedChain { seq: 1, .. }));
    }

    #[test]
    fn tampering_prev_hash_fails() {
        let mut log = AuditLog::new();
        log.append(100, "alice", "login", "auth", "ok", json!({}));
        log.append(101, "bob", "read", "doc.pdf", "ok", json!({}));

        log.events_mut()[1].prev_hash = "f".repeat(64);
        let err = log.verify_chain().unwrap_err();
        assert!(matches!(err, AuditError::TamperedChain { seq: 1, .. }));
    }

    #[test]
    fn jsonl_round_trip_and_siem_json() {
        let mut log = AuditLog::new();
        log.append(100, "alice", "login", "auth", "ok", json!({"ip": "10.0.0.1"}));
        log.append(101, "bob", "export", "report.pdf", "ok", json!({"siem": true}));

        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("audit.jsonl");

        log.save_jsonl(&path).expect("save_jsonl");
        let loaded = AuditLog::load_jsonl(&path).expect("load_jsonl");
        assert_eq!(loaded.events(), log.events());
        assert!(loaded.verify_chain().is_ok());

        let siem_json = loaded.to_siem_json().expect("to_siem_json");
        let parsed: Vec<AuditEvent> = serde_json::from_str(&siem_json).expect("valid json");
        assert_eq!(parsed.len(), 2);
    }
}
