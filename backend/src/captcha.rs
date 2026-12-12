//! Self-hosted proof-of-work captcha (ADR-003), compatible in spirit with the open ALTCHA
//! scheme:
//!
//! - `salt`      = `<32 hex chars>.<expiry unix seconds>`
//! - `challenge` = hex(SHA-256(salt + decimal(number))) for a secret random `number`
//! - `signature` = hex(HMAC-SHA256(secret, salt + ":" + challenge))
//!
//! The client brute-forces `number` in `0..=max_number`. The server checks the signature,
//! the expiry and the hash; single use is enforced by the caller (`used_challenges` table).

use hmac::{Hmac, KeyInit, Mac};
use rand::{Rng, RngExt};
use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::model::CaptchaSolution;

type HmacSha256 = Hmac<Sha256>;

#[derive(Debug, Clone, Serialize)]
pub struct Challenge {
    pub algorithm: &'static str,
    pub challenge: String,
    pub salt: String,
    pub max_number: u64,
    pub signature: String,
    /// Unix seconds; informational for the client (renew before it expires).
    pub expires: i64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum CaptchaError {
    Malformed,
    BadSignature,
    Expired,
    WrongSolution,
}

pub fn issue(secret: &[u8], max_number: u64, now: i64, ttl_secs: i64) -> Challenge {
    let mut rng = rand::rng();
    let mut nonce = [0u8; 16];
    rng.fill_bytes(&mut nonce);
    let expires = now + ttl_secs;
    let salt = format!("{}.{}", hex::encode(nonce), expires);
    let number = rng.random_range(0..=max_number);
    let challenge = hash_hex(&salt, number);
    let signature = sign(secret, &salt, &challenge);
    Challenge { algorithm: "SHA-256", challenge, salt, max_number, signature, expires }
}

/// Verify a solution. Returns the expiry (unix seconds) on success, used to keep the
/// replay-protection entry exactly as long as needed.
pub fn verify(secret: &[u8], solution: &CaptchaSolution, now: i64) -> Result<i64, CaptchaError> {
    // Canonical form only: lowercase hex, `<32 hex>.<digits>` salt. Otherwise one solution
    // could be replayed with differently cased signatures (the replay key is the string).
    if !is_lower_hex(&solution.challenge, 64) || !is_lower_hex(&solution.signature, 64) || !valid_salt(&solution.salt) {
        return Err(CaptchaError::Malformed);
    }
    let expected = hex::decode(&solution.signature).map_err(|_| CaptchaError::Malformed)?;
    let mut mac = mac(secret);
    mac.update(format!("{}:{}", solution.salt, solution.challenge).as_bytes());
    // `verify_slice` compares in constant time.
    mac.verify_slice(&expected).map_err(|_| CaptchaError::BadSignature)?;

    let expires: i64 = solution
        .salt
        .rsplit_once('.')
        .and_then(|(_, e)| e.parse().ok())
        .ok_or(CaptchaError::Malformed)?;
    if expires < now {
        return Err(CaptchaError::Expired);
    }
    if hash_hex(&solution.salt, solution.number) != solution.challenge {
        return Err(CaptchaError::WrongSolution);
    }
    Ok(expires)
}

fn is_lower_hex(value: &str, len: usize) -> bool {
    value.len() == len && value.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn valid_salt(salt: &str) -> bool {
    salt.split_once('.').is_some_and(|(nonce, expires)| {
        is_lower_hex(nonce, 32) && !expires.is_empty() && expires.len() <= 12 && expires.bytes().all(|b| b.is_ascii_digit())
    })
}

/// Derive an independent sub-key from the master secret, so that the captcha signature and
/// the pseudonymisation of IPs never share a key.
pub fn derive_key(master: &[u8], label: &str) -> Vec<u8> {
    let mut mac = mac(master);
    mac.update(b"bahnstory-key-v1:");
    mac.update(label.as_bytes());
    mac.finalize().into_bytes().to_vec()
}

fn hash_hex(salt: &str, number: u64) -> String {
    let mut hasher = Sha256::new();
    hasher.update(salt.as_bytes());
    hasher.update(number.to_string().as_bytes());
    hex::encode(hasher.finalize())
}

fn mac(secret: &[u8]) -> HmacSha256 {
    <HmacSha256 as KeyInit>::new_from_slice(secret).expect("HMAC accepts keys of any length")
}

fn sign(secret: &[u8], salt: &str, challenge: &str) -> String {
    let mut mac = mac(secret);
    mac.update(format!("{salt}:{challenge}").as_bytes());
    hex::encode(mac.finalize().into_bytes())
}

/// Keyed hash used to pseudonymise values such as client IPs (flags).
pub fn keyed_hash(secret: &[u8], purpose: &str, value: &str) -> String {
    let mut mac = mac(secret);
    mac.update(purpose.as_bytes());
    mac.update(b"\0");
    mac.update(value.as_bytes());
    hex::encode(mac.finalize().into_bytes())
}

/// Brute-force solver, used by tests and the `selftest` path.
pub fn solve(challenge: &Challenge) -> Option<CaptchaSolution> {
    (0..=challenge.max_number).find(|n| hash_hex(&challenge.salt, *n) == challenge.challenge).map(|number| {
        CaptchaSolution {
            salt: challenge.salt.clone(),
            challenge: challenge.challenge.clone(),
            signature: challenge.signature.clone(),
            number,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECRET: &[u8] = b"test-secret";

    #[test]
    fn round_trip() {
        let c = issue(SECRET, 2000, 1_000, 600);
        let solution = solve(&c).expect("solvable");
        assert_eq!(verify(SECRET, &solution, 1_000), Ok(1_600));
    }

    #[test]
    fn rejects_tampering() {
        let c = issue(SECRET, 2000, 1_000, 600);
        let good = solve(&c).unwrap();

        let mut wrong = good.clone();
        wrong.number += 1;
        assert_eq!(verify(SECRET, &wrong, 1_000), Err(CaptchaError::WrongSolution));

        assert_eq!(verify(b"other", &good, 1_000), Err(CaptchaError::BadSignature));
        assert_eq!(verify(SECRET, &good, 1_601), Err(CaptchaError::Expired));

        // Extending the expiry invalidates the signature.
        let mut extended = good.clone();
        extended.salt = format!("{}.{}", extended.salt.split_once('.').unwrap().0, 99_999);
        assert_eq!(verify(SECRET, &extended, 1_000), Err(CaptchaError::BadSignature));

        let mut garbage = good.clone();
        garbage.signature = "zz".repeat(32);
        assert_eq!(verify(SECRET, &garbage, 1_000), Err(CaptchaError::Malformed));

        // Same signature in another letter case must not count as a different challenge.
        let mut upper = good.clone();
        upper.signature = upper.signature.to_uppercase();
        assert_eq!(verify(SECRET, &upper, 1_000), Err(CaptchaError::Malformed));
        let mut upper_challenge = good;
        upper_challenge.challenge = upper_challenge.challenge.to_uppercase();
        assert_eq!(verify(SECRET, &upper_challenge, 1_000), Err(CaptchaError::Malformed));
    }

    #[test]
    fn derived_keys_differ() {
        assert_ne!(derive_key(SECRET, "captcha"), derive_key(SECRET, "pseudonym"));
        assert_eq!(derive_key(SECRET, "captcha").len(), 32);
    }

    #[test]
    fn known_vector() {
        // Must match frontend/src/lib/sha256.test.ts
        assert_eq!(
            hash_hex("abc.1", 42),
            hex::encode(Sha256::digest(b"abc.142")),
        );
        assert_eq!(
            hex::encode(Sha256::digest(b"abc")),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}
