//! Random secrets the packages hand out, such as API tokens, and how they are held until their client has them.

use std::error::Error;
use std::fmt;

use crate::REMOVED;

/// A random string of `length` letters and digits, for a token, a client secret or a link, with about 5.95 bits of
/// randomness a character.
///
/// Unlike `str::random`, which the `laravel` crate exports, it doesn't panic when the operating system has no
/// randomness to give: the request that needed it fails with an error instead.
///
/// ```
/// let token = laravel_rust_support::random_token(43)?;
///
/// assert_eq!(token.len(), 43);
/// assert!(token.chars().all(|character| character.is_ascii_alphanumeric()));
/// # Ok::<(), laravel_rust_support::NoRandomness>(())
/// ```
///
/// # Errors
///
/// [`NoRandomness`] when the operating system can't provide random bytes.
pub fn random_token(length: usize) -> Result<String, NoRandomness> {
    // The framework has the same function as `laravel_core::str::try_random`, which the `laravel` crate doesn't export.
    // Remove this one with `NoRandomness` as soon as `laravel::str::try_random` is public.
    const ALPHABET: &[u8; 62] = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
    // 248 is the largest multiple of 62 a byte holds: a byte above it would make the first letters likelier.
    const UNBIASED_BELOW: u8 = 248;

    let mut token = String::with_capacity(length);
    let mut bytes = [0; 64];
    while token.len() < length {
        getrandom::fill(&mut bytes).map_err(NoRandomness)?;
        let missing = length - token.len();
        token.extend(
            bytes
                .iter()
                .filter(|&&byte| byte < UNBIASED_BELOW)
                .take(missing)
                .map(|&byte| char::from(ALPHABET[usize::from(byte % 62)])),
        );
    }

    Ok(token)
}

/// The operating system couldn't provide random bytes for [`random_token`].
#[derive(Debug)]
pub struct NoRandomness(getrandom::Error);

impl fmt::Display for NoRandomness {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("the operating system couldn't provide random bytes")
    }
}

impl Error for NoRandomness {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.0)
    }
}

/// A secret as its client gets it, once, such as a new API token or client secret.
///
/// It shows only where the code asks for it with [`expose`](Self::expose): its debug output is
/// `PlainSecret([removed])`, and it has no `Display` and no `Serialize`, so it reaches no log line, page or JSON by
/// accident.
///
/// ```
/// use laravel_rust_support::PlainSecret;
///
/// let secret = PlainSecret::from(String::from("tok_7Hq"));
///
/// assert_eq!(secret.expose(), "tok_7Hq");
/// assert_eq!(format!("{secret:?}"), "PlainSecret([removed])");
/// ```
pub struct PlainSecret(String);

impl PlainSecret {
    /// The secret as text, to show its holder once or hand to the client.
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl From<String> for PlainSecret {
    fn from(secret: String) -> Self {
        Self(secret)
    }
}

impl fmt::Debug for PlainSecret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("PlainSecret").field(&format_args!("{REMOVED}")).finish()
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    #[test]
    fn a_token_has_the_length_asked_for_in_letters_and_digits() {
        for length in [0, 1, 43, 64, 200] {
            let token = random_token(length).unwrap();

            assert_eq!(token.len(), length);
            assert!(token.chars().all(|character| character.is_ascii_alphanumeric()));
        }
    }

    #[test]
    fn tokens_use_every_letter_and_digit_and_differ() {
        let tokens: Vec<String> = (0..50).map(|_| random_token(64).unwrap()).collect();
        let characters: BTreeSet<char> = tokens.iter().flat_map(|token| token.chars()).collect();
        let distinct: BTreeSet<&String> = tokens.iter().collect();

        assert_eq!(characters.len(), 62);
        assert_eq!(distinct.len(), tokens.len());
    }

    #[test]
    fn a_plain_secret_shows_only_when_asked() {
        let secret = PlainSecret::from(String::from("oauth_rt_abc"));

        assert_eq!(secret.expose(), "oauth_rt_abc");
        assert_eq!(format!("{secret:?}"), "PlainSecret([removed])");
        assert_eq!(format!("{:?}", Some(&secret)), "Some(PlainSecret([removed]))");
    }

    #[test]
    fn no_randomness_says_so_and_keeps_the_cause() {
        let error = NoRandomness(getrandom::Error::UNSUPPORTED);

        assert_eq!(error.to_string(), "the operating system couldn't provide random bytes");
        assert!(error.source().is_some());
    }
}
