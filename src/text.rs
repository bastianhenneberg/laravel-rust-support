//! An English text that is the key of its translation, spelled where it is written.

use serde::Serialize;

/// An English text that is the key of its translation, such as the label of a permission: `text!("Manage roles")`.
///
/// Only [`text!`](crate::text!) makes one, so a test of the application finds each text where it is spelled, however
/// many functions hand it on from there, and a package that takes a `Text` can't be given a key or a string from
/// elsewhere. The application translates it with `lang::get!(text.english())`, or a page gets it as the plain string
/// it serializes to.
///
/// ```
/// use laravel_rust_support::{Text, text};
///
/// const ROLES: Text = text!("Manage roles");
///
/// assert_eq!(ROLES.english(), "Manage roles");
/// ```
///
/// A plain string is no `Text`:
///
/// ```compile_fail
/// use laravel_rust_support::Text;
///
/// const ROLES: Text = "Manage roles";
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(transparent)]
pub struct Text(&'static str);

impl Text {
    /// What [`text!`](crate::text!) expands to; call the macro instead.
    ///
    /// # Panics
    ///
    /// When `english` has the form of a key by name, such as `permissions.roles.manage`; in a `const`, as the macro
    /// puts it, that stops the build.
    #[doc(hidden)]
    #[must_use]
    pub const fn spelled(english: &'static str) -> Self {
        assert!(
            !is_dotted_key(english),
            "a text is spelled in English, not named by a key"
        );

        Self(english)
    }

    /// The text as it is spelled, which is also the key of its translation.
    #[must_use]
    pub const fn english(self) -> &'static str {
        self.0
    }
}

/// Spells a [`Text`] in English: `text!("Manage roles")`. It works in a `const`.
///
/// A key by name, words of lowercase letters, digits, `_` and `-` with dots between them, with a package's namespace or
/// without, doesn't compile:
///
/// ```compile_fail
/// use laravel_rust_support::{Text, text};
///
/// const ROLES: Text = text!("permissions.roles.manage");
/// ```
///
/// Nor does anything but a string literal:
///
/// ```compile_fail
/// use laravel_rust_support::text;
///
/// let label = String::from("Manage roles");
/// let text = text!(label);
/// ```
#[macro_export]
macro_rules! text {
    ($english:literal) => {{
        // A named constant: `cargo check` evaluates its assertion, which it leaves to the build in a `const { ... }`.
        const TEXT: $crate::Text = $crate::Text::spelled($english);
        TEXT
    }};
}

/// Whether `text` has the form of a key by name, such as `permissions.roles.manage` or a package's
/// `mcp-access::tokens.write`: words of lowercase letters, digits, `_` and `-` with dots between them, after a
/// namespace and `::` if any, and spaces at either end. Capitals don't make a key, so that `Node.js` stays a text.
const fn is_dotted_key(text: &str) -> bool {
    let bytes = text.as_bytes();
    let (mut at, mut end) = (0, bytes.len());
    while at < end && bytes[at] == b' ' {
        at += 1;
    }
    while end > at && bytes[end - 1] == b' ' {
        end -= 1;
    }
    let mut has_dot = false;
    while at < end {
        match bytes[at] {
            b'.' => has_dot = true,
            b':' if at + 1 < end && bytes[at + 1] == b':' => at += 1,
            b'a'..=b'z' | b'0'..=b'9' | b'_' | b'-' => {}
            _ => return false,
        }
        at += 1;
    }

    has_dot
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_by_name_is_told_from_a_text() {
        for key in [
            "permissions.roles.manage",
            "mcp-access.tokens.write",
            "a.b_2",
            ".",
            "mcp-access::tokens.write",
            " permissions.roles.manage ",
        ] {
            assert!(is_dotted_key(key), "{key}");
        }
        for text in [
            "Manage roles",
            "hidden account",
            "Theme saved.",
            "e.g. notes",
            "Version 0.2",
            "Use MCP",
            "Node.js",
            "ASP.NET",
            "Time: 10.30",
            "Note:",
            "a::b",
            "email",
            "  ",
            "",
        ] {
            assert!(!is_dotted_key(text), "{text}");
        }
    }

    #[test]
    fn a_text_is_its_english_on_a_page() {
        let text = crate::text!("Manage roles");

        assert_eq!(text.english(), "Manage roles");
        assert_eq!(serde_json::to_string(&text).ok().as_deref(), Some(r#""Manage roles""#));
    }

    #[test]
    #[should_panic(expected = "a text is spelled in English, not named by a key")]
    fn a_key_made_at_run_time_is_refused() {
        let _ = Text::spelled("permissions.roles.manage");
    }
}
