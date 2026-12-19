# Spec 193: Air-Gapped Ed25519 License Validator (v0.12)

## Overview
Provide an offline, air-gapped Ed25519 license validator in `paperpilot-core::license` that is `wasm32`-compatible (no network calls, no OS/filesystem dependencies).

## Data Model

### `LicensePayload`
```rust
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct LicensePayload {
    pub license_id: String,
    pub organization: String,
    pub max_seats: u32,
    pub expires_at_unix: u64,
    pub features: Vec<String>,
}
```
- `LicensePayload::has_feature(&self, feature: &str) -> bool`: returns `true` if `self.features` contains `feature`.

### Signed `license.key` Format
A `license.key` string is formatted as:
```
<base64_payload>.<base64_ed25519_sig>
```
Where:
- `<base64_payload>` is standard URL-safe or standard base64 (unpadded or padded; decoded into UTF-8 JSON representing `LicensePayload`).
- `<base64_ed25519_sig>` is base64-encoded 64-byte Ed25519 signature over the raw `<base64_payload>` bytes (or decoded payload bytes — specifically, signing the exact UTF-8 bytes of `<base64_payload>` or the decoded JSON bytes; we sign the exact decoded JSON payload bytes `payload_bytes` so canonicalization is unambiguous, and verify against `payload_bytes`).

### `LicenseError`
```rust
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum LicenseError {
    #[error("invalid license format")]
    InvalidFormat,
    #[error("invalid public key")]
    InvalidPublicKey,
    #[error("invalid license signature")]
    InvalidSignature,
    #[error("license expired at {expired_at}")]
    Expired { expired_at: u64 },
}
```

### `LicenseValidator`
- `LicenseValidator::new(public_key_bytes: &[u8; 32]) -> Result<Self, LicenseError>`
  Validates the 32-byte Ed25519 public key and constructs a validator.
- `LicenseValidator::verify(&self, license_key: &str, now_unix: u64) -> Result<LicensePayload, LicenseError>`
  1. Splits `license_key.trim()` on `.` into exactly two parts (`payload_b64`, `sig_b64`). Otherwise returns `LicenseError::InvalidFormat`.
  2. Base64-decodes `payload_b64` into `payload_bytes` and `sig_b64` into 64-byte signature. Otherwise returns `LicenseError::InvalidFormat`.
  3. Verifies the Ed25519 signature over `payload_bytes`. On failure, returns `LicenseError::InvalidSignature`.
  4. Deserializes `payload_bytes` as JSON `LicensePayload`. On failure, returns `LicenseError::InvalidFormat`.
  5. Checks expiration: if `now_unix > payload.expires_at_unix`, returns `LicenseError::Expired { expired_at: payload.expires_at_unix }`.
  6. Returns `Ok(payload)`.

## Test Cases (TDD)
1. Valid license verification & `has_feature` (returns `true` for included features, `false` otherwise).
2. Tampered payload -> `LicenseError::InvalidSignature`.
3. Wrong public key -> `LicenseError::InvalidSignature`.
4. Expired license (`now_unix > expires_at_unix`) -> `LicenseError::Expired { expired_at }`.
5. Malformed `license.key` (missing `.`, invalid base64, invalid JSON, wrong signature length) -> `LicenseError::InvalidFormat`.
