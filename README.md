# Laravel Rust Support

The small pieces one author's community packages for [Laravel for Rust](https://github.com/laravel/rust-framework)
share: writing a package's pages, detecting sensitive field names, random secrets, menu items, texts and trusted hosts.

This is a community package. It is not made, maintained or endorsed by Laravel.

[![crates.io](https://img.shields.io/crates/v/laravel-rust-support.svg)](https://crates.io/crates/laravel-rust-support)
[![docs.rs](https://img.shields.io/docsrs/laravel-rust-support)](https://docs.rs/laravel-rust-support)
[![CI](https://github.com/bastianhenneberg/laravel-rust-support/actions/workflows/ci.yml/badge.svg)](https://github.com/bastianhenneberg/laravel-rust-support/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/crates/l/laravel-rust-support.svg)](LICENSE)

[Deutsch](README.de.md)

**An application rarely needs this crate itself.** It is the shared code of this author's other `laravel-rust-*`
packages, which bring it along, and is published so that each piece is written, tested and fixed in one place. It has no
service provider, no routes and no dependency on `laravel-rust`.

- **`Pages`** writes the frontend pages a package brings into an application's `resources/js`, and fails a test when
  the application's copy is out of date.
- **`is_secret_name`, `SecretNames`** tell whether a field, header or parameter holds a secret, so its value stays out
  of logs and records.
- **`random_token`, `PlainSecret`, `sha256_hex`, `same_hash`** draw a random secret, returning an error if the
  operating system's randomness is unavailable, keep it out of debug output, and store and compare it.
- **`MenuItem`** is a package's page for the application's menu.
- **`Text`, `text!`** are an English text that is the key of its translation, such as a permission's label; a key by
  name doesn't compile.
- **`TrustedHosts`, `bare_host`** are the hosts an application trusts besides its own, and the issuer it is under each.
- **`seconds_to_wait`** is the wait over a rate limit in whole seconds, as `Retry-After` gives it.
- **`is_transaction_conflict`** tells a database error that running the transaction again may get past, such as a
  deadlock.

## Quick start

Rust 1.99. The crate doesn't depend on Laravel for Rust.

```sh
cargo add laravel-rust-support
```

```rust
use laravel_rust_support::{SecretNames, is_secret_name};

assert!(is_secret_name("password_confirmation"));
assert!(is_secret_name("X-Api-Key"));
assert!(!is_secret_name("primary_key"));

let secrets = SecretNames::default().also(["iban"]).except(["password_reset"]);
assert!(secrets.is_secret("customer_iban"));
assert!(!secrets.is_secret("password_reset"));
```

The [documentation on docs.rs](https://docs.rs/laravel-rust-support) shows each piece, with the rules behind the
secret names.

## Status

Early and moving with Laravel for Rust (0.x). A minor version can break your code; every break is listed in the
[CHANGELOG](CHANGELOG.md) with the steps to upgrade. Security fixes go to the latest minor version: report a
vulnerability privately as described in [SECURITY.md](SECURITY.md).

## License

MIT, see [LICENSE](LICENSE).
