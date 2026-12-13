//! A package's page for the application's menu.

use serde::Serialize;

/// A page of a package an application may list in its menu, as data: where it shows up is the application's decision.
///
/// The fields are for reading; a package makes one with [`MenuItem::new`], so a field added later breaks no
/// package.
///
/// ```
/// use laravel_rust_support::MenuItem;
///
/// let item = MenuItem::new("api-tokens.title", "/api-tokens", "api-tokens");
///
/// assert_eq!(item.href, "/api-tokens");
/// assert_eq!(
///     serde_json::to_string(&item)?,
///     r#"{"label":"api-tokens.title","href":"/api-tokens","flag":"api-tokens"}"#,
/// );
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[non_exhaustive]
pub struct MenuItem {
    /// The key of its name in the package's wording, such as `api-tokens.title`.
    pub label: &'static str,
    /// Where it is, as the application mounted the package's routes.
    pub href: String,
    /// The flag that has to be on for the page to answer.
    pub flag: &'static str,
}

impl MenuItem {
    /// A page named by the key `label`, at `href`, that answers while the flag `flag` is on.
    #[must_use]
    pub fn new(label: &'static str, href: impl Into<String>, flag: &'static str) -> Self {
        Self {
            label,
            href: href.into(),
            flag,
        }
    }
}
