# Spec 194: SIEM Compliance & Tamper-Evident Audit Logging (v0.12)

## Overview
Provide a tamper-evident, append-only audit log in `paperpilot-core::audit` with SHA-256 hash chaining and SIEM-ready JSON / JSONL export. The in-memory chain, hash verification, and SIEM JSON serialization must be `wasm32`-compatible; filesystem helpers (`save_jsonl`, `load_jsonl`) are available on native targets (`#[cfg(not(target_arch = "wasm32"))]`).

## Data Model

### `AuditEvent`
```rust
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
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
```

### `AuditError`
```rust
#[derive(Debug, thiserror::Error)]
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
```

### `AuditLog`
- `AuditLog::new() -> Self` / `Default`: creates an empty audit log.
- `AuditLog::events(&self) -> &[AuditEvent]`: returns a slice of recorded events.
- `AuditLog::events_mut(&mut self) -> &mut Vec<AuditEvent>`: mutable access (for testing / inspection).
- `AuditLog::append(&mut self, timestamp_unix: u64, actor: impl Into<String>, action: impl Into<String>, resource: impl Into<String>, outcome: impl Into<String>, metadata: serde_json::Value) -> &AuditEvent`
  - Assigns `seq = self.events.len() as u64`.
  - Sets `prev_hash` to `"0000000000000000000000000000000000000000000000000000000000000000"` (64 zeros) for `seq == 0`, or the previous event's `entry_hash` otherwise.
  - Computes `entry_hash = sha256(seq | timestamp_unix | actor | action | resource | outcome | metadata | prev_hash)` as lowercase hex.
- `AuditLog::verify_chain(&self) -> Result<(), AuditError>`
  - Verifies that each event has the expected `seq` (`0..len`), expected `prev_hash` (genesis 64-zero hash for `seq == 0`, or previous event's `entry_hash`), and that `entry_hash` matches the recomputed SHA-256 digest. Returns `AuditError::TamperedChain { seq, expected, actual }` on any mismatch.
- `AuditLog::to_siem_json(&self) -> Result<String, AuditError>`
  - Serializes the audit events as a SIEM-compatible JSON array string.
- `#[cfg(not(target_arch = "wasm32"))] pub fn save_jsonl(&self, path: &std::path::Path) -> Result<(), AuditError>`
  - Writes each `AuditEvent` as one JSON line (`\n`-delimited).
- `#[cfg(not(target_arch = "wasm32"))] pub fn load_jsonl(path: &std::path::Path) -> Result<Self, AuditError>`
  - Reads JSONL lines from `path`, parses each `AuditEvent`, and returns `Ok(AuditLog { events })`.

## Test Cases (TDD)
1. Append multiple events -> `verify_chain()` passes.
2. Tampering with a middle entry's `action` or `actor` -> `verify_chain()` fails with `AuditError::TamperedChain`.
3. Tampering with `prev_hash` -> `verify_chain()` fails with `AuditError::TamperedChain`.
4. JSONL round-trip (`save_jsonl` -> `load_jsonl` -> `verify_chain()`) succeeds.
5. `to_siem_json()` produces valid JSON containing all events.
