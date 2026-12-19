use base64::Engine as _;
use base64::engine::general_purpose::{STANDARD, STANDARD_NO_PAD, URL_SAFE, URL_SAFE_NO_PAD};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha512};
use thiserror::Error;

/// Decoded payload of an air-gapped PaperPilot license.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LicensePayload {
    pub license_id: String,
    pub organization: String,
    pub max_seats: u32,
    pub expires_at_unix: u64,
    pub features: Vec<String>,
}

impl LicensePayload {
    /// Returns `true` if the license grants the given `feature`.
    pub fn has_feature(&self, feature: &str) -> bool {
        self.features.iter().any(|f| f == feature)
    }
}

/// Errors returned when constructing a [`LicenseValidator`] or verifying a license key.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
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

/// Offline Ed25519 license validator for air-gapped deployments.
#[derive(Debug, Clone)]
pub struct LicenseValidator {
    public_key: [u8; 32],
    pk_point: ed25519::ExtPoint,
}

impl LicenseValidator {
    /// Constructs a validator from a 32-byte compressed Ed25519 public key.
    pub fn new(public_key_bytes: &[u8; 32]) -> Result<Self, LicenseError> {
        let pk_point = ed25519::unpack_point(public_key_bytes)
            .ok_or(LicenseError::InvalidPublicKey)?;
        Ok(Self {
            public_key: *public_key_bytes,
            pk_point,
        })
    }

    /// Verifies a signed `license.key` (`<base64_payload>.<base64_ed25519_sig>`)
    /// against `now_unix` (seconds since Unix epoch).
    pub fn verify(&self, license_key: &str, now_unix: u64) -> Result<LicensePayload, LicenseError> {
        let trimmed = license_key.trim();
        let (payload_b64, sig_b64) = trimmed
            .split_once('.')
            .ok_or(LicenseError::InvalidFormat)?;
        if payload_b64.is_empty() || sig_b64.is_empty() || sig_b64.contains('.') {
            return Err(LicenseError::InvalidFormat);
        }

        let payload_bytes = decode_b64(payload_b64).ok_or(LicenseError::InvalidFormat)?;
        let sig_bytes = decode_b64(sig_b64).ok_or(LicenseError::InvalidFormat)?;
        let sig: [u8; 64] = sig_bytes
            .try_into()
            .map_err(|_| LicenseError::InvalidFormat)?;

        if !ed25519::verify(&self.public_key, &self.pk_point, &payload_bytes, &sig) {
            return Err(LicenseError::InvalidSignature);
        }

        let payload: LicensePayload =
            serde_json::from_slice(&payload_bytes).map_err(|_| LicenseError::InvalidFormat)?;

        if now_unix > payload.expires_at_unix {
            return Err(LicenseError::Expired {
                expired_at: payload.expires_at_unix,
            });
        }

        Ok(payload)
    }
}

fn decode_b64(input: &str) -> Option<Vec<u8>> {
    URL_SAFE_NO_PAD
        .decode(input)
        .or_else(|_| STANDARD_NO_PAD.decode(input))
        .or_else(|_| URL_SAFE.decode(input))
        .or_else(|_| STANDARD.decode(input))
        .ok()
}

/// Pure-Rust RFC 8032 Ed25519 implementation (TweetNaCl-style 16-limb GF(2^255 - 19)).
mod ed25519 {
    use super::*;

    type Gf = [i64; 16];

    const GF0: Gf = [0; 16];
    const GF1: Gf = [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    const D: Gf = [
        0x78a3, 0x1359, 0x4dca, 0x75eb, 0xd8ab, 0x4141, 0x0a4d, 0x0070,
        0xe898, 0x7779, 0x4079, 0x8cc7, 0xfe73, 0x2b6f, 0x6cee, 0x5203,
    ];
    const D2: Gf = [
        0xf159, 0x26b2, 0x9b94, 0xebd6, 0xb156, 0x8283, 0x149a, 0x00e0,
        0xd130, 0xeef3, 0x80f2, 0x198e, 0xfce7, 0x56df, 0xd9dc, 0x2406,
    ];
    const X_BASE: Gf = [
        0xd51a, 0x8f25, 0x2d60, 0xc956, 0xa7b2, 0x9525, 0xc760, 0x692c,
        0xdc5c, 0xfdd6, 0xe231, 0xc0a4, 0x53fe, 0xcd6e, 0x36d3, 0x2169,
    ];
    const Y_BASE: Gf = [
        0x6658, 0x6666, 0x6666, 0x6666, 0x6666, 0x6666, 0x6666, 0x6666,
        0x6666, 0x6666, 0x6666, 0x6666, 0x6666, 0x6666, 0x6666, 0x6666,
    ];
    const I_CONST: Gf = [
        0xa0b0, 0x4a0e, 0x1b27, 0xc4ee, 0xe478, 0xad2f, 0x1806, 0x2f43,
        0xd7a7, 0x3dfb, 0x0099, 0x2b4d, 0xdf0b, 0x4fc1, 0x2480, 0x2b83,
    ];

    // Curve order L in little-endian bytes
    const L: [u64; 32] = [
        0xed, 0xd3, 0xf5, 0x5c, 0x1a, 0x63, 0x12, 0x58,
        0xd6, 0x9c, 0xf7, 0xa2, 0xde, 0xf9, 0xde, 0x14,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x10,
    ];

    #[derive(Debug, Clone, Copy)]
    pub struct ExtPoint {
        pub x: Gf,
        pub y: Gf,
        pub z: Gf,
        pub t: Gf,
    }

    fn car25519(o: &mut Gf) {
        for i in 0..16 {
            o[i] += 1 << 16;
            let c = o[i] >> 16;
            if i < 15 {
                o[i + 1] += c - 1;
            } else {
                o[0] += 38 * (c - 1);
            }
            o[i] -= c << 16;
        }
    }

    fn sel25519(p: &mut Gf, q: &mut Gf, b: i64) {
        let c = !(b - 1);
        for i in 0..16 {
            let t = c & (p[i] ^ q[i]);
            p[i] ^= t;
            q[i] ^= t;
        }
    }

    fn add(a: &Gf, b: &Gf) -> Gf {
        let mut o = GF0;
        for i in 0..16 {
            o[i] = a[i] + b[i];
        }
        o
    }

    fn sub(a: &Gf, b: &Gf) -> Gf {
        let mut o = GF0;
        for i in 0..16 {
            o[i] = a[i] - b[i];
        }
        o
    }

    fn mul(a: &Gf, b: &Gf) -> Gf {
        let mut t = [0i64; 31];
        for i in 0..16 {
            for j in 0..16 {
                t[i + j] += a[i] * b[j];
            }
        }
        for i in 0..15 {
            t[i] += 38 * t[i + 16];
        }
        let mut o = GF0;
        o.copy_from_slice(&t[..16]);
        car25519(&mut o);
        car25519(&mut o);
        o
    }

    fn sq(a: &Gf) -> Gf {
        mul(a, a)
    }

    fn inv25519(i: &Gf) -> Gf {
        let mut c = *i;
        for a in (0..=253).rev() {
            c = sq(&c);
            if a != 2 && a != 4 {
                c = mul(&c, i);
            }
        }
        c
    }

    fn pow2523(i: &Gf) -> Gf {
        let mut c = *i;
        for a in (0..=250).rev() {
            c = sq(&c);
            if a != 1 {
                c = mul(&c, i);
            }
        }
        c
    }

    fn pack25519(n: &Gf) -> [u8; 32] {
        let mut m = GF0;
        let mut t = *n;
        car25519(&mut t);
        car25519(&mut t);
        car25519(&mut t);
        for _ in 0..2 {
            m[0] = t[0] - 0xffed;
            for i in 1..15 {
                m[i] = t[i] - 0xffff - ((m[i - 1] >> 16) & 1);
                m[i - 1] &= 0xffff;
            }
            m[15] = t[15] - 0x7fff - ((m[14] >> 16) & 1);
            let b = (m[15] >> 16) & 1;
            m[14] &= 0xffff;
            sel25519(&mut t, &mut m, 1 - b);
        }
        let mut o = [0u8; 32];
        for i in 0..16 {
            o[2 * i] = (t[i] & 0xff) as u8;
            o[2 * i + 1] = (t[i] >> 8) as u8;
        }
        o
    }

    fn unpack25519(n: &[u8; 32]) -> Gf {
        let mut o = GF0;
        for i in 0..16 {
            o[i] = (n[2 * i] as i64) + ((n[2 * i + 1] as i64) << 8);
        }
        o[15] &= 0x7fff;
        o
    }

    fn neq25519(a: &Gf, b: &Gf) -> bool {
        pack25519(a) != pack25519(b)
    }

    fn par25519(a: &Gf) -> u8 {
        pack25519(a)[0] & 1
    }

    fn cswap(p: &mut ExtPoint, q: &mut ExtPoint, b: u8) {
        let b = b as i64;
        sel25519(&mut p.x, &mut q.x, b);
        sel25519(&mut p.y, &mut q.y, b);
        sel25519(&mut p.z, &mut q.z, b);
        sel25519(&mut p.t, &mut q.t, b);
    }

    fn point_add(p: &ExtPoint, q: &ExtPoint) -> ExtPoint {
        let a = mul(&sub(&p.y, &p.x), &sub(&q.y, &q.x));
        let b = mul(&add(&p.y, &p.x), &add(&q.y, &q.x));
        let c = mul(&mul(&p.t, &q.t), &D2);
        let d = mul(&add(&p.z, &p.z), &q.z);
        let e = sub(&b, &a);
        let f = sub(&d, &c);
        let g = add(&d, &c);
        let h = add(&b, &a);
        ExtPoint {
            x: mul(&e, &f),
            y: mul(&h, &g),
            z: mul(&g, &f),
            t: mul(&e, &h),
        }
    }

    fn scalarmult(q: &ExtPoint, s: &[u8; 32]) -> ExtPoint {
        let mut p = ExtPoint {
            x: GF0,
            y: GF1,
            z: GF1,
            t: GF0,
        };
        let mut q = *q;
        for i in (0..=255).rev() {
            let b = (s[i / 8] >> (i & 7)) & 1;
            cswap(&mut p, &mut q, b);
            q = point_add(&p, &q);
            p = point_add(&p, &p);
            cswap(&mut p, &mut q, b);
        }
        p
    }

    fn scalarbase(s: &[u8; 32]) -> ExtPoint {
        let q = ExtPoint {
            x: X_BASE,
            y: Y_BASE,
            z: GF1,
            t: mul(&X_BASE, &Y_BASE),
        };
        scalarmult(&q, s)
    }

    pub fn pack_point(p: &ExtPoint) -> [u8; 32] {
        let zi = inv25519(&p.z);
        let tx = mul(&p.x, &zi);
        let ty = mul(&p.y, &zi);
        let mut r = pack25519(&ty);
        r[31] ^= par25519(&tx) << 7;
        r
    }

    pub fn unpack_point(p: &[u8; 32]) -> Option<ExtPoint> {
        let y = unpack25519(p);
        let z = GF1;
        let num = sub(&sq(&y), &GF1);
        let den = add(&mul(&D, &sq(&y)), &GF1);
        let mut x = mul(&num, &pow2523(&mul(&num, &den)));
        let chk = mul(&sq(&x), &den);
        if neq25519(&chk, &num) {
            x = mul(&x, &I_CONST);
        }
        let chk = mul(&sq(&x), &den);
        if neq25519(&chk, &num) {
            return None;
        }
        if par25519(&x) != (p[31] >> 7) {
            x = sub(&GF0, &x);
        }
        let t = mul(&x, &y);
        Some(ExtPoint { x, y, z, t })
    }

    pub fn mod_l(x: &mut [u64; 64]) -> [u8; 32] {
        for i in (32..=63).rev() {
            let mut carry = 0i64;
            for j in (i - 32)..(i - 12) {
                x[j] = (x[j] as i64 + carry - 16 * (x[i] as i64) * (L[j - (i - 32)] as i64)) as u64;
                carry = (x[j] as i64 + 128) >> 8;
                x[j] = (x[j] as i64 - carry * 256) as u64;
            }
            x[i - 12] = (x[i - 12] as i64 + carry) as u64;
            x[i] = 0;
        }
        let mut carry = 0i64;
        for j in 0..32 {
            x[j] = (x[j] as i64 + carry - ((x[31] as i64) >> 4) * (L[j] as i64)) as u64;
            carry = (x[j] as i64) >> 8;
            x[j] &= 255;
        }
        for j in 0..32 {
            x[j] = (x[j] as i64 - carry * (L[j] as i64)) as u64;
        }
        let mut r = [0u8; 32];
        for i in 0..32 {
            x[i + 1] += x[i] >> 8;
            r[i] = (x[i] & 255) as u8;
        }
        r
    }

    pub fn reduce(r: &[u8; 64]) -> [u8; 32] {
        let mut x = [0u64; 64];
        for i in 0..64 {
            x[i] = r[i] as u64;
        }
        mod_l(&mut x)
    }

    pub fn verify(pk: &[u8; 32], pk_point: &ExtPoint, msg: &[u8], sig: &[u8; 64]) -> bool {
        let mut r_bytes = [0u8; 32];
        r_bytes.copy_from_slice(&sig[..32]);
        let mut s_bytes = [0u8; 32];
        s_bytes.copy_from_slice(&sig[32..]);

        // Reject non-canonical s >= L
        for i in (0..32).rev() {
            if (s_bytes[i] as u64) < L[i] {
                break;
            }
            if (s_bytes[i] as u64) > L[i] || i == 0 {
                return false;
            }
        }

        let mut h = Sha512::new();
        h.update(&r_bytes);
        h.update(pk);
        h.update(msg);
        let h_bytes: [u8; 64] = h.finalize().into();
        let h_scalar = reduce(&h_bytes);

        let sb = scalarbase(&s_bytes);
        let mut neg_a = *pk_point;
        neg_a.x = sub(&GF0, &neg_a.x);
        neg_a.t = sub(&GF0, &neg_a.t);
        let ha = scalarmult(&neg_a, &h_scalar);
        let r_check = pack_point(&point_add(&sb, &ha));
        r_check == r_bytes
    }

    #[cfg(test)]
    pub fn keypair_from_seed(seed: &[u8; 32]) -> ([u8; 32], [u8; 64]) {
        let d: [u8; 64] = Sha512::digest(seed).into();
        let mut clamped = [0u8; 32];
        clamped.copy_from_slice(&d[..32]);
        clamped[0] &= 248;
        clamped[31] &= 127;
        clamped[31] |= 64;
        let pk = pack_point(&scalarbase(&clamped));
        let mut sk = [0u8; 64];
        sk[..32].copy_from_slice(seed);
        sk[32..].copy_from_slice(&pk);
        (pk, sk)
    }

    #[cfg(test)]
    pub fn sign(sk: &[u8; 64], msg: &[u8]) -> [u8; 64] {
        let d: [u8; 64] = Sha512::digest(&sk[..32]).into();
        let mut a = [0u8; 32];
        a.copy_from_slice(&d[..32]);
        a[0] &= 248;
        a[31] &= 127;
        a[31] |= 64;

        let mut h_r = Sha512::new();
        h_r.update(&d[32..64]);
        h_r.update(msg);
        let r_full: [u8; 64] = h_r.finalize().into();
        let r = reduce(&r_full);
        let r_point = pack_point(&scalarbase(&r));

        let mut h_k = Sha512::new();
        h_k.update(&r_point);
        h_k.update(&sk[32..64]);
        h_k.update(msg);
        let k_full: [u8; 64] = h_k.finalize().into();
        let k = reduce(&k_full);

        let mut x = [0u64; 64];
        for i in 0..32 {
            x[i] = r[i] as u64;
        }
        for i in 0..32 {
            for j in 0..32 {
                x[i + j] += (k[i] as u64) * (a[j] as u64);
            }
        }
        let s = mod_l(&mut x);

        let mut sig = [0u8; 64];
        sig[..32].copy_from_slice(&r_point);
        sig[32..].copy_from_slice(&s);
        sig
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_payload() -> LicensePayload {
        LicensePayload {
            license_id: "lic_01HXYZ".to_string(),
            organization: "Acme Research".to_string(),
            max_seats: 25,
            expires_at_unix: 2_000_000_000,
            features: vec!["batch_export".to_string(), "airgap_sync".to_string()],
        }
    }

    fn sign_license(seed: &[u8; 32], payload: &LicensePayload) -> ([u8; 32], String) {
        let (pk, sk) = ed25519::keypair_from_seed(seed);
        let json = serde_json::to_vec(payload).unwrap();
        let sig = ed25519::sign(&sk, &json);
        let key = format!(
            "{}.{}",
            URL_SAFE_NO_PAD.encode(&json),
            URL_SAFE_NO_PAD.encode(&sig)
        );
        (pk, key)
    }

    #[test]
    fn valid_license_and_has_feature() {
        let seed = [7u8; 32];
        let payload = sample_payload();
        let (pk, key) = sign_license(&seed, &payload);

        let validator = LicenseValidator::new(&pk).unwrap();
        let verified = validator.verify(&key, 1_900_000_000).unwrap();

        assert_eq!(verified, payload);
        assert!(verified.has_feature("batch_export"));
        assert!(verified.has_feature("airgap_sync"));
        assert!(!verified.has_feature("enterprise_sso"));
    }

    #[test]
    fn tampered_payload_returns_invalid_signature() {
        let seed = [7u8; 32];
        let payload = sample_payload();
        let (pk, key) = sign_license(&seed, &payload);

        let (_, sig_b64) = key.split_once('.').unwrap();
        let mut tampered = payload.clone();
        tampered.max_seats = 9999;
        let tampered_b64 = URL_SAFE_NO_PAD.encode(serde_json::to_vec(&tampered).unwrap());
        let tampered_key = format!("{tampered_b64}.{sig_b64}");

        let validator = LicenseValidator::new(&pk).unwrap();
        let err = validator.verify(&tampered_key, 1_900_000_000).unwrap_err();
        assert_eq!(err, LicenseError::InvalidSignature);
    }

    #[test]
    fn wrong_public_key_returns_invalid_signature() {
        let (pk_other, _) = ed25519::keypair_from_seed(&[99u8; 32]);
        let (_, key) = sign_license(&[7u8; 32], &sample_payload());

        let validator = LicenseValidator::new(&pk_other).unwrap();
        let err = validator.verify(&key, 1_900_000_000).unwrap_err();
        assert_eq!(err, LicenseError::InvalidSignature);
    }

    #[test]
    fn expired_license_returns_expired() {
        let seed = [7u8; 32];
        let payload = sample_payload();
        let (pk, key) = sign_license(&seed, &payload);

        let validator = LicenseValidator::new(&pk).unwrap();
        let err = validator.verify(&key, payload.expires_at_unix + 1).unwrap_err();
        assert_eq!(
            err,
            LicenseError::Expired {
                expired_at: payload.expires_at_unix
            }
        );
    }

    #[test]
    fn malformed_license_key_returns_invalid_format() {
        let (pk, _) = ed25519::keypair_from_seed(&[7u8; 32]);
        let validator = LicenseValidator::new(&pk).unwrap();

        for bad in [
            "",
            "no_dot_here",
            "a.b.c",
            "!!!.!!!",
            ".sig",
            "payload.",
            "YWJj.ZGVm", // valid b64, wrong sig length
        ] {
            assert_eq!(
                validator.verify(bad, 1_900_000_000).unwrap_err(),
                LicenseError::InvalidFormat,
                "expected InvalidFormat for {bad:?}"
            );
        }
    }
}
