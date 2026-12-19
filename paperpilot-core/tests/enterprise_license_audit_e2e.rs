use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use paperpilot_core::audit::{AuditError, AuditLog};
use paperpilot_core::license::{LicenseError, LicensePayload, LicenseValidator};
use serde_json::json;

/// Minimal pure-Rust Ed25519 keygen + sign helper for E2E tests.
mod test_ed25519 {
    use sha2::{Digest, Sha512};

    #[derive(Clone, Copy)]
    struct Gf([i64; 16]);

    const D: Gf = Gf([
        0x78a3, 0x1359, 0x4dca, 0x75eb, 0xd8ab, 0x4141, 0x0a4d, 0x0070, 0xe898, 0x7779, 0x4079,
        0x8cc7, 0xfe73, 0x2b6f, 0x6cee, 0x5203,
    ]);
    const D2: Gf = Gf([
        0xf159, 0x26b2, 0x9b94, 0xebd6, 0xb156, 0x8283, 0x149a, 0x00e0, 0xd130, 0xeef3, 0x80f2,
        0x198e, 0xfce7, 0x56df, 0xd9dc, 0x2406,
    ]);
    const X_BASE: Gf = Gf([
        0xd51a, 0x8f25, 0x2d60, 0xc956, 0xa7b2, 0x9525, 0xc760, 0x692c, 0xdc5c, 0xfdd6, 0xe231,
        0xc0a4, 0x53fe, 0xcd6e, 0x36d3, 0x2169,
    ]);
    const Y_BASE: Gf = Gf([
        0x6658, 0x6666, 0x6666, 0x6666, 0x6666, 0x6666, 0x6666, 0x6666, 0x6666, 0x6666, 0x6666,
        0x6666, 0x6666, 0x6666, 0x6666, 0x6666,
    ]);
    const GF0: Gf = Gf([0; 16]);
    const GF1: Gf = Gf([1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);

    const L: [u64; 32] = [
        0xed, 0xd3, 0xf5, 0x5c, 0x1a, 0x63, 0x12, 0x58, 0xd6, 0x9c, 0xf7, 0xa2, 0xde, 0xf9, 0xde,
        0x14, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x10,
    ];

    fn car25519(o: &mut Gf) {
        for i in 0..16 {
            o.0[i] += 1 << 16;
            let c = o.0[i] >> 16;
            if i < 15 {
                o.0[i + 1] += c - 1;
            } else {
                o.0[0] += 38 * (c - 1);
            }
            o.0[i] -= c << 16;
        }
    }

    fn sel25519(p: &mut Gf, q: &mut Gf, b: i64) {
        let c = !(b - 1);
        for i in 0..16 {
            let t = c & (p.0[i] ^ q.0[i]);
            p.0[i] ^= t;
            q.0[i] ^= t;
        }
    }

    fn pack25519(n: &Gf) -> [u8; 32] {
        let mut t = *n;
        car25519(&mut t);
        car25519(&mut t);
        car25519(&mut t);
        let mut m = GF0;
        for _ in 0..2 {
            m.0[0] = t.0[0] - 0xffed;
            for i in 1..15 {
                m.0[i] = t.0[i] - 0xffff - ((m.0[i - 1] >> 16) & 1);
                m.0[i - 1] &= 0xffff;
            }
            m.0[15] = t.0[15] - 0x7fff - ((m.0[14] >> 16) & 1);
            let b = (m.0[15] >> 16) & 1;
            m.0[14] &= 0xffff;
            sel25519(&mut t, &mut m, 1 - b);
        }
        let mut out = [0u8; 32];
        for i in 0..16 {
            out[2 * i] = (t.0[i] & 0xff) as u8;
            out[2 * i + 1] = (t.0[i] >> 8) as u8;
        }
        out
    }

    fn add(a: &Gf, b: &Gf) -> Gf {
        let mut o = GF0;
        for i in 0..16 {
            o.0[i] = a.0[i] + b.0[i];
        }
        o
    }

    fn sub(a: &Gf, b: &Gf) -> Gf {
        let mut o = GF0;
        for i in 0..16 {
            o.0[i] = a.0[i] - b.0[i];
        }
        o
    }

    fn mul(a: &Gf, b: &Gf) -> Gf {
        let mut t = [0i64; 31];
        for i in 0..16 {
            for j in 0..16 {
                t[i + j] += a.0[i] * b.0[j];
            }
        }
        for i in 0..15 {
            t[i] += 38 * t[i + 16];
        }
        let mut o = GF0;
        o.0.copy_from_slice(&t[..16]);
        car25519(&mut o);
        car25519(&mut o);
        o
    }

    fn sq(a: &Gf) -> Gf {
        mul(a, a)
    }

    fn inv(z: &Gf) -> Gf {
        let mut c = *z;
        for a in (0..=253).rev() {
            c = sq(&c);
            if a != 2 && a != 4 {
                c = mul(&c, z);
            }
        }
        c
    }

    #[derive(Clone, Copy)]
    struct Point([Gf; 4]);

    fn add_points(p: &mut Point, q: &Point) {
        let a = mul(&sub(&p.0[1], &p.0[0]), &sub(&q.0[1], &q.0[0]));
        let b = mul(&add(&p.0[1], &p.0[0]), &add(&q.0[1], &q.0[0]));
        let c = mul(&mul(&p.0[3], &q.0[3]), &D2);
        let d = mul(&mul(&p.0[2], &q.0[2]), &add(&GF1, &GF1));
        let e = sub(&b, &a);
        let f = sub(&d, &c);
        let g = add(&d, &c);
        let h = add(&b, &a);
        p.0[0] = mul(&e, &f);
        p.0[1] = mul(&g, &h);
        p.0[2] = mul(&f, &g);
        p.0[3] = mul(&e, &h);
    }

    fn cswap(p: &mut Point, q: &mut Point, b: u8) {
        for i in 0..4 {
            sel25519(&mut p.0[i], &mut q.0[i], b as i64);
        }
    }

    fn scalarmult(q: &Point, s: &[u8; 32]) -> Point {
        let mut p = Point([GF0, GF1, GF1, GF0]);
        let mut q = *q;
        for i in (0..256).rev() {
            let b = (s[i >> 3] >> (i & 7)) & 1;
            cswap(&mut p, &mut q, b);
            add_points(&mut q, &p);
            let p_copy = p;
            add_points(&mut p, &p_copy);
            cswap(&mut p, &mut q, b);
        }
        p
    }

    fn scalarbase(s: &[u8; 32]) -> Point {
        let q = Point([X_BASE, Y_BASE, GF1, mul(&X_BASE, &Y_BASE)]);
        scalarmult(&q, s)
    }

    fn pack_point(p: &Point) -> [u8; 32] {
        let zi = inv(&p.0[2]);
        let tx = mul(&p.0[0], &zi);
        let ty = mul(&p.0[1], &zi);
        let mut r = pack25519(&ty);
        r[31] ^= (pack25519(&tx)[0] & 1) << 7;
        r
    }

    fn mod_l(r: &mut [u8; 32], x: &mut [i64; 64]) {
        for i in (32..64).rev() {
            let mut carry = 0i64;
            for j in (i - 32)..(i - 12) {
                x[j] += carry - 16 * x[i] * (L[j - (i - 32)] as i64);
                carry = (x[j] + 128) >> 8;
                x[j] -= carry << 8;
            }
            x[i - 12] += carry;
            x[i] = 0;
        }
        let mut carry = 0i64;
        for j in 0..32 {
            x[j] += carry - (x[31] >> 4) * (L[j] as i64);
            carry = x[j] >> 8;
            x[j] &= 255;
        }
        for j in 0..32 {
            x[j] -= carry * (L[j] as i64);
        }
        for i in 0..32 {
            x[i + 1] += x[i] >> 8;
            r[i] = (x[i] & 255) as u8;
        }
    }

    fn reduce(r: &[u8; 64]) -> [u8; 32] {
        let mut x = [0i64; 64];
        for i in 0..64 {
            x[i] = r[i] as i64;
        }
        let mut out = [0u8; 32];
        mod_l(&mut out, &mut x);
        out
    }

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

        let r_pt = pack_point(&scalarbase(&r));

        let mut h_k = Sha512::new();
        h_k.update(r_pt);
        h_k.update(&sk[32..64]);
        h_k.update(msg);
        let k_full: [u8; 64] = h_k.finalize().into();
        let k = reduce(&k_full);

        let mut x = [0i64; 64];
        for i in 0..32 {
            x[i] = r[i] as i64;
        }
        for i in 0..32 {
            for j in 0..32 {
                x[i + j] += (k[i] as i64) * (a[j] as i64);
            }
        }
        let mut s = [0u8; 32];
        mod_l(&mut s, &mut x);

        let mut sig = [0u8; 64];
        sig[..32].copy_from_slice(&r_pt);
        sig[32..].copy_from_slice(&s);
        sig
    }
}

fn build_license_key(seed: &[u8; 32], payload: &LicensePayload) -> ([u8; 32], String) {
    let (pk, sk) = test_ed25519::keypair_from_seed(seed);
    let payload_bytes = serde_json::to_vec(payload).expect("serialize payload");
    let sig = test_ed25519::sign(&sk, &payload_bytes);
    let key = format!("{}.{}", STANDARD.encode(&payload_bytes), STANDARD.encode(sig));
    (pk, key)
}

#[test]
fn spec193_e2e_license_key_file_lifecycle() {
    let seed = [42u8; 32];
    let payload = LicensePayload {
        license_id: "lic-e2e-001".to_string(),
        organization: "Acme Corp".to_string(),
        max_seats: 100,
        expires_at_unix: 2_000_000_000,
        features: vec!["siem_audit".to_string(), "pades_signing".to_string()],
    };

    let (pk, license_key) = build_license_key(&seed, &payload);

    let dir = tempfile::tempdir().expect("tempdir");
    let license_path = dir.path().join("license.key");
    std::fs::write(&license_path, &license_key).expect("write license.key");

    let disk_key = std::fs::read_to_string(&license_path).expect("read license.key");
    let validator = LicenseValidator::new(&pk).expect("valid pk");

    // Valid verification
    let verified = validator
        .verify(&disk_key, 1_700_000_000)
        .expect("valid license");
    assert_eq!(verified, payload);
    assert!(verified.has_feature("siem_audit"));
    assert!(!verified.has_feature("nonexistent_feature"));

    // Expired rejection
    let expired_err = validator.verify(&disk_key, 2_000_000_001).unwrap_err();
    assert_eq!(
        expired_err,
        LicenseError::Expired {
            expired_at: 2_000_000_000
        }
    );

    // Wrong key rejection
    let (other_pk, _) = test_ed25519::keypair_from_seed(&[99u8; 32]);
    let wrong_validator = LicenseValidator::new(&other_pk).expect("valid other pk");
    assert_eq!(
        wrong_validator.verify(&disk_key, 1_700_000_000).unwrap_err(),
        LicenseError::InvalidSignature
    );

    // Tampered payload rejection
    let mut parts = disk_key.splitn(2, '.');
    let payload_b64 = parts.next().unwrap();
    let sig_b64 = parts.next().unwrap();
    let mut tampered_bytes = STANDARD.decode(payload_b64).unwrap();
    tampered_bytes[2] ^= 0x01;
    let tampered_key = format!("{}.{}", STANDARD.encode(&tampered_bytes), sig_b64);
    assert_eq!(
        validator.verify(&tampered_key, 1_700_000_000).unwrap_err(),
        LicenseError::InvalidSignature
    );
}

#[test]
fn spec194_e2e_license_gated_siem_audit_and_tamper_detection() {
    let seed = [7u8; 32];
    let payload = LicensePayload {
        license_id: "lic-siem-002".to_string(),
        organization: "Beta FinTech".to_string(),
        max_seats: 25,
        expires_at_unix: 2_000_000_000,
        features: vec!["siem_audit".to_string()],
    };
    let (pk, license_key) = build_license_key(&seed, &payload);
    let validator = LicenseValidator::new(&pk).expect("validator");
    let verified = validator.verify(&license_key, 1_700_000_000).expect("verify");
    assert!(verified.has_feature("siem_audit"));

    // License-gated workflow records audit events
    let mut log = AuditLog::new();
    log.append(
        1_700_000_001,
        "admin@betafintech.com",
        "license.verified",
        &verified.license_id,
        "allow",
        json!({"org": verified.organization}),
    );
    log.append(
        1_700_000_002,
        "operator@betafintech.com",
        "document.sign",
        "invoice_2026.pdf",
        "success",
        json!({"algorithm": "PAdES-B"}),
    );
    log.append(
        1_700_000_003,
        "siem-forwarder",
        "audit.export",
        "splunk-hec",
        "success",
        json!({"count": 2}),
    );

    let dir = tempfile::tempdir().expect("tempdir");
    let audit_path = dir.path().join("audit.jsonl");
    log.save_jsonl(&audit_path).expect("save_jsonl");

    // Reload and verify chain
    let reloaded = AuditLog::load_jsonl(&audit_path).expect("load_jsonl");
    assert_eq!(reloaded.events().len(), 3);
    assert!(reloaded.verify_chain().is_ok());

    // Tamper 1 byte on disk (flip a character in the second line's outcome/action)
    let mut raw = std::fs::read_to_string(&audit_path).expect("read raw");
    assert!(raw.contains("document.sign"));
    raw = raw.replacen("document.sign", "document.xign", 1);
    std::fs::write(&audit_path, raw).expect("write tampered");

    let tampered = AuditLog::load_jsonl(&audit_path).expect("load tampered");
    let err = tampered.verify_chain().unwrap_err();
    assert!(matches!(err, AuditError::TamperedChain { seq: 1, .. }));
}
