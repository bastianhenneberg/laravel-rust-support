//! The names the four packages kept out before they shared this crate, each by its own rule as it was in its last
//! release: every name one of them kept out is still kept out, so a package that moves over shows no secret it hid.

use laravel_rust_support::is_secret_name;

/// laravel-rust-mcp-access 0.4.3, `src/audit.rs`.
fn mcp_access(name: &str) -> bool {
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
    if by_part_or_word(name) {
        return true;
    }
    match words(name).as_slice() {
        [.., before, last] => {
            last == "session"
                || (before == "session" && (last == "id" || last == "key"))
                || (LAST_WORDS.contains(&last.as_str()) && !NOT_SECRET_BEFORE.contains(&before.as_str()))
        }
        [last] => last == "session" || LAST_WORDS.contains(&last.as_str()),
        [] => false,
    }
}

/// laravel-rust-audit 0.3.2, `src/stored.rs`.
fn audit(name: &str) -> bool {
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
    if by_part_or_word(name) {
        return true;
    }
    match words(name).as_slice() {
        [.., before, last] => LAST_WORDS.contains(&last.as_str()) && !NOT_SECRET_BEFORE.contains(&before.as_str()),
        [last] => LAST_WORDS.contains(&last.as_str()),
        [] => false,
    }
}

/// laravel-rust-monitor 0.3.1, `src/masking.rs`, and laravel-rust-devtools 0.5.0, `src/collector.rs`: the same list,
/// matched anywhere in the name with `-` and `.` read as `_`.
fn monitor_and_devtools(name: &str) -> bool {
    const SECRETS: [&str; 12] = [
        "password",
        "passwd",
        "secret",
        "token",
        "authorization",
        "cookie",
        "session",
        "signature",
        "api_key",
        "apikey",
        "private_key",
        "credential",
    ];
    let name = name.to_ascii_lowercase().replace(['-', '.'], "_");
    SECRETS.iter().any(|secret| name.contains(secret))
}

const LAST_WORDS: [&str; 4] = ["key", "keys", "code", "codes"];

/// The parts and whole words mcp-access and audit shared.
fn by_part_or_word(name: &str) -> bool {
    const PARTS: [&str; 10] = [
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
    ];
    const WORDS: [&str; 13] = [
        "pwd", "apikey", "otp", "totp", "pin", "jwt", "salt", "ssn", "cvv", "cvc", "sid", "dsn", "mnemonic",
    ];
    let lower = name.to_lowercase();
    PARTS.iter().any(|part| lower.contains(part)) || words(name).iter().any(|word| WORDS.contains(&word.as_str()))
}

fn words(name: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut current = String::new();
    let mut previous_lower = false;
    for character in name.chars() {
        if (!character.is_alphanumeric() || (character.is_uppercase() && previous_lower)) && !current.is_empty() {
            words.push(std::mem::take(&mut current));
        }
        if character.is_alphanumeric() {
            current.extend(character.to_lowercase());
        }
        previous_lower = character.is_lowercase();
    }
    words.push(current);
    words.retain(|word| !word.is_empty());

    words
}

/// Names from logs, headers, cookies and forms, those that are secrets and those that only look like one.
const NAMES: &[&str] = &[
    "password",
    "sessionid",
    "session_data",
    "session_count",
    "session_state",
    "laravel_session",
    "PHPSESSID",
    "jsessionid",
    "x-session-id",
    "session.id",
    "user_session",
    "api_key_id",
    "api_key_hash",
    "api_key_prefix",
    "private_key_pem",
    "private_key_path",
    "x_api_key_header",
    "apikey_id",
    "privatekey",
    "private.key",
    "signature",
    "signature_required",
    "x-hub-signature-256",
    "db_password",
    "DATABASE_URL",
    "connection_string",
    "authorization",
    "proxy-authorization",
    "set-cookie",
    "cookie_consent",
    "token_count",
    "max_tokens",
    "csrf_token",
    "password_reset",
    "otp_enabled",
    "pin_code",
    "pinned",
    "spinner",
    "code",
    "qr_code",
    "http_code",
    "promo_code",
    "auth_code",
    "country_code",
    "key",
    "keys",
    "key_id",
    "primary_key",
    "monkey",
    "access_key",
    "access_key_id",
    "aws_secret_access_key",
    "secret_key_base",
    "encryption_key",
    "encrypted_at",
    "crypto_currency",
    "client_secret",
    "refresh_token",
    "id_token",
    "bearer",
    "basic",
    "nonce",
    "pass",
    "pw",
    "pwd",
    "passcode",
    "iban",
    "credit_card",
    "card_number",
    "cvc",
    "ssn",
    "x-csrf-token",
    "x-xsrf-token",
    "xsrf",
    "recovery_codes",
    "backup_codes",
    "mnemonic",
    "seed_phrase",
    "salt",
    "hash",
    "password_hash",
    "sid",
    "dsn",
    "sentry_dsn",
    "webhook_secret",
    "signing_key",
    "publicKey",
    "public_key",
    "ssh_key",
    "otp_code",
    "verification_code",
    "session_key",
    "sessionKey",
    "sessionToken",
    "remember_token",
    "x-amz-security-token",
    "api.key",
    "API_KEY",
    "new_password",
    "password_confirmation",
    "user.password_hash",
    "passwd",
    "passphrase",
    "clientSecret",
    "api-key",
    "x-api-key",
    "privateKey",
    "private-key",
    "otp",
    "oneTimeCode",
    "oneTimePin",
    "pin",
    "credentials",
    "Authorization",
    "jwt",
    "cvv",
    "session",
    "session_id",
    "name",
    "email",
    "user",
    "login",
    "keyboard",
    "country",
    "area",
    "route",
    "db.query.text",
    "zip_code",
    "postal_code",
    "countryCode",
    "status_code",
    "sortKey",
    "cache_key",
    "cache.key",
    "hotkey",
    "keywords",
    "idempotency_key",
    "session_lifetime",
    "sessionCount",
];

#[test]
fn every_name_a_package_kept_out_is_still_kept_out() {
    let shown: Vec<&str> = NAMES
        .iter()
        .copied()
        .filter(|name| (mcp_access(name) || audit(name) || monitor_and_devtools(name)) && !is_secret_name(name))
        .collect();

    assert!(shown.is_empty(), "no longer kept out: {shown:?}");
}
