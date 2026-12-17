# Spec 188: Full PAdES / X.509 Cryptographic Signing & Verification

## Overview
Implement real detached PKCS#7 / CMS cryptographic signing and verification in `paperpilot-pdf` (`src/operations/signature.rs` and `verify_signatures`), supporting X.509 certificates and private keys in PEM/DER format over PDF `/ByteRange` bytes.

## Requirements

### 1. Cryptographic Signing (`sign_pdf_bytes` / `SignatureOperation`)
- **Inputs**:
  - PDF bytes (`&[u8]`)
  - `SigningConfig` (optional X.509 certificate in PEM or DER, optional private key in PEM or DER, optional signer name, reason, location, contact info).
- **Behavior**:
  - When certificate and private key are provided:
    - Prepare a PDF signature dictionary (`/Type /Sig`, `/Filter /Adobe.PPKLite`, `/SubFilter /ETSI.CAdES.detached` or `/adbe.pkcs7.detached`, `/ByteRange [0 a b c]`, `/Contents <hex_padded_placeholder>`).
    - Attach/update `/AcroForm` with `/SigFlags 3` and `/Fields` containing the signature widget annotation.
    - Serialize the PDF with placeholder `/ByteRange` and `/Contents`.
    - Compute the exact `/ByteRange [0, offset_before_contents, offset_after_contents, remaining_len]` over the serialized PDF bytes.
    - Extract the two byte slices (`[0..a]` and `[b..b+c]`), compute the SHA-256 digest, and construct a detached CMS/PKCS#7 `SignedData` structure (containing the signer's X.509 certificate, `SignedAttributes` or direct digest, and cryptographic signature).
    - Hex-encode the DER-encoded CMS `ContentInfo` and write it into the `/Contents <...>` placeholder, zero-padded to the reserved length, and update `/ByteRange` in-place without shifting byte offsets.
  - **Backwards-compatible fallback**:
    - When `SignatureOperation::execute` is called without key/cert (or `SigningConfig` has no key/cert), preserve existing structural behavior (attach/update `/AcroForm` with `/SigFlags 3` and `/Fields`).

### 2. Cryptographic Verification (`verify_signatures`)
- **Inputs**:
  - PDF bytes (`&[u8]`)
- **Output**:
  - `Vec<SignatureVerificationResult>` (or structured report) with:
    - `field_name: String`
    - `signer_name: Option<String>`
    - `sub_filter: Option<String>`
    - `byte_range: Option<[usize; 4]>`
    - `byte_range_valid: bool`
    - `signature_valid: bool`
    - `certificate_valid: bool`
    - `is_structural_only: bool`
    - `error: Option<String>`
- **Behavior**:
  - Parse the PDF and locate all signature dictionaries (`/Type /Sig` or `/FT /Sig` fields).
  - For each signature:
    - Extract `/ByteRange` and `/Contents` (raw bytes from hex/literal string).
    - Validate `/ByteRange` bounds against the input PDF length.
    - If `/Contents` is empty or all-zero (structural-only / unsigned placeholder), mark `is_structural_only = true`, `signature_valid = false`.
    - Otherwise, parse the DER-encoded CMS/PKCS#7 `ContentInfo` (`SignedData`), extract the signer's X.509 certificate and signature, compute the SHA-256 digest over the `/ByteRange` slices, and cryptographically verify the signature against the certificate's public key.
    - If the PDF bytes covered by `/ByteRange` were tampered with, `signature_valid` MUST be `false`.
    - For unsigned PDFs (no signature fields), return an empty `Vec`.

### 3. Dependencies
- Use pure-Rust crypto crates (`sha2`, `rsa`, `p256`, `cms`, `x509-cert`, `pkcs8`, `der`, `pem`, `signature`, `const-oid`, `spki` or `rcgen` for tests) in `paperpilot-pdf/Cargo.toml`.

### 4. Testing (Spec-TDD)
- Write failing tests first:
  1. Sign a real PDF with a test X.509 cert + private key, then call `verify_signatures` and assert `signature_valid == true` and `byte_range_valid == true`.
  2. Tamper with a byte in the signed PDF (inside the `/ByteRange` covered region), then call `verify_signatures` and assert `signature_valid == false`.
  3. Verify unsigned PDF returns empty results, and structural-only signature reports `is_structural_only == true` and `signature_valid == false`.
