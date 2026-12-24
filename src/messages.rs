//! The messages a package answers with, each with a name an application translates it under.

/// Declares each message of a package as a `pub const` and lists it in `MESSAGES` under its name.
///
/// A name is the prefix and the constant's name in lowercase: `api_tokens_` and `TOO_MANY_TOKENS` give
/// `api_tokens_too_many_tokens`. The prefix is the package's, so a name can't collide with another package's in the
/// application's translations.
///
/// ```
/// mod messages {
///     laravel_rust_support::messages! {
///         prefix = "api_tokens_";
///
///         /// The message of a `401`: the request carries no token, or one that doesn't work.
///         UNAUTHENTICATED = "Unauthenticated.";
///         /// The error under `name` when the holder already has as many working tokens as allowed.
///         TOO_MANY_TOKENS = "There are as many tokens as allowed. Revoke one first.";
///     }
/// }
///
/// assert_eq!(messages::UNAUTHENTICATED, "Unauthenticated.");
/// assert_eq!(
///     messages::MESSAGES,
///     [
///         ("api_tokens_unauthenticated", "Unauthenticated."),
///         ("api_tokens_too_many_tokens", "There are as many tokens as allowed. Revoke one first."),
///     ],
/// );
/// ```
///
/// Two messages with the same text would be translated as one, so they don't compile:
///
/// ```compile_fail
/// laravel_rust_support::messages! {
///     prefix = "oauth_";
///
///     SCOPES_REQUIRED = "Choose at least one permission.";
///     NOTHING_ALLOWED = "Choose at least one permission.";
/// }
/// ```
///
/// Nor does a prefix with a character a translation key can't take:
///
/// ```compile_fail
/// laravel_rust_support::messages! {
///     prefix = "api-tokens.";
///
///     UNAUTHENTICATED = "Unauthenticated.";
/// }
/// ```
///
/// For packages whose messages laravel-rust-localization before 0.9 translates by these names. A package on Laravel for
/// Rust 0.5 needs no names: it keeps its messages as plain constants, answers with `lang::get!`, and brings its
/// `lang/<locale>.json` with `app.translations`. The macro goes in a later version, when no package uses it any more.
#[macro_export]
macro_rules! messages {
    (prefix = $prefix:literal; $($(#[$doc:meta])* $constant:ident = $text:literal;)*) => {
        $($(#[$doc])* pub const $constant: &str = $text;)*

        #[doc = concat!(
            "Every message the package answers with, under its name: `", $prefix, "` and the constant's name in ",
            "lowercase.",
        )]
        ///
        /// The messages are English sentences. An application translates them by these names, not by their text,
        /// such as by handing this list to its translations, so a new message in an update is never missed and a
        /// reworded one keeps its translation.
        pub const MESSAGES: &[(&str, &str)] = &[$(($crate::__message_name!($prefix, $constant), $constant)),*];

        const _: () = assert!(
            $crate::__private::all_different(&[$($text),*]),
            "two messages have the same text",
        );
    };
}

/// The name of one message: the prefix and the constant's name in lowercase, as a `&'static str`.
#[doc(hidden)]
#[macro_export]
macro_rules! __message_name {
    ($prefix:literal, $constant:ident) => {{
        const PREFIX: &str = $prefix;
        const CONSTANT: &str = stringify!($constant);
        const NAME: [u8; PREFIX.len() + CONSTANT.len()] = $crate::__private::message_name(PREFIX, CONSTANT);
        match ::core::str::from_utf8(&NAME) {
            Ok(name) => name,
            Err(_) => panic!("a message's name is ASCII"),
        }
    }};
}

/// What the macros need at compile time. Not part of the crate's API: it may change in any version.
#[doc(hidden)]
pub mod __private {
    /// `prefix` and `constant` in lowercase, as bytes. Anything but ASCII letters, digits and `_` stops the build.
    #[must_use]
    pub const fn message_name<const LENGTH: usize>(prefix: &str, constant: &str) -> [u8; LENGTH] {
        let mut name = [0; LENGTH];
        let mut at = 0;
        while at < prefix.len() {
            name[at] = name_byte(prefix.as_bytes()[at]);
            at += 1;
        }
        let mut from = 0;
        while from < constant.len() {
            name[at + from] = name_byte(constant.as_bytes()[from]);
            from += 1;
        }
        name
    }

    const fn name_byte(byte: u8) -> u8 {
        assert!(
            byte.is_ascii_alphanumeric() || byte == b'_',
            "a message's name holds only ASCII letters, digits and `_`",
        );
        byte.to_ascii_lowercase()
    }

    /// Whether no two of `texts` are the same.
    #[must_use]
    pub const fn all_different(texts: &[&str]) -> bool {
        let mut one = 0;
        while one < texts.len() {
            let mut other = one + 1;
            while other < texts.len() {
                if same(texts[one].as_bytes(), texts[other].as_bytes()) {
                    return false;
                }
                other += 1;
            }
            one += 1;
        }
        true
    }

    const fn same(one: &[u8], other: &[u8]) -> bool {
        if one.len() != other.len() {
            return false;
        }
        let mut at = 0;
        while at < one.len() {
            if one[at] != other[at] {
                return false;
            }
            at += 1;
        }
        true
    }
}
