use crate::document::LopdfDocument;
use cms::cert::CertificateChoices;
use cms::content_info::{CmsVersion, ContentInfo};
use cms::signed_data::{
    CertificateSet, EncapsulatedContentInfo, SignedData, SignerIdentifier,
    SignerInfo, SignerInfos,
};
use const_oid::db::rfc5911::{ID_DATA, ID_SIGNED_DATA};
use const_oid::db::rfc5912::{ECDSA_WITH_SHA_256, ID_SHA_256, SHA_256_WITH_RSA_ENCRYPTION};
use der::asn1::{OctetString, SetOfVec};
use der::{Any, Decode, Encode};
use paperpilot_core::error::{OperationResult, PdfError};
use paperpilot_core::traits::{PdfDocument, PdfOperation};
use pkcs8::DecodePrivateKey;
use sha2::{Digest, Sha256};
use spki::AlgorithmIdentifierOwned;
use x509_cert::Certificate;

#[derive(Debug, Clone, Default)]
pub struct SigningConfig {
    pub cert_bytes: Option<Vec<u8>>,
    pub key_bytes: Option<Vec<u8>>,
    pub signer_name: Option<String>,
    pub reason: Option<String>,
    pub location: Option<String>,
    pub contact_info: Option<String>,
}

#[derive(Debug, Clone)]
pub struct SignatureVerificationResult {
    pub field_name: String,
    pub signer_name: Option<String>,
    pub sub_filter: Option<String>,
    pub byte_range: Option<[usize; 4]>,
    pub byte_range_valid: bool,
    pub signature_valid: bool,
    pub certificate_valid: bool,
    pub is_structural_only: bool,
    pub error: Option<String>,
}

pub struct SignatureOperation {
    #[allow(dead_code)]
    config: SigningConfig,
}

impl SignatureOperation {
    pub fn new() -> Self {
        Self {
            config: SigningConfig::default(),
        }
    }

    pub fn with_config(config: SigningConfig) -> Self {
        Self { config }
    }
}

impl Default for SignatureOperation {
    fn default() -> Self {
        Self::new()
    }
}

impl PdfOperation for SignatureOperation {
    fn execute(&self, document: &mut dyn PdfDocument) -> OperationResult<()> {
        let lopdf_doc = document
            .as_any_mut()
            .downcast_mut::<LopdfDocument>()
            .ok_or_else(|| PdfError::UnsupportedOperation("Only LopdfDocument supported".into()))?;

        // Attach or update /AcroForm with /SigFlags 3 while preserving existing /Fields.
        let catalog_ref = lopdf_doc
            .inner
            .trailer
            .get(b"Root")
            .and_then(|r| r.as_reference())
            .map_err(|e| PdfError::Other(format!("Missing Root reference: {:?}", e)))?;

        let existing_acroform_ref = lopdf_doc
            .inner
            .get_object(catalog_ref)
            .ok()
            .and_then(|obj| obj.as_dict().ok())
            .and_then(|dict| dict.get(b"AcroForm").ok())
            .and_then(|af| af.as_reference().ok());

        if let Some(acroform_id) = existing_acroform_ref {
            if let Ok(acroform_obj) = lopdf_doc.inner.get_object_mut(acroform_id)
                && let Ok(acroform_dict) = acroform_obj.as_dict_mut()
            {
                acroform_dict.set("SigFlags", lopdf::Object::Integer(3));
                if !acroform_dict.has(b"Fields") {
                    acroform_dict.set("Fields", lopdf::Object::Array(vec![]));
                }
            }
        } else {
            let updated_inline = if let Ok(catalog) = lopdf_doc.inner.get_object_mut(catalog_ref)
                && let Ok(dict) = catalog.as_dict_mut()
                && let Ok(inline_af) = dict.get_mut(b"AcroForm").and_then(|af| af.as_dict_mut())
            {
                inline_af.set("SigFlags", lopdf::Object::Integer(3));
                if !inline_af.has(b"Fields") {
                    inline_af.set("Fields", lopdf::Object::Array(vec![]));
                }
                true
            } else {
                false
            };
            if !updated_inline {
                let mut acroform = lopdf::Dictionary::new();
                acroform.set("SigFlags", lopdf::Object::Integer(3));
                acroform.set("Fields", lopdf::Object::Array(vec![]));
                let acroform_id = lopdf_doc
                    .inner
                    .add_object(lopdf::Object::Dictionary(acroform));
                if let Ok(catalog) = lopdf_doc.inner.get_object_mut(catalog_ref)
                    && let Ok(dict) = catalog.as_dict_mut()
                {
                    dict.set("AcroForm", lopdf::Object::Reference(acroform_id));
                }
            }
        }

        Ok(())
    }
}

const RESERVED_CONTENTS_BYTES: usize = 8192;

fn parse_certificate(cert_bytes: &[u8]) -> OperationResult<Certificate> {
    if let Ok(pem_str) = std::str::from_utf8(cert_bytes)
        && let Ok(parsed) = pem::parse(pem_str)
    {
        return Certificate::from_der(parsed.contents())
            .map_err(|e| PdfError::Other(format!("Invalid X.509 certificate DER: {}", e)));
    }
    Certificate::from_der(cert_bytes)
        .map_err(|e| PdfError::Other(format!("Invalid X.509 certificate: {}", e)))
}

enum ParsedPrivateKey {
    EcdsaP256(p256::ecdsa::SigningKey),
    Rsa(rsa::RsaPrivateKey),
}

fn parse_private_key(key_bytes: &[u8]) -> OperationResult<ParsedPrivateKey> {
    if let Ok(pem_str) = std::str::from_utf8(key_bytes) {
        if let Ok(ec_key) = p256::ecdsa::SigningKey::from_pkcs8_pem(pem_str) {
            return Ok(ParsedPrivateKey::EcdsaP256(ec_key));
        }
        if let Ok(rsa_key) = rsa::RsaPrivateKey::from_pkcs8_pem(pem_str) {
            return Ok(ParsedPrivateKey::Rsa(rsa_key));
        }
        if let Ok(parsed) = pem::parse(pem_str) {
            if let Ok(ec_key) = p256::ecdsa::SigningKey::from_pkcs8_der(parsed.contents()) {
                return Ok(ParsedPrivateKey::EcdsaP256(ec_key));
            }
            if let Ok(rsa_key) = rsa::RsaPrivateKey::from_pkcs8_der(parsed.contents()) {
                return Ok(ParsedPrivateKey::Rsa(rsa_key));
            }
        }
    }
    if let Ok(ec_key) = p256::ecdsa::SigningKey::from_pkcs8_der(key_bytes) {
        return Ok(ParsedPrivateKey::EcdsaP256(ec_key));
    }
    if let Ok(rsa_key) = rsa::RsaPrivateKey::from_pkcs8_der(key_bytes) {
        return Ok(ParsedPrivateKey::Rsa(rsa_key));
    }
    Err(PdfError::Other(
        "Unsupported or invalid private key (expected PKCS#8 PEM/DER for ECDSA P-256 or RSA)"
            .into(),
    ))
}

fn build_cms_detached_signature(
    data_to_sign: &[u8],
    cert: &Certificate,
    key: &ParsedPrivateKey,
) -> OperationResult<Vec<u8>> {
    use signature::Signer;

    let (sig_bytes, sig_alg_oid) = match key {
        ParsedPrivateKey::EcdsaP256(signing_key) => {
            let sig: p256::ecdsa::DerSignature = signing_key.sign(data_to_sign);
            (sig.to_bytes().to_vec(), ECDSA_WITH_SHA_256)
        }
        ParsedPrivateKey::Rsa(rsa_key) => {
            use rsa::pkcs1v15::SigningKey;
            use rsa::signature::SignatureEncoding;
            let signing_key = SigningKey::<rsa::sha2::Sha256>::new(rsa_key.clone());
            let sig = signing_key.sign(data_to_sign);
            (sig.to_vec(), SHA_256_WITH_RSA_ENCRYPTION)
        }
    };

    let digest_alg = AlgorithmIdentifierOwned {
        oid: ID_SHA_256,
        parameters: Some(Any::null()),
    };
    let sig_alg = AlgorithmIdentifierOwned {
        oid: sig_alg_oid,
        parameters: if sig_alg_oid == SHA_256_WITH_RSA_ENCRYPTION {
            Some(Any::null())
        } else {
            None
        },
    };

    let signer_info = SignerInfo {
        version: CmsVersion::V1,
        sid: SignerIdentifier::IssuerAndSerialNumber(cms::cert::IssuerAndSerialNumber {
            issuer: cert.tbs_certificate.issuer.clone(),
            serial_number: cert.tbs_certificate.serial_number.clone(),
        }),
        digest_alg: digest_alg.clone(),
        signed_attrs: None,
        signature_algorithm: sig_alg,
        signature: OctetString::new(sig_bytes)
            .map_err(|e| PdfError::Other(format!("OctetString error: {}", e)))?,
        unsigned_attrs: None,
    };

    let mut digest_algs = SetOfVec::new();
    digest_algs
        .insert(digest_alg)
        .map_err(|e| PdfError::Other(format!("DigestAlgorithmIdentifiers error: {}", e)))?;

    let mut certs = SetOfVec::new();
    certs
        .insert(CertificateChoices::Certificate(cert.clone()))
        .map_err(|e| PdfError::Other(format!("CertificateSet error: {}", e)))?;

    let mut signer_infos = SetOfVec::new();
    signer_infos
        .insert(signer_info)
        .map_err(|e| PdfError::Other(format!("SignerInfos error: {}", e)))?;

    let signed_data = SignedData {
        version: CmsVersion::V1,
        digest_algorithms: digest_algs,
        encap_content_info: EncapsulatedContentInfo {
            econtent_type: ID_DATA,
            econtent: None,
        },
        certificates: Some(CertificateSet(certs)),
        crls: None,
        signer_infos: SignerInfos(signer_infos),
    };

    let signed_data_der = signed_data
        .to_der()
        .map_err(|e| PdfError::Other(format!("SignedData DER encode error: {}", e)))?;
    let content_any = Any::from_der(&signed_data_der)
        .map_err(|e| PdfError::Other(format!("Any::from_der error: {}", e)))?;

    let content_info = ContentInfo {
        content_type: ID_SIGNED_DATA,
        content: content_any,
    };

    content_info
        .to_der()
        .map_err(|e| PdfError::Other(format!("ContentInfo DER encode error: {}", e)))
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

pub fn sign_pdf_bytes(input_bytes: &[u8], config: &SigningConfig) -> OperationResult<Vec<u8>> {
    let mut inner =
        lopdf::Document::load_mem(input_bytes).map_err(|e| PdfError::ParseError(e.to_string()))?;

    let mut doc = LopdfDocument {
        inner,
        original_bytes: None,
        source: None,
    };
    SignatureOperation::new().execute(&mut doc)?;
    inner = doc.inner;

    let (Some(cert_bytes), Some(key_bytes)) = (&config.cert_bytes, &config.key_bytes) else {
        let mut out = Vec::new();
        inner
            .save_to(&mut out)
            .map_err(|e| PdfError::Other(format!("Failed to save PDF: {}", e)))?;
        return Ok(out);
    };

    let cert = parse_certificate(cert_bytes)?;
    let key = parse_private_key(key_bytes)?;

    let mut sig_dict = lopdf::Dictionary::new();
    sig_dict.set("Type", lopdf::Object::Name(b"Sig".to_vec()));
    sig_dict.set("Filter", lopdf::Object::Name(b"Adobe.PPKLite".to_vec()));
    sig_dict.set(
        "SubFilter",
        lopdf::Object::Name(b"ETSI.CAdES.detached".to_vec()),
    );
    sig_dict.set(
        "ByteRange",
        lopdf::Object::Array(vec![
            lopdf::Object::Integer(9999999999),
            lopdf::Object::Integer(9999999999),
            lopdf::Object::Integer(9999999999),
            lopdf::Object::Integer(9999999999),
        ]),
    );
    sig_dict.set(
        "Contents",
        lopdf::Object::String(
            vec![0u8; RESERVED_CONTENTS_BYTES],
            lopdf::StringFormat::Hexadecimal,
        ),
    );
    if let Some(ref name) = config.signer_name {
        sig_dict.set(
            "Name",
            lopdf::Object::String(name.as_bytes().to_vec(), lopdf::StringFormat::Literal),
        );
    }
    if let Some(ref reason) = config.reason {
        sig_dict.set(
            "Reason",
            lopdf::Object::String(reason.as_bytes().to_vec(), lopdf::StringFormat::Literal),
        );
    }
    if let Some(ref location) = config.location {
        sig_dict.set(
            "Location",
            lopdf::Object::String(location.as_bytes().to_vec(), lopdf::StringFormat::Literal),
        );
    }
    if let Some(ref contact) = config.contact_info {
        sig_dict.set(
            "ContactInfo",
            lopdf::Object::String(contact.as_bytes().to_vec(), lopdf::StringFormat::Literal),
        );
    }

    let sig_id = inner.add_object(lopdf::Object::Dictionary(sig_dict));

    let mut widget_dict = lopdf::Dictionary::new();
    widget_dict.set("Type", lopdf::Object::Name(b"Annot".to_vec()));
    widget_dict.set("Subtype", lopdf::Object::Name(b"Widget".to_vec()));
    widget_dict.set("FT", lopdf::Object::Name(b"Sig".to_vec()));
    widget_dict.set(
        "T",
        lopdf::Object::String(b"Signature1".to_vec(), lopdf::StringFormat::Literal),
    );
    widget_dict.set("V", lopdf::Object::Reference(sig_id));
    widget_dict.set(
        "Rect",
        lopdf::Object::Array(vec![
            lopdf::Object::Integer(0),
            lopdf::Object::Integer(0),
            lopdf::Object::Integer(0),
            lopdf::Object::Integer(0),
        ]),
    );
    widget_dict.set("F", lopdf::Object::Integer(4));
    let widget_id = inner.add_object(lopdf::Object::Dictionary(widget_dict));

    if let Ok(catalog_ref) = inner.trailer.get(b"Root").and_then(|r| r.as_reference())
        && let Ok(catalog) = inner.get_object(catalog_ref).and_then(|o| o.as_dict())
        && let Ok(af_ref) = catalog.get(b"AcroForm").and_then(|af| af.as_reference())
        && let Ok(af_dict) = inner.get_object_mut(af_ref).and_then(|o| o.as_dict_mut())
    {
        if let Ok(fields) = af_dict.get_mut(b"Fields").and_then(|f| f.as_array_mut()) {
            fields.push(lopdf::Object::Reference(widget_id));
        } else {
            af_dict.set(
                "Fields",
                lopdf::Object::Array(vec![lopdf::Object::Reference(widget_id)]),
            );
        }
    }

    let mut pdf_bytes = Vec::new();
    inner
        .save_to(&mut pdf_bytes)
        .map_err(|e| PdfError::Other(format!("Failed to save PDF: {}", e)))?;

    // Locate `/Contents <...>` or `/Contents<...>`
    let (contents_lt_pos, contents_end) = if let Some(pos) = find_subslice(&pdf_bytes, b"/Contents <")
    {
        let lt_pos = pos + b"/Contents ".len();
        let gt_rel = pdf_bytes[lt_pos..]
            .iter()
            .position(|&b| b == b'>')
            .ok_or_else(|| PdfError::Other("Unterminated /Contents hex string".into()))?;
        (lt_pos, lt_pos + gt_rel + 1)
    } else if let Some(pos) = find_subslice(&pdf_bytes, b"/Contents<") {
        let lt_pos = pos + b"/Contents".len();
        let gt_rel = pdf_bytes[lt_pos..]
            .iter()
            .position(|&b| b == b'>')
            .ok_or_else(|| PdfError::Other("Unterminated /Contents hex string".into()))?;
        (lt_pos, lt_pos + gt_rel + 1)
    } else {
        return Err(PdfError::Other(
            "Could not locate /Contents <...> in PDF".into(),
        ));
    };

    let br = [
        0usize,
        contents_lt_pos,
        contents_end,
        pdf_bytes.len() - contents_end,
    ];
    let (br_pos, br_formatted) = if let Some(pos) = find_subslice(&pdf_bytes, b"/ByteRange [") {
        (
            pos,
            format!(
                "/ByteRange [{:010} {:010} {:010} {:010}]",
                br[0], br[1], br[2], br[3]
            ),
        )
    } else if let Some(pos) = find_subslice(&pdf_bytes, b"/ByteRange[") {
        (
            pos,
            format!(
                "/ByteRange[{:010} {:010} {:010} {:010}]",
                br[0], br[1], br[2], br[3]
            ),
        )
    } else {
        return Err(PdfError::Other("Could not locate /ByteRange in PDF".into()));
    };
    let br_end_rel = pdf_bytes[br_pos..]
        .iter()
        .position(|&b| b == b']')
        .ok_or_else(|| PdfError::Other("Unterminated /ByteRange array".into()))?;
    let br_end = br_pos + br_end_rel + 1;
    if br_formatted.len() != br_end - br_pos {
        return Err(PdfError::Other(
            "ByteRange placeholder length mismatch".into(),
        ));
    }
    pdf_bytes[br_pos..br_end].copy_from_slice(br_formatted.as_bytes());

    let mut signed_payload = Vec::with_capacity(br[1] + br[3]);
    signed_payload.extend_from_slice(&pdf_bytes[br[0]..br[0] + br[1]]);
    signed_payload.extend_from_slice(&pdf_bytes[br[2]..br[2] + br[3]]);

    let cms_der = build_cms_detached_signature(&signed_payload, &cert, &key)?;
    let hex_str: String = cms_der.iter().map(|b| format!("{:02X}", b)).collect();
    let hex_capacity = contents_end - contents_lt_pos - 2;
    if hex_str.len() > hex_capacity {
        return Err(PdfError::Other(format!(
            "CMS signature ({} hex chars) exceeds reserved /Contents capacity ({})",
            hex_str.len(),
            hex_capacity
        )));
    }
    let padded_hex = format!("{:0<width$}", hex_str, width = hex_capacity);
    pdf_bytes[contents_lt_pos + 1..contents_end - 1].copy_from_slice(padded_hex.as_bytes());

    Ok(pdf_bytes)
}

fn verify_cms_signature(
    signed_payload: &[u8],
    cms_der: &[u8],
) -> Result<(Option<String>, bool, bool), String> {
    use signature::Verifier;

    let mut reader = der::SliceReader::new(cms_der)
        .map_err(|e| format!("Invalid CMS ContentInfo DER: {}", e))?;
    let content_info = ContentInfo::decode(&mut reader)
        .map_err(|e| format!("Invalid CMS ContentInfo DER: {}", e))?;
    if content_info.content_type != ID_SIGNED_DATA {
        return Err("CMS ContentInfo is not SignedData".to_string());
    }
    let signed_data_bytes = content_info
        .content
        .to_der()
        .map_err(|e| format!("Failed to encode SignedData Any: {}", e))?;
    let signed_data = SignedData::from_der(&signed_data_bytes)
        .map_err(|e| format!("Invalid CMS SignedData: {}", e))?;

    let signer_info = signed_data
        .signer_infos
        .0
        .iter()
        .next()
        .ok_or_else(|| "No SignerInfo in SignedData".to_string())?;

    let cert = signed_data
        .certificates
        .as_ref()
        .and_then(|cs| {
            cs.0.iter().find_map(|c| match c {
                CertificateChoices::Certificate(cert) => Some(cert.clone()),
                _ => None,
            })
        })
        .ok_or_else(|| "No X.509 certificate in SignedData".to_string())?;

    let signer_name = Some(cert.tbs_certificate.subject.to_string());

    let data_to_verify: Vec<u8> = if let Some(ref signed_attrs) = signer_info.signed_attrs {
        // Verify messageDigest attribute matches SHA-256 of signed_payload
        let actual_digest = Sha256::digest(signed_payload);
        let mut attr_digest_ok = false;
        let id_message_digest = const_oid::db::rfc5911::ID_MESSAGE_DIGEST;
        for attr in signed_attrs.iter() {
            if attr.oid == id_message_digest
                && let Some(val) = attr.values.iter().next()
                && let Ok(os) = OctetString::from_der(&val.to_der().unwrap_or_default())
                && os.as_bytes() == actual_digest.as_slice()
            {
                attr_digest_ok = true;
            }
        }
        if !attr_digest_ok {
            return Ok((signer_name, false, true));
        }
        signed_attrs
            .to_der()
            .map_err(|e| format!("Failed to encode signed_attrs: {}", e))?
    } else {
        signed_payload.to_vec()
    };

    let spki_der = cert
        .tbs_certificate
        .subject_public_key_info
        .to_der()
        .map_err(|e| format!("Failed to encode SPKI: {}", e))?;

    let sig_bytes = signer_info.signature.as_bytes();
    let sig_oid = signer_info.signature_algorithm.oid;

    let sig_valid = if sig_oid == ECDSA_WITH_SHA_256 {
        use pkcs8::DecodePublicKey;
        let verifying_key = p256::ecdsa::VerifyingKey::from_public_key_der(&spki_der)
            .map_err(|e| format!("Invalid ECDSA P-256 public key: {}", e))?;
        let sig = p256::ecdsa::DerSignature::from_bytes(sig_bytes)
            .map_err(|e| format!("Invalid ECDSA DER signature: {}", e))?;
        verifying_key.verify(&data_to_verify, &sig).is_ok()
    } else if sig_oid == SHA_256_WITH_RSA_ENCRYPTION {
        use pkcs8::DecodePublicKey;
        use rsa::pkcs1v15::{Signature, VerifyingKey};
        let rsa_pub = rsa::RsaPublicKey::from_public_key_der(&spki_der)
            .map_err(|e| format!("Invalid RSA public key: {}", e))?;
        let verifying_key = VerifyingKey::<rsa::sha2::Sha256>::new(rsa_pub);
        let sig = Signature::try_from(sig_bytes)
            .map_err(|e| format!("Invalid RSA signature: {}", e))?;
        verifying_key.verify(&data_to_verify, &sig).is_ok()
    } else {
        return Err(format!("Unsupported signature algorithm OID: {}", sig_oid));
    };

    Ok((signer_name, sig_valid, true))
}

pub fn verify_signatures(input_bytes: &[u8]) -> OperationResult<Vec<SignatureVerificationResult>> {
    let doc =
        lopdf::Document::load_mem(input_bytes).map_err(|e| PdfError::ParseError(e.to_string()))?;

    let mut results = Vec::new();

    for (_id, obj) in &doc.objects {
        let Ok(dict) = obj.as_dict() else {
            continue;
        };
        let is_sig_dict = dict
            .get(b"Type")
            .and_then(|o| o.as_name())
            .map(|n| n == b"Sig")
            .unwrap_or(false);
        if !is_sig_dict {
            continue;
        }

        let field_name = dict
            .get(b"Name")
            .and_then(|o| o.as_str())
            .map(|b| String::from_utf8_lossy(b).to_string())
            .unwrap_or_else(|_| "Signature".to_string());

        let sub_filter = dict
            .get(b"SubFilter")
            .and_then(|o| o.as_name())
            .ok()
            .map(|n| String::from_utf8_lossy(n).to_string());

        let byte_range = dict
            .get(b"ByteRange")
            .and_then(|o| o.as_array())
            .ok()
            .and_then(|arr| {
                if arr.len() == 4 {
                    let v0 = arr[0].as_i64().ok()? as usize;
                    let v1 = arr[1].as_i64().ok()? as usize;
                    let v2 = arr[2].as_i64().ok()? as usize;
                    let v3 = arr[3].as_i64().ok()? as usize;
                    Some([v0, v1, v2, v3])
                } else {
                    None
                }
            });

        let contents_bytes = dict
            .get(b"Contents")
            .and_then(|o| o.as_str())
            .ok()
            .map(|b| b.to_vec())
            .unwrap_or_default();

        if contents_bytes.is_empty() || contents_bytes.iter().all(|&b| b == 0) {
            results.push(SignatureVerificationResult {
                field_name,
                signer_name: None,
                sub_filter,
                byte_range,
                byte_range_valid: false,
                signature_valid: false,
                certificate_valid: false,
                is_structural_only: true,
                error: Some("Empty or placeholder /Contents".to_string()),
            });
            continue;
        }

        let Some(br) = byte_range else {
            results.push(SignatureVerificationResult {
                field_name,
                signer_name: None,
                sub_filter,
                byte_range: None,
                byte_range_valid: false,
                signature_valid: false,
                certificate_valid: false,
                is_structural_only: false,
                error: Some("Missing or invalid /ByteRange".to_string()),
            });
            continue;
        };

        let br_valid = br[0] + br[1] <= input_bytes.len()
            && br[2] + br[3] <= input_bytes.len()
            && br[1] > 0
            && br[2] >= br[0] + br[1];

        if !br_valid {
            results.push(SignatureVerificationResult {
                field_name,
                signer_name: None,
                sub_filter,
                byte_range: Some(br),
                byte_range_valid: false,
                signature_valid: false,
                certificate_valid: false,
                is_structural_only: false,
                error: Some("ByteRange out of bounds".to_string()),
            });
            continue;
        }

        let mut signed_payload = Vec::with_capacity(br[1] + br[3]);
        signed_payload.extend_from_slice(&input_bytes[br[0]..br[0] + br[1]]);
        signed_payload.extend_from_slice(&input_bytes[br[2]..br[2] + br[3]]);

        match verify_cms_signature(&signed_payload, &contents_bytes) {
            Ok((signer_name, sig_valid, cert_valid)) => {
                results.push(SignatureVerificationResult {
                    field_name,
                    signer_name,
                    sub_filter,
                    byte_range: Some(br),
                    byte_range_valid: true,
                    signature_valid: sig_valid,
                    certificate_valid: cert_valid,
                    is_structural_only: false,
                    error: if sig_valid {
                        None
                    } else {
                        Some("Cryptographic signature verification failed".to_string())
                    },
                });
            }
            Err(err) => {
                results.push(SignatureVerificationResult {
                    field_name,
                    signer_name: None,
                    sub_filter,
                    byte_range: Some(br),
                    byte_range_valid: true,
                    signature_valid: false,
                    certificate_valid: false,
                    is_structural_only: false,
                    error: Some(err),
                });
            }
        }
    }

    Ok(results)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::LopdfDocument;
    use lopdf::Document as LopdfInnerDocument;

    fn create_test_document() -> LopdfDocument {
        let mut inner = LopdfInnerDocument::with_version("1.5");
        let pages_id = inner.new_object_id();

        let mut pages_dict = lopdf::Dictionary::new();
        pages_dict.set("Type", lopdf::Object::Name(b"Pages".to_vec()));
        pages_dict.set("Kids", lopdf::Object::Array(vec![]));
        pages_dict.set("Count", lopdf::Object::Integer(0));
        inner.set_object(pages_id, pages_dict);

        let mut catalog_dict = lopdf::Dictionary::new();
        catalog_dict.set("Type", lopdf::Object::Name(b"Catalog".to_vec()));
        catalog_dict.set("Pages", lopdf::Object::Reference(pages_id));
        let catalog_id = inner.add_object(catalog_dict);

        inner
            .trailer
            .set("Root", lopdf::Object::Reference(catalog_id));

        LopdfDocument {
            inner,
            original_bytes: None,
            source: None,
        }
    }

    #[test]
    fn test_signature_operation() {
        let mut doc = create_test_document();
        let op = SignatureOperation::new();

        let result = op.execute(&mut doc);
        assert!(result.is_ok());

        let catalog_id = doc
            .inner
            .trailer
            .get(b"Root")
            .unwrap()
            .as_reference()
            .unwrap();
        let catalog = doc.inner.get_object(catalog_id).unwrap().as_dict().unwrap();

        let acroform_id = catalog.get(b"AcroForm").unwrap().as_reference().unwrap();
        let acroform = doc
            .inner
            .get_object(acroform_id)
            .unwrap()
            .as_dict()
            .unwrap();

        assert_eq!(acroform.get(b"SigFlags").unwrap().as_i64().unwrap(), 3);
    }

    #[test]
    fn test_pades_sign_and_verify_roundtrip() {
        let cert = rcgen::generate_simple_self_signed(vec!["signer.example.com".to_string()])
            .expect("generate self-signed cert");
        let cert_pem = cert.cert.pem().into_bytes();
        let key_pem = cert.key_pair.serialize_pem().into_bytes();

        let mut doc = create_test_document();
        let mut pdf_bytes = Vec::new();
        doc.inner.save_to(&mut pdf_bytes).expect("save test pdf");

        let config = SigningConfig {
            cert_bytes: Some(cert_pem),
            key_bytes: Some(key_pem),
            signer_name: Some("Test Signer".to_string()),
            reason: Some("Approval".to_string()),
            location: Some("Test Lab".to_string()),
            contact_info: None,
        };

        let signed_bytes = sign_pdf_bytes(&pdf_bytes, &config).expect("sign_pdf_bytes");
        let results = verify_signatures(&signed_bytes).expect("verify_signatures");

        assert_eq!(results.len(), 1);
        let res = &results[0];
        assert!(res.byte_range_valid, "ByteRange should be valid: {:?}", res.error);
        assert!(res.signature_valid, "Signature should be valid: {:?}", res.error);
        assert!(res.certificate_valid, "Certificate should be valid: {:?}", res.error);
        assert!(!res.is_structural_only);
    }

    #[test]
    fn test_pades_tampered_pdf_fails_verification() {
        let cert = rcgen::generate_simple_self_signed(vec!["signer.example.com".to_string()])
            .expect("generate self-signed cert");
        let cert_pem = cert.cert.pem().into_bytes();
        let key_pem = cert.key_pair.serialize_pem().into_bytes();

        let mut doc = create_test_document();
        let mut pdf_bytes = Vec::new();
        doc.inner.save_to(&mut pdf_bytes).expect("save test pdf");

        let config = SigningConfig {
            cert_bytes: Some(cert_pem),
            key_bytes: Some(key_pem),
            signer_name: Some("Test Signer".to_string()),
            reason: None,
            location: None,
            contact_info: None,
        };

        let mut signed_bytes = sign_pdf_bytes(&pdf_bytes, &config).expect("sign_pdf_bytes");
        // Tamper with a byte inside the first ByteRange region (e.g. byte 10 in header/body)
        signed_bytes[10] ^= 0xFF;

        let results = verify_signatures(&signed_bytes).expect("verify_signatures");
        assert_eq!(results.len(), 1);
        assert!(!results[0].signature_valid, "Tampered PDF must fail signature verification");
    }

    #[test]
    fn test_verify_unsigned_pdf_returns_empty() {
        let mut doc = create_test_document();
        let mut pdf_bytes = Vec::new();
        doc.inner.save_to(&mut pdf_bytes).expect("save test pdf");

        let results = verify_signatures(&pdf_bytes).expect("verify_signatures");
        assert!(results.is_empty());
    }
}
