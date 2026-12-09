//! How the packages store a random secret they look up by, such as an API token or a confirmation link.

use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;

/// The SHA-256 of `secret` in lowercase hex, as the packages store a random secret and look it up again.
///
/// A fast hash is enough for a secret of at least 112 random bits (NIST SP 800-63B §5.1.2.2); never use it for a
/// password, which needs the framework's slow hash.
///
/// ```
/// assert_eq!(
///     laravel_rust_support::sha256_hex("abc"),
///     "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
/// );
/// ```
#[must_use]
pub fn sha256_hex(secret: impl AsRef<[u8]>) -> String {
    hex::encode(Sha256::digest(secret))
}

/// Whether two hashes are the same, in a time that doesn't tell how much of them matched.
///
/// Only their lengths tell in the time, which is no secret: every hash of [`sha256_hex`] has 64 characters.
///
/// ```
/// use laravel_rust_support::{same_hash, sha256_hex};
///
/// let stored = sha256_hex("tok_secret");
/// assert!(same_hash(&stored, &sha256_hex("tok_secret")));
/// assert!(!same_hash(&stored, &sha256_hex("tok_guess")));
/// ```
#[must_use]
pub fn same_hash(stored: &str, computed: &str) -> bool {
    stored.as_bytes().ct_eq(computed.as_bytes()).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hash_is_sha256_in_lowercase_hex() {
        // FIPS 180-4's examples for one and for two blocks.
        assert_eq!(
            sha256_hex("abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            sha256_hex("abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
        assert_eq!(sha256_hex([0xff_u8, 0x00]), sha256_hex(vec![0xff_u8, 0x00]));
    }

    #[test]
    fn only_the_same_hash_matches() {
        let stored = sha256_hex("a");

        assert!(same_hash(&stored, &sha256_hex("a")));
        assert!(!same_hash(&stored, &sha256_hex("b")));
        assert!(!same_hash(&stored, &stored[..63]));
        assert!(!same_hash(&stored, ""));
    }
}
