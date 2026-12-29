# The Laravel idea, the Rust way

- **Publishing a package's files** is `vendor:publish` in Laravel. Here the package's command writes its pages, replaces
  only files that carry its own first line, never writes through a symbolic link, and replaces each file in one step. A
  test of the application calls `assert_current`, so after `cargo update` the suite is red until the pages are written
  again, instead of drifting silently.
- **Keeping secrets out of logs and records** is configured per tool in Laravel (`$dontFlash` for flashed input,
  Telescope's `hideRequestParameters`). Here it is one tested function the packages share, and an application adds or
  takes out names with a value, `SecretNames`.
- **Stored tokens** are `Str::random(40)` and `hash('sha256', $token)` in Sanctum. Here drawing one is an error the
  request can answer, not a panic (the `laravel` crate exports only the panicking `str::random`), and the plain token
  can't reach a log line by accident.
- **A label to translate** is any string handed to `__()` in Laravel, and a key left over from before reads as a text.
  Here a package that shows a label takes a `Text`, which only `text!("…")` makes: a key by name doesn't compile, and a
  test of the application finds every text where it is spelled.

# Requirements

- Rust 1.99 or newer.

# Install

The packages bring it along. A package of your own adds it with:

```sh
cargo add laravel-rust-support
```

# A package's pages

A package keeps its pages in its own `resources/js`, in two folders named after the crate without `laravel-rust-`:
`pages/vendor/<name>` for the pages Inertia renders and `vendor/<name>` for what they share. The application gets the
same paths.

This crate stands in for a package here, with the two such files it brings for this example.

```rust
use std::path::Path;

use laravel_rust_support::Pages;

/// Every file the package writes, by its path below `resources/js`.
const PAGES: Pages = laravel_rust_support::pages!["pages/vendor/support/Example.tsx", "vendor/support/frame.tsx"];

/// What the package's command does: writes the pages, or says why not.
fn write(resources_js: &Path) -> u8 {
    match PAGES.write(resources_js) {
        Ok(written) => {
            println!("{written}");
            0
        }
        Err(refusal) => {
            eprintln!("{refusal}");
            1
        }
    }
}

/// Fails the application's test when its copy of the pages isn't this version's.
pub fn assert_ui_current(resources_js: impl AsRef<Path>) {
    PAGES.assert_current(resources_js.as_ref());
}

let application = tempfile::tempdir()?;
let resources_js = application.path().join("resources/js");
assert_eq!(write(&resources_js), 1, "the shadcn/ui components are missing");

std::fs::create_dir_all(resources_js.join("components/ui"))?;
for component in PAGES.shadcn_components() {
    std::fs::write(resources_js.join(format!("components/ui/{component}.tsx")), "export {};")?;
}
assert_eq!(write(&resources_js), 0);
assert_ui_current(&resources_js);
# Ok::<(), std::io::Error>(())
```

In a package, `write` is the body of its command, `#[command("api-tokens:ui")]` with `laravel-rust`: it writes into
`app.resource_path("js")`, prints with `console.success` and `console.error`, and returns `Ok(0)` or `Ok(1)`.

`pages!` reads each file when the package compiles, and takes the crate's name and version from Cargo. Every file the
application gets begins with a line that names the package and its version; the command replaces and removes only files
with that line. A path outside the package's two folders, `pages/vendor/<name>/` and `vendor/<name>/`, or one with `..`,
doesn't compile.

It writes nothing, and says what to do, while

- a shadcn/ui component the pages import (`'@/components/ui/<name>'`) is missing from `resources/js/components/ui`,
- a file of the application's own lies where a page goes, or a folder where a file goes, or a file where a folder goes,
- a symbolic link is on the way, which could lead the writing elsewhere,
- the temporary file of a page (`<file>.<name>-tmp`) is left from an interrupted run.

`Display` says each refusal in English. A package that speaks other languages writes its own sentences from what the
refusal holds: the missing components, each path in the way with an `Obstacle`, and for a file that can't be read or
written, the `Action` and the system's error.

A package's own test keeps its list complete, with this in a `#[test]`:

```rust
# const PAGES: laravel_rust_support::Pages =
#     laravel_rust_support::pages!["pages/vendor/support/Example.tsx", "vendor/support/frame.tsx"];
let own = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("resources/js");

assert_eq!(PAGES.unlisted(&own)?, Vec::<String>::new());
# Ok::<(), std::io::Error>(())
```

# Secret names

```rust
use laravel_rust_support::{SecretNames, is_secret_name};

assert!(is_secret_name("password_confirmation"));
assert!(is_secret_name("X-Api-Key"));
assert!(!is_secret_name("primary_key"));

let secrets = SecretNames::default().also(["iban"]).except(["password_reset"]);
assert!(secrets.is_secret("customer_iban"));
assert!(!secrets.is_secret("password_reset"));
```

A name is split into words at anything but letters and digits and where a capital follows a small letter, so
`X-Api-Key`, `api.key`, `api_key` and `apiKey` are the same name. It holds a secret

- by a part, anywhere in it, with `-` and `.` read as `_`: `passw`, `passphrase`, `secret`, `token`, `crypt`,
  `credential`, `authorization`, `bearer`, `cookie`, `certificate`, `signature`, `session`, `sessid`, `api_key`,
  `apikey`, `private_key`, `code_verifier`, `assertion`, `hmac` (so `session_count` and `PHPSESSID` are kept out, too);
- by a whole word: `pwd`, `pw`, `pass`, `auth`, `otp`, `totp`, `pin`, `jwt`, `salt`, `ssn`, `cvv`, `cvc`, `sid`, `dsn`,
  `mnemonic`, `sig`, `nonce`, `refresh` (so `pinned`, `author` and `passed` stay readable);
- by its last word `key`, `keys`, `code` or `codes` (`api_key`, `recovery_codes`), unless the word before names
  something nobody keeps secret (`primary_key`, `zip_code`, `cache_key`, …).

The names follow Rails' `filter_parameters` and the [OWASP Logging Cheat
Sheet](https://cheatsheetseries.owasp.org/cheatsheets/Logging_Cheat_Sheet.html)'s data to exclude (OWASP ASVS 4.0.3
V7.1.1), with the secret parameters of OAuth ([RFC 7636](https://www.rfc-editor.org/rfc/rfc7636) `code_verifier`, [RFC
7523](https://www.rfc-editor.org/rfc/rfc7523) `client_assertion`). OAuth's `state` is left readable: it guards one
redirect, and `state` is a common column whose changes an audit log should show; an application that wants it out adds
it with `also`. `REMOVED`, `[removed]`, is what a secret's value becomes where a package keeps a record of it.

`also` adds parts of names that are secrets in one application, such as `iban`. `except` takes out whole names that only
look like a secret, such as a yes or no called `password_reset`, compared word by word, so `passwordReset` is the same
name; it wins over everything else.

# Random secrets

```rust
use laravel_rust_support::{PlainSecret, random_token, same_hash, sha256_hex};

let plain = PlainSecret::from(format!("tok_{}", random_token(43)?));
let stored = sha256_hex(plain.expose());

assert!(same_hash(&stored, &sha256_hex(plain.expose())));
assert_eq!(format!("{plain:?}"), "PlainSecret([removed])");
# Ok::<(), laravel_rust_support::NoRandomness>(())
```

`random_token` draws letters and digits from the operating system, about 5.95 bits each, so 43 of them are about 256
bits. Where the system has no randomness to give, it returns `NoRandomness` for the request to answer with an error,
where the framework's `str::random`, the one the `laravel` crate exports, panics.

`PlainSecret` holds a secret until its client has it: only `expose` shows it, its debug output is
`PlainSecret([removed])`, and it has neither `Display` nor `Serialize`.

A fast hash is enough for a secret with at least 112 random bits ([NIST SP 800-63B
§5.1.2.2](https://pages.nist.gov/800-63-3/sp800-63b.html#sec5)), such as one from `random_token`. Never use it for a
password: that needs the framework's slow hash.

# Menu items

```rust
use laravel_rust_support::MenuItem;

let item = MenuItem::new("api-tokens.title", "/api-tokens", "api-tokens");
assert_eq!(item.label, "api-tokens.title");
```

A package's `menu()` gives its pages as `MenuItem`s: the key of the name in the package's wording, the address where the
application mounted its routes, and the flag that has to be on. The application decides where they show up. A package
re-exports the type, `pub use laravel_rust_support::MenuItem;`, so the application doesn't need this crate.

# Texts

```rust
use laravel_rust_support::{Text, text};

const ROLES: Text = text!("Manage roles");
assert_eq!(ROLES.english(), "Manage roles");
```

A `Text` is an English text that is the key of its translation, as Laravel for Rust translates: the label of a
permission, a token's ability or a tenant's setting. Only `text!` makes one, from a string literal, also in a `const`.
A key by name, words of lowercase letters, digits, `_` and `-` with dots between them such as
`permissions.roles.manage`, with a package's namespace such as `mcp-access::tokens.write` or without, stops the build.
Capitals don't make a key, so `Node.js` stays a text. A package that takes a label takes a `Text` and re-exports it with
the macro, `pub use laravel_rust_support::{Text, text};`, so the application doesn't need this crate.

The crate doesn't depend on Laravel for Rust, so a `Text` doesn't translate itself: `lang::get!(text.english())` says it
in the request's language. On a page it is the plain string it serializes to.

# Trusted hosts and issuers

```rust
use laravel_rust_support::{TrustedHosts, bare_host};

let hosts = TrustedHosts::new(["shop.example.com", "*.tenants.example.com"]);

assert!(hosts.trusts("a.tenants.example.com:8443"));
assert_eq!(
    hosts.issuer("https://app.example.com", "https://Shop.Example.com:443/"),
    "https://shop.example.com",
);
assert_eq!(
    hosts.issuer("https://app.example.com", "https://elsewhere.example/"),
    "https://app.example.com",
);
assert_eq!(bare_host("Shop.Example.com.:8443"), "shop.example.com");
```

A request names its host itself, so a package may believe it only once the application has said the host is its own. The
list is written as for the framework's `trust_hosts`: a name, `*.` and a name for its subdomains, or `*`. Name `*` only
when something before the application turns every other host away.

`issuer` is the identifier of an authorization server ([RFC 8414 §2](https://www.rfc-editor.org/rfc/rfc8414#section-2))
for the URL a request came to: `APP_URL` without a trailing slash, or the trusted host the request names, always written
the same way. The OAuth server and the MCP endpoint both take it from here, so the resource a token is bound to is the
one the endpoint accepts. A host is read as browsers read it ([WHATWG URL](https://url.spec.whatwg.org/#host-parsing)):
in lower case, in Punycode, an IPv6 address in its shortest form.

# Waiting for a rate limit

```rust
use std::time::Duration;

use laravel_rust_support::seconds_to_wait;

assert_eq!(seconds_to_wait(Duration::from_millis(1_001)), 2);
```

`seconds_to_wait` rounds up and says at least one, as `Retry-After` does ([RFC 9110
§10.2.3](https://www.rfc-editor.org/rfc/rfc9110#section-10.2.3) takes whole seconds), so a message and its header name
the same wait and neither invites a try that is still refused.

# Conflicts between transactions

```rust
use laravel_rust_support::is_transaction_conflict;

assert!(is_transaction_conflict(Some("40001"), None));
assert!(is_transaction_conflict(Some("40001"), Some(1213)));
assert!(!is_transaction_conflict(Some("23505"), None));
```

Two transactions that change the same rows at the same moment can end with the database giving up one of them. Nothing
of that one is stored, so it can run again as a whole. `is_transaction_conflict` tells these errors from all others, by
the codes the databases document:

- PostgreSQL's SQLSTATE `40P01` and `40001` ([error codes](https://www.postgresql.org/docs/current/errcodes-appendix.html));
- the error numbers 1020, 1205 and 1213 of [MySQL](https://dev.mysql.com/doc/mysql-errors/8.4/en/server-error-reference.html)
  and [MariaDB](https://mariadb.com/docs/server/reference/error-codes/mariadb-error-code-reference);
- SQLite's `SQLITE_BUSY` and `SQLITE_LOCKED` with their [extended codes](https://www.sqlite.org/rescode.html).

They are the ones the framework's `db::transaction_with_attempts` runs a transaction again for. A package needs its own
question only where it has to know that the attempts ran out. The crate doesn't depend on Laravel for Rust, so it takes
the codes instead of the error: the `code` and `mysql_errno` of a `db::ServerError`.

# Limitations

- `Pages` writes through `std::fs` and relies on `rename` replacing a file in one step, as it does on Linux, macOS and
  Windows on one file system. Its tests run on Linux.
- Secret names are English. A field named in another language, such as `passwort`, is found only through `also`.

