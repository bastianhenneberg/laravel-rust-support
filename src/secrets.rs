//! Which names hold a secret, so that their values stay out of logs and records.
//!
//! The names follow Rails' `filter_parameters` and the OWASP Logging Cheat Sheet's data to exclude: passwords, keys,
//! tokens, credentials, session ids and certificates (OWASP ASVS 4.0.3 V7.1.1).

/// What a secret's value becomes where a package keeps a record of it.
pub const REMOVED: &str = "[removed]";

/// Parts of a name that mark it as a secret wherever they appear, compared without regard to case.
const SECRET_PARTS: [&str; 11] = [
    "passw",
    "passphrase",
    "secret",
    "token",
    "crypt",
    "credential",
    "authorization",
    "bearer",
    "cookie",
    "certificate",
    "signature",
];

/// Words that mark a name as a secret only as a whole word of it, so that `pinned` or `assault` stay readable.
const SECRET_WORDS: [&str; 13] = [
    "pwd", "apikey", "otp", "totp", "pin", "jwt", "salt", "ssn", "cvv", "cvc", "sid", "dsn", "mnemonic",
];

/// Last words that mark a name as a secret, as in `api_key`, `privateKey` or `recovery_codes`, unless the word before
/// is one of [`NOT_SECRET_BEFORE`].
const SECRET_LAST_WORDS: [&str; 4] = ["key", "keys", "code", "codes"];

/// Words before a last word of [`SECRET_LAST_WORDS`] that name something nobody keeps secret, such as `primary_key`
/// or `zip_code`.
const NOT_SECRET_BEFORE: [&str; 17] = [
    "primary",
    "foreign",
    "sort",
    "cache",
    "idempotency",
    "partition",
    "zip",
    "postal",
    "country",
    "status",
    "error",
    "language",
    "currency",
    "area",
    "response",
    "exit",
    "color",
];

/// Whether a field, header or parameter named `name` holds a secret.
///
/// A name is split into words at anything but letters and digits and where a capital follows a small letter, so
/// `X-Api-Key`, `api.key`, `api_key` and `apiKey` are the same name. It is a secret by a part (`passw`, `token`,
/// `secret`, …), by a whole word (`pin`, `otp`, `jwt`, …), by its last word (`api_key`, `recovery_codes`, but not
/// `primary_key` or `zip_code`), or as a session's id (`session`, `session_id`, but not `session_count`).
///
/// ```
/// use laravel_rust_support::is_secret_name;
///
/// assert!(is_secret_name("password_confirmation"));
/// assert!(is_secret_name("X-Api-Key"));
/// assert!(is_secret_name("oneTimeCode"));
/// assert!(!is_secret_name("primary_key"));
/// assert!(!is_secret_name("pinned"));
/// ```
#[must_use]
pub fn is_secret_name(name: &str) -> bool {
    let lower = name.to_lowercase();
    if SECRET_PARTS.iter().any(|part| lower.contains(part)) {
        return true;
    }

    let words: Vec<String> = words(name).collect();
    if words.iter().any(|word| SECRET_WORDS.contains(&word.as_str())) {
        return true;
    }
    let (before, last) = match words.as_slice() {
        [.., before, last] => (Some(before.as_str()), last.as_str()),
        [last] => (None, last.as_str()),
        [] => return false,
    };
    match (before, last) {
        (_, "session") | (Some("session"), "id" | "key") => true,
        (before, last) if SECRET_LAST_WORDS.contains(&last) => {
            !before.is_some_and(|before| NOT_SECRET_BEFORE.contains(&before))
        }
        _ => false,
    }
}

/// The secret names of one application: those of [`is_secret_name`], with the application's own added or taken out.
///
/// ```
/// use laravel_rust_support::SecretNames;
///
/// let secrets = SecretNames::default().also(["iban"]).except(["password_reset"]);
///
/// assert!(secrets.is_secret("customer_IBAN"));
/// assert!(secrets.is_secret("password"));
/// assert!(!secrets.is_secret("password_reset"));
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SecretNames {
    also: Vec<String>,
    except: Vec<String>,
}

impl SecretNames {
    /// Parts of names that are secrets in this application besides the usual ones, such as `iban`: matched anywhere
    /// in a name, without regard to case.
    #[must_use]
    pub fn also(mut self, parts: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.also
            .extend(parts.into_iter().map(|part| part.into().to_lowercase()));
        self
    }

    /// Whole names that are no secret in this application although they look like one, such as `password_reset`
    /// for a yes or no: compared without regard to case. They win over the usual names and over [`also`](Self::also).
    #[must_use]
    pub fn except(mut self, names: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.except
            .extend(names.into_iter().map(|name| name.into().to_lowercase()));
        self
    }

    /// Whether `name` holds a secret in this application.
    #[must_use]
    pub fn is_secret(&self, name: &str) -> bool {
        let lower = name.to_lowercase();
        if self.except.contains(&lower) {
            return false;
        }

        is_secret_name(name) || self.also.iter().any(|part| lower.contains(part.as_str()))
    }
}

/// The words of a name, in lower case: split at anything but letters and digits, and where a capital follows a small
/// letter, as in `oneTimeCode`.
fn words(name: &str) -> impl Iterator<Item = String> {
    let mut words: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut previous_lower = false;
    for character in name.chars() {
        let starts_word = !character.is_alphanumeric() || (character.is_uppercase() && previous_lower);
        if starts_word && !current.is_empty() {
            words.push(std::mem::take(&mut current));
        }
        if character.is_alphanumeric() {
            current.extend(character.to_lowercase());
        }
        previous_lower = character.is_lowercase();
    }
    words.push(current);

    words.into_iter().filter(|word| !word.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    // The names the packages' own lists were tested with before they came here: laravel-rust-mcp-access,
    // laravel-rust-audit, laravel-rust-monitor and laravel-rust-devtools.
    const SECRETS: &[&str] = &[
        "password",
        "new_password",
        "password_confirmation",
        "user.password_hash",
        "passwd",
        "pwd",
        "passphrase",
        "clientSecret",
        "client_secret",
        "api_token",
        "token",
        "x-csrf-token",
        "API_KEY",
        "api_key",
        "api-key",
        "api.key",
        "x-api-key",
        "apikey",
        "privateKey",
        "private-key",
        "recovery_codes",
        "code",
        "otp",
        "oneTimeCode",
        "oneTimePin",
        "pin",
        "credentials",
        "Authorization",
        "bearer",
        "cookie",
        "jwt",
        "cvv",
        "ssn",
        "session",
        "session_id",
        "signature",
    ];

    const NOT_SECRETS: &[&str] = &[
        "name",
        "email",
        "user",
        "login",
        "keyboard",
        "country",
        "pinned",
        "enabled",
        "area",
        "route",
        "db.query.text",
        "session_count",
        "zip_code",
        "postal_code",
        "countryCode",
        "status_code",
        "primary_key",
        "sortKey",
        "cache_key",
        "cache.key",
        "idempotency_key",
        "key_id",
        "monkey",
        "hotkey",
        "keywords",
        "spinner",
    ];

    #[test]
    fn every_name_the_packages_kept_out_is_a_secret() {
        for name in SECRETS {
            assert!(is_secret_name(name), "{name}");
        }
    }

    #[test]
    fn names_that_only_look_like_a_secret_stay_readable() {
        for name in NOT_SECRETS {
            assert!(!is_secret_name(name), "{name}");
        }
    }

    #[test]
    fn an_empty_name_is_no_secret() {
        assert!(!is_secret_name(""));
        assert!(!is_secret_name("--"));
    }

    #[test]
    fn an_application_adds_its_own_parts() {
        let secrets = SecretNames::default().also(["IBAN", "card"]);

        assert!(secrets.is_secret("iban"));
        assert!(secrets.is_secret("card_number"));
        assert!(secrets.is_secret("token"));
        assert!(!secrets.is_secret("name"));
    }

    #[test]
    fn an_application_takes_out_whole_names_only() {
        let secrets = SecretNames::default()
            .also(["iban"])
            .except(["Password_Reset", "iban_country"]);

        assert!(!secrets.is_secret("password_reset"));
        assert!(!secrets.is_secret("PASSWORD_RESET"));
        assert!(!secrets.is_secret("iban_country"));
        assert!(secrets.is_secret("password"));
        assert!(secrets.is_secret("password_reset_token"));
        assert!(secrets.is_secret("iban"));
    }

    #[test]
    fn without_additions_the_names_are_the_usual_ones() {
        let secrets = SecretNames::default();

        for name in SECRETS {
            assert!(secrets.is_secret(name), "{name}");
        }
        for name in NOT_SECRETS {
            assert!(!secrets.is_secret(name), "{name}");
        }
    }
}
