//! Which names hold a secret, so that their values stay out of logs and records.
//!
//! The names follow Rails' `filter_parameters` and the OWASP Logging Cheat Sheet's data to exclude: passwords, keys,
//! tokens, credentials, session ids and certificates (OWASP ASVS 4.0.3 V7.1.1), and the secret parameters of OAuth
//! (RFC 7636 `code_verifier`, RFC 7523 `client_assertion`).

/// What a secret's value becomes where a package keeps a record of it.
pub const REMOVED: &str = "[removed]";

/// Parts of a name that mark it as a secret wherever they appear, compared without regard to case and with `-` and
/// `.` read as `_`, so `X-Api-Key` holds `api_key` and `PHPSESSID` holds `sessid`.
const SECRET_PARTS: [&str; 19] = [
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
    "session",
    "sessid",
    "api_key",
    "apikey",
    "private_key",
    "code_verifier",
    "assertion",
    "hmac",
];

/// Words that mark a name as a secret only as a whole word of it, so that `pinned` or `assault` stay readable.
const SECRET_WORDS: [&str; 18] = [
    "pwd", "pw", "pass", "auth", "otp", "totp", "pin", "jwt", "salt", "ssn", "cvv", "cvc", "sid", "dsn", "mnemonic",
    "sig", "nonce", "refresh",
];

/// Last words that mark a name as a secret, as in `api_key`, `privateKey` or `recovery_codes`, unless the word before
/// is one of [`NOT_SECRET_BEFORE`].
const SECRET_LAST_WORDS: [&str; 4] = ["key", "keys", "code", "codes"];

/// Words before a last word of [`SECRET_LAST_WORDS`] that name something nobody keeps secret, such as `primary_key`
/// or `zip_code`.
const NOT_SECRET_BEFORE: [&str; 16] = [
    "primary",
    "foreign",
    "sort",
    "cache",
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
/// `X-Api-Key`, `api.key`, `api_key` and `apiKey` are the same name. It is a secret by a part, wherever it appears
/// (`passw`, `token`, `session`, `api_key`, …), by a whole word (`pin`, `otp`, `auth`, …), or by its last word
/// (`privateKey`, `recovery_codes`, but not `primary_key` or `zip_code`).
///
/// ```
/// use laravel_rust_support::is_secret_name;
///
/// assert!(is_secret_name("password_confirmation"));
/// assert!(is_secret_name("X-Api-Key"));
/// assert!(is_secret_name("oneTimeCode"));
/// assert!(is_secret_name("PHPSESSID"));
/// assert!(!is_secret_name("primary_key"));
/// assert!(!is_secret_name("pinned"));
/// ```
#[must_use]
pub fn is_secret_name(name: &str) -> bool {
    let joined = joined(name);
    if SECRET_PARTS.iter().any(|part| joined.contains(part)) {
        return true;
    }

    let words: Vec<String> = words(name).collect();
    if words.iter().any(|word| SECRET_WORDS.contains(&word.as_str())) {
        return true;
    }
    match words.as_slice() {
        [.., before, last] => {
            SECRET_LAST_WORDS.contains(&last.as_str()) && !NOT_SECRET_BEFORE.contains(&before.as_str())
        }
        [last] => SECRET_LAST_WORDS.contains(&last.as_str()),
        [] => false,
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
/// assert!(!secrets.is_secret("passwordReset"));
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SecretNames {
    also: Vec<String>,
    except: Vec<String>,
}

impl SecretNames {
    /// Parts of names that are secrets in this application besides the usual ones, such as `iban`: matched anywhere
    /// in a name, without regard to case and with `-` and `.` read as `_`. An empty part is left out, as it would
    /// match every name.
    #[must_use]
    pub fn also(mut self, parts: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.also.extend(
            parts
                .into_iter()
                .map(|part| joined(&part.into()))
                .filter(|part| !part.is_empty()),
        );
        self
    }

    /// Whole names that are no secret in this application although they look like one, such as `password_reset`
    /// for a yes or no. Compared word by word, as [`is_secret_name`] splits them, so `passwordReset` and
    /// `password-reset` are the same name. They win over the usual names and over [`also`](Self::also).
    #[must_use]
    pub fn except(mut self, names: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.except.extend(
            names
                .into_iter()
                .map(|name| words(&name.into()).collect::<Vec<_>>().join("_")),
        );
        self
    }

    /// Whether `name` holds a secret in this application.
    #[must_use]
    pub fn is_secret(&self, name: &str) -> bool {
        if self.except.contains(&words(name).collect::<Vec<_>>().join("_")) {
            return false;
        }

        let joined = joined(name);
        is_secret_name(name) || self.also.iter().any(|part| joined.contains(part.as_str()))
    }
}

/// A name in lower case, with `-` and `.` read as `_`, as the parts are matched in it.
fn joined(name: &str) -> String {
    name.to_lowercase().replace(['-', '.'], "_")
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
        "sessionid",
        "jsessionid",
        "PHPSESSID",
        "session_data",
        "private_key_pem",
        "private_key_path",
        "api_key_hash",
        "apikey_id",
        "x_api_key_header",
        "idempotency_key",
        "pass",
        "pw",
        "db_pass",
        "auth",
        "x-auth",
        "sig",
        "hmac",
        "x-hub-hmac-sha256",
        "nonce",
        "refresh",
        "code_verifier",
        "client_assertion",
        "SAMLAssertion",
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
        "zip_code",
        "postal_code",
        "countryCode",
        "status_code",
        "primary_key",
        "sortKey",
        "cache_key",
        "cache.key",
        "key_id",
        "monkey",
        "hotkey",
        "keywords",
        "spinner",
        "author",
        "oauth_client_id",
        "passed",
        "passenger",
        "signal",
        "state",
        "refreshed_at",
    ];

    #[test]
    fn every_secret_name_is_found() {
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
