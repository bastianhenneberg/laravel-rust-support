//! What the Laravel for Rust packages share, so that each piece is written, tested and fixed in one place.
//!
//! Early release: the API may still change before 1.0. Versions follow semver, so a change that breaks your code
//! comes with a new minor version (0.x) and a note in CHANGELOG.md. Report vulnerabilities privately as described in
//! [SECURITY.md].
//!
//! [SECURITY.md]: https://github.com/bastianhenneberg/laravel-rust-support/blob/main/SECURITY.md
//!
//! - [`Pages`] writes the frontend pages a package brings into an application's `resources/js`, and tells a test
//!   when the application's copy is no longer the package's.
//! - [`is_secret_name`] and [`SecretNames`] tell whether a field, header or parameter holds a secret, so that it
//!   stays out of logs and records.
//! - [`ClientKey`] is whom a rate limit counts: an IPv6 client by its /64.
//! - [`sha256_hex`] and [`same_hash`] store a random secret and compare it again.
//!
//! The crate doesn't depend on `laravel-rust`, so it fits every framework version the packages are on.

#![warn(missing_docs, missing_debug_implementations)]

mod client;
mod digest;
mod pages;
mod secrets;

pub use client::ClientKey;
pub use digest::{same_hash, sha256_hex};
pub use pages::{Action, Obstacle, Pages, Refusal, Written};
pub use secrets::{REMOVED, SecretNames, is_secret_name};
