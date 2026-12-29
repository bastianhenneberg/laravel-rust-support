//! Shared code of one author's community packages for Laravel for Rust, so that each piece is written, tested and
//! fixed in one place.
//!
//! This is a community package. It is not made, maintained or endorsed by Laravel. An application rarely needs it
//! itself: this author's other `laravel-rust-*` packages bring it along.
//!
//! Early and moving with Laravel for Rust (0.x). A minor version can break your code; every break is listed in the
//! [CHANGELOG] with the steps to upgrade. Security fixes go to the latest minor version: report a vulnerability
//! privately as described in [SECURITY.md].
//!
//! [CHANGELOG]: https://github.com/bastianhenneberg/laravel-rust-support/blob/main/CHANGELOG.md
//! [SECURITY.md]: https://github.com/bastianhenneberg/laravel-rust-support/blob/main/SECURITY.md
//!
//! - [`Pages`] writes the frontend pages a package brings into an application's `resources/js`, and tells a test
//!   when the application's copy is no longer the package's.
//! - [`is_secret_name`] and [`SecretNames`] tell whether a field, header or parameter holds a secret, so that it
//!   stays out of logs and records.
//! - [`random_token`] draws a random secret, [`PlainSecret`] holds it until its client has it, and [`sha256_hex`]
//!   and [`same_hash`] store it and compare it again.
//! - [`MenuItem`] is a package's page for the application's menu.
//! - [`Text`], which only [`text!`] makes, is an English text that is the key of its translation, such as a
//!   permission's label: a key by name doesn't compile.
//! - [`TrustedHosts`] is the hosts an application trusts besides its own, and the issuer it is under each of them;
//!   [`bare_host`] writes a host as two are compared.
//! - [`seconds_to_wait`] is the wait over a rate limit in whole seconds, as `Retry-After` gives it.
//! - [`is_transaction_conflict`] tells a database error that running the transaction again may get past.
//!
//! The crate doesn't depend on `laravel-rust`, so it fits every framework version the packages are on. The sections
//! below show each piece in detail.
//!
#![doc = include_str!("../docs/guide.md")]
#![warn(missing_docs, missing_debug_implementations)]

mod conflict;
mod digest;
mod host;
mod menu;
mod pages;
mod secrets;
mod text;
mod token;
mod wait;

// The README's example runs as a doctest of its own; both READMEs show the same code, checked by tests/readme.rs.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;

pub use conflict::is_transaction_conflict;
pub use digest::{same_hash, sha256_hex};
pub use host::{TrustedHosts, bare_host};
pub use menu::MenuItem;
pub use pages::{Action, Obstacle, Pages, Refusal, Written};
pub use secrets::{REMOVED, SecretNames, is_secret_name};
pub use text::Text;
pub use token::{NoRandomness, PlainSecret, random_token};
pub use wait::seconds_to_wait;
