//! Incremental hashes and exact binary comparison; no file-sized allocation.
use super::*;
use base64::{Engine, engine::general_purpose::STANDARD};
use hmac::{Hmac, Mac};
use sha1::Sha1;
use sha2::{Digest, Sha256, Sha384, Sha512};
use std::collections::BTreeMap;
use std::io::Read;

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct EncodedDigest {
    pub hex: String,
    pub base64: String,
}
#[derive(Clone, Debug, Serialize)]
pub struct HashResult {
    pub size: u64,
    pub digests: BTreeMap<String, EncodedDigest>,
}
pub fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8] = b"0123456789abcdef";
    let mut text = String::with_capacity(bytes.len().saturating_mul(2));
    for &b in bytes {
        text.push(DIGITS[(b >> 4) as usize] as char);
        text.push(DIGITS[(b & 15) as usize] as char);
    }
    text
}
fn encoded(bytes: &[u8]) -> EncodedDigest {
    EncodedDigest {
        hex: hex(bytes),
        base64: STANDARD.encode(bytes),
    }
}
enum Hashes {
    Plain(Sha256, Sha384, Sha512, Sha1),
    Keyed(Hmac<Sha256>, Hmac<Sha384>, Hmac<Sha512>, Hmac<Sha1>),
}
impl Hashes {
    fn new(key: Option<&[u8]>) -> Result<Self> {
        match key {
            None => Ok(Self::Plain(
                Sha256::new(),
                Sha384::new(),
                Sha512::new(),
                Sha1::new(),
            )),
            Some([]) => Err(error("missing-key", "Enter an HMAC secret key.")),
            Some(key) if key.len() > 64 * 1024 => {
                Err(error("resource-limit", "HMAC key exceeds 64 KiB."))
            }
            Some(key) => Ok(Self::Keyed(
                <Hmac<Sha256> as Mac>::new_from_slice(key)
                    .map_err(|_| error("invalid-key", "Invalid HMAC key."))?,
                <Hmac<Sha384> as Mac>::new_from_slice(key)
                    .map_err(|_| error("invalid-key", "Invalid HMAC key."))?,
                <Hmac<Sha512> as Mac>::new_from_slice(key)
                    .map_err(|_| error("invalid-key", "Invalid HMAC key."))?,
                <Hmac<Sha1> as Mac>::new_from_slice(key)
                    .map_err(|_| error("invalid-key", "Invalid HMAC key."))?,
            )),
        }
    }
    fn update(&mut self, bytes: &[u8]) {
        match self {
            Self::Plain(a, b, c, d) => {
                a.update(bytes);
                b.update(bytes);
                c.update(bytes);
                d.update(bytes);
            }
            Self::Keyed(a, b, c, d) => {
                a.update(bytes);
                b.update(bytes);
                c.update(bytes);
                d.update(bytes);
            }
        }
    }
    fn finish(self) -> BTreeMap<String, EncodedDigest> {
        let values = match self {
            Self::Plain(a, b, c, d) => [
                encoded(&a.finalize()),
                encoded(&b.finalize()),
                encoded(&c.finalize()),
                encoded(&d.finalize()),
            ],
            Self::Keyed(a, b, c, d) => [
                encoded(&a.finalize().into_bytes()),
                encoded(&b.finalize().into_bytes()),
                encoded(&c.finalize().into_bytes()),
                encoded(&d.finalize().into_bytes()),
            ],
        };
        ["sha256", "sha384", "sha512", "sha1"]
            .into_iter()
            .zip(values)
            .map(|(name, value)| (name.into(), value))
            .collect()
    }
}
pub fn hash_reader(
    reader: &mut impl Read,
    observed_size: u64,
    hmac_key: Option<&[u8]>,
    control: &mut impl Control,
) -> Result<HashResult> {
    let mut hashes = Hashes::new(hmac_key)?;
    stream_exact(reader, observed_size, control, |bytes| {
        hashes.update(bytes);
        Ok(())
    })?;
    Ok(HashResult {
        size: observed_size,
        digests: hashes.finish(),
    })
}
pub fn display_digest(digest: &EncodedDigest, encoding: &str, uppercase: bool) -> Result<String> {
    match encoding {
        "Hex" => Ok(if uppercase {
            digest.hex.to_ascii_uppercase()
        } else {
            digest.hex.clone()
        }),
        "Base64" => Ok(digest.base64.clone()),
        _ => Err(error("invalid-option", "Choose Hex or Base64.")),
    }
}
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct Verification {
    pub matches: Option<bool>,
    pub algorithm: String,
    pub encoding: String,
}
pub fn verify_digest(
    algorithm: &str,
    digest: &EncodedDigest,
    expected: &str,
) -> Result<Verification> {
    if expected.len() > 1024 {
        return Err(error("resource-limit", "Expected checksum exceeds 1 KiB."));
    }
    if !["sha256", "sha384", "sha512", "sha1"].contains(&algorithm) {
        return Err(error("invalid-option", "Unsupported hash algorithm."));
    }
    let mut value = expected.trim();
    if value.is_empty() {
        return Ok(Verification {
            matches: None,
            algorithm: algorithm.into(),
            encoding: String::new(),
        });
    }
    let mut prefixed = false;
    for prefix in ["sha256", "sha384", "sha512", "sha1"] {
        if let Some(head) = value.get(..prefix.len()) {
            if head.eq_ignore_ascii_case(prefix)
                && matches!(value.as_bytes().get(prefix.len()), Some(b':' | b'-'))
            {
                if algorithm != prefix {
                    return Err(error(
                        "algorithm-mismatch",
                        "Expected checksum names a different algorithm.",
                    ));
                }
                value = value[prefix.len() + 1..].trim();
                prefixed = true;
                break;
            }
        }
    }
    let is_hex = value.len() == digest.hex.len() && value.bytes().all(|b| b.is_ascii_hexdigit());
    let matches = if is_hex {
        value.eq_ignore_ascii_case(&digest.hex)
    } else {
        !prefixed && value == digest.base64
    };
    Ok(Verification {
        matches: Some(matches),
        algorithm: algorithm.into(),
        encoding: if is_hex || prefixed { "Hex" } else { "Base64" }.into(),
    })
}
/// GNU checksum escaping: leading backslash flags escaped backslash/LF names.
/// Reject CR/NUL rather than generating records with ambiguous terminal controls.
pub fn checksum_record(name: &str, sha256: &str) -> Result<String> {
    if name.is_empty() || name.len() > 4096 || name.contains(['\r', '\0']) || name.contains('/') {
        return Err(error(
            "invalid-filename",
            "Checksum exports need a nonempty basename without CR, NUL or slash.",
        ));
    }
    if sha256.len() != 64 || !sha256.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(error(
            "invalid-checksum",
            "SHA256SUMS requires a complete SHA-256 digest.",
        ));
    }
    let escaped = name.contains(['\\', '\n']);
    let name = name.replace('\\', "\\\\").replace('\n', "\\n");
    Ok(format!(
        "{}{}  {}\n",
        if escaped { "\\" } else { "" },
        sha256.to_ascii_lowercase(),
        name
    ))
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CompareResult {
    pub equal: bool,
    pub size_a: u64,
    pub size_b: u64,
    pub differing_bytes: u64,
    pub first_difference: Option<u64>,
    pub first_difference_hex: Option<String>,
    pub sha256_a: String,
    pub sha256_b: String,
    pub context: Option<CompareContext>,
}
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CompareContext {
    pub start: u64,
    pub a_hex: String,
    pub b_hex: String,
}
pub fn compare_readers(
    a: &mut impl Read,
    size_a: u64,
    b: &mut impl Read,
    size_b: u64,
    control: &mut impl Control,
) -> Result<CompareResult> {
    let total = add(size_a, size_b)?;
    let end = size_a.max(size_b);
    let mut ba = vec![0u8; BUFFER_BYTES];
    let mut bb = vec![0u8; BUFFER_BYTES];
    let (mut ha, mut hb) = (Sha256::new(), Sha256::new());
    let (mut offset, mut mismatches, mut first) = (0u64, 0u64, None);
    let mut before_a = std::collections::VecDeque::with_capacity(16);
    let mut before_b = std::collections::VecDeque::with_capacity(16);
    let (mut ca, mut cb) = (Vec::new(), Vec::new());
    while offset < end {
        let wanted = (end - offset).min(BUFFER_BYTES as u64) as usize;
        let na = (size_a.saturating_sub(offset)).min(wanted as u64) as usize;
        let nb = (size_b.saturating_sub(offset)).min(wanted as u64) as usize;
        if read_filled(a, &mut ba[..na], control)? != na
            || read_filled(b, &mut bb[..nb], control)? != nb
        {
            return Err(error(
                "changed-input",
                "A compared file ended before its observed size.",
            ));
        }
        ha.update(&ba[..na]);
        hb.update(&bb[..nb]);
        for i in 0..wanted {
            let av = ba.get(i).copied().filter(|_| i < na);
            let bv = bb.get(i).copied().filter(|_| i < nb);
            let at = add(offset, i as u64)?;
            if av != bv {
                mismatches = add(mismatches, 1)?;
                if first.is_none() {
                    first = Some(at);
                    ca.extend(before_a.iter().copied());
                    cb.extend(before_b.iter().copied());
                }
            }
            if let Some(start) = first {
                if at.saturating_sub(start) <= 16 {
                    if let Some(v) = av {
                        ca.push(v);
                    }
                    if let Some(v) = bv {
                        cb.push(v);
                    }
                }
            } else {
                if let Some(v) = av {
                    if before_a.len() == 16 {
                        before_a.pop_front();
                    }
                    before_a.push_back(v);
                }
                if let Some(v) = bv {
                    if before_b.len() == 16 {
                        before_b.pop_front();
                    }
                    before_b.push_back(v);
                }
            }
        }
        offset = add(offset, wanted as u64)?;
        control.progress(add(offset.min(size_a), offset.min(size_b))?, Some(total));
    }
    if read_some(a, &mut ba[..1], control)? != 0 || read_some(b, &mut bb[..1], control)? != 0 {
        return Err(error(
            "changed-input",
            "A compared file grew beyond its observed size.",
        ));
    }
    Ok(CompareResult {
        equal: mismatches == 0,
        size_a,
        size_b,
        differing_bytes: mismatches,
        first_difference: first,
        first_difference_hex: first.map(|at| format!("0x{at:x}")),
        sha256_a: hex(&ha.finalize()),
        sha256_b: hex(&hb.finalize()),
        context: first.map(|at| CompareContext {
            start: at.saturating_sub(16),
            a_hex: hex(&ca),
            b_hex: hex(&cb),
        }),
    })
}
