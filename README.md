# Laravel Rust Support

The small pieces the [Laravel for Rust](https://laravel.com/rust/docs) packages of this family share, written, tested and fixed in one place instead of once in every package:

| Piece | What it does | Used by |
| --- | --- | --- |
| `Pages` | Writes the frontend pages a package brings into an application's `resources/js`, and fails a test when the application's copy is no longer the package's. | every package with pages and a `<name>:ui` command |
| `is_secret_name`, `SecretNames` | Tells whether a field, header or parameter holds a secret, so its value stays out of logs and records. | audit, MCP log, monitor, developer tools |
| `ClientKey` | Whom a rate limit counts: an IPv4 address as it is, an IPv6 address by its /64. | sign-in, API tokens, OAuth |
| `sha256_hex`, `same_hash` | How a random secret, such as an API token, is stored and compared again. | API tokens, OAuth, sign-in |

This is a community package. It is not made, maintained or endorsed by Laravel. Deutsch: [README.de.md](https://github.com/bastianhenneberg/laravel-rust-support/blob/main/README.de.md).

**Early release.** This crate is young, and its API may still change before 1.0. Versions follow semver: a change that breaks your code comes with a new minor version (0.x) and a note in CHANGELOG.md. Report vulnerabilities privately as described in [SECURITY.md](https://github.com/bastianhenneberg/laravel-rust-support/blob/main/SECURITY.md).

An application rarely needs this crate itself: it comes with the packages. It has no service provider, no switch and no routes, and it doesn't depend on `laravel-rust`, so it fits every framework version the packages are on.

## The Laravel idea, the Rust way

- **Publishing a package's files** is `vendor:publish` in Laravel. Here the package's command writes its pages, replaces only files that carry its own first line, never writes through a symbolic link, and replaces each file in one step. A test of the application calls `assert_current`, so after `cargo update` the suite is red until the pages are written again, instead of drifting silently.
- **Keeping secrets out of logs** is a configuration array in Laravel (`$dontFlash`, Telescope's `hideRequestParameters`). Here it is one tested function the packages share, and an application adds or takes out names with a value, `SecretNames`.
- **Rate limits** count `$request->ip()` in Laravel. Here a `ClientKey` counts an IPv6 client by its /64, the least one subscriber holds, so changing addresses inside it buys no new attempts.
- **Stored tokens** are `hash('sha256', $token)` in Sanctum. Here that is one function, with a comparison that takes the same time however much of a guess was right.

## Requirements

- Rust 1.99 or newer.

## Install

The packages bring it along. A package of your own adds it with:

```sh
cargo add laravel-rust-support
```

## A package's pages

A package keeps its pages in its own `resources/js`, in two folders named after the crate without `laravel-rust-`: `pages/vendor/<name>` for the pages Inertia renders and `vendor/<name>` for what they share. The application gets the same paths.

```rust,ignore
use laravel::config::{Section, app::App};
use laravel::console::{Console, command};
use laravel_rust_support::Pages;

/// Every file the package writes, by its path below `resources/js`.
const PAGES: Pages = laravel_rust_support::pages![
    "pages/vendor/api-tokens/tokens/Index.tsx",
    "vendor/api-tokens/i18n.ts",
    "vendor/api-tokens/ui.tsx",
];

/// Write the package's pages into `resources/js`, replacing what an earlier version wrote there.
#[command("api-tokens:ui")]
pub async fn write(app: Section<App>, console: &mut Console) -> laravel::Result<u8> {
    match PAGES.write(&app.resource_path("js")) {
        Ok(written) => {
            console.success(written.to_string());
            Ok(0)
        }
        Err(refusal) => {
            console.error(refusal.to_string());
            Ok(1)
        }
    }
}

/// Fails the application's test when its copy of the pages isn't this version's.
pub fn assert_ui_current(resources_js: impl AsRef<std::path::Path>) {
    PAGES.assert_current(resources_js.as_ref());
}
```

`pages!` reads each file when the package compiles, and takes the crate's name and version from Cargo. Every file the application gets begins with a line that names the package and its version; the command replaces and removes only files with that line. A path outside the package's two folders, `pages/vendor/<name>/` and `vendor/<name>/`, or one with `..`, doesn't compile.

It writes nothing, and says what to do, while

- a shadcn/ui component the pages import (`'@/components/ui/<name>'`) is missing from `resources/js/components/ui`,
- a file of the application's own lies where a page goes, or a folder where a file goes, or a file where a folder goes,
- a symbolic link is on the way, which could lead the writing elsewhere,
- the temporary file of a page (`<file>.<name>-tmp`) is left from an interrupted run.

`Display` says each refusal in English. A package that speaks other languages writes its own sentences from what the refusal holds: the missing components, each path in the way with an `Obstacle`, and for a file that can't be read or written, the `Action` and the system's error.

A package's own test keeps its list complete:

```rust,ignore
#[test]
fn the_list_names_every_file_of_the_package_folders() -> std::io::Result<()> {
    let own = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("resources/js");

    assert_eq!(PAGES.unlisted(&own)?, Vec::<String>::new());
    Ok(())
}
```

## Secret names

```rust
use laravel_rust_support::{SecretNames, is_secret_name};

assert!(is_secret_name("password_confirmation"));
assert!(is_secret_name("X-Api-Key"));
assert!(!is_secret_name("primary_key"));

let secrets = SecretNames::default().also(["iban"]).except(["password_reset"]);
assert!(secrets.is_secret("customer_iban"));
assert!(!secrets.is_secret("password_reset"));
```

A name is split into words at anything but letters and digits and where a capital follows a small letter, so `X-Api-Key`, `api.key`, `api_key` and `apiKey` are the same name. It holds a secret

- by a part, anywhere in it, with `-` and `.` read as `_`: `passw`, `passphrase`, `secret`, `token`, `crypt`, `credential`, `authorization`, `bearer`, `cookie`, `certificate`, `signature`, `session`, `sessid`, `api_key`, `apikey`, `private_key` (so `session_count` and `PHPSESSID` are kept out, too);
- by a whole word: `pwd`, `otp`, `totp`, `pin`, `jwt`, `salt`, `ssn`, `cvv`, `cvc`, `sid`, `dsn`, `mnemonic` (so `pinned` stays readable);
- by its last word `key`, `keys`, `code` or `codes` (`api_key`, `recovery_codes`), unless the word before names something nobody keeps secret (`primary_key`, `zip_code`, `cache_key`, …).

These are the four lists the audit log, the MCP log, the monitor and the developer tools kept before, taken together: a name one of them kept out stays out with each of them, and a test holds the list to that.

The names follow Rails' `filter_parameters` and the [OWASP Logging Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/Logging_Cheat_Sheet.html)'s data to exclude (OWASP ASVS 4.0.3 V7.1.1). `REMOVED`, `[removed]`, is what a secret's value becomes where a package keeps a record of it.

`also` adds parts of names that are secrets in one application, such as `iban`. `except` takes out whole names that only look like a secret, such as a yes or no called `password_reset`, compared word by word, so `passwordReset` is the same name; it wins over everything else.

## Throttle keys

```rust
use std::net::IpAddr;
use laravel_rust_support::ClientKey;

let ip: IpAddr = "2001:db8:1:2:aaaa::1".parse().unwrap();
assert_eq!(format!("login:{}", ClientKey::from(ip)), "login:2001:db8:1:2::/64");
```

Pass the address the framework trusts, `request.ip()`, which already looks through the application's proxies. An IPv4 address written as IPv6 (`::ffff:203.0.113.5`) counts as the IPv4 address. The /64 follows [RFC 4291 §2.5.1](https://www.rfc-editor.org/rfc/rfc4291#section-2.5.1) and [RFC 6177](https://www.rfc-editor.org/rfc/rfc6177).

## Stored secrets

```rust
use laravel_rust_support::{same_hash, sha256_hex};

let stored = sha256_hex("tok_7Hq…");
assert!(same_hash(&stored, &sha256_hex("tok_7Hq…")));
```

A fast hash is enough for a secret with at least 112 random bits ([NIST SP 800-63B §5.1.2.2](https://pages.nist.gov/800-63-3/sp800-63b.html#sec5)), such as a token the package made with the framework's `str::random`. Never use it for a password: that needs the framework's slow hash.

## Limitations

- `Pages` writes through `std::fs` and relies on `rename` replacing a file in one step, as it does on Linux, macOS and Windows on one file system. Its tests run on Linux.
- Secret names are English. A field named in another language, such as `passwort`, is found only through `also`.

## Developing

`cargo test`. The two files in `resources/js` stand in for a package's pages in the tests; the published crate leaves them out. `scripts/rust-like-ci.sh` runs CI's Rust job locally with the Rust CI pins, `scripts/deny-like-ci.sh` its dependency check.

## License

MIT, see [LICENSE](LICENSE).
