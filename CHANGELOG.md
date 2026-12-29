# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project follows
[Semantic Versioning](https://semver.org/).

## 0.3.1 – 2026-12-29

### Added

- `is_transaction_conflict`: whether a database error means that the transaction ran into another one at the same
  moment, so that it may run again, by the codes of PostgreSQL, MySQL, MariaDB and SQLite. Three packages had a copy.

## 0.3.0 – 2026-12-27

### Added

- `TrustedHosts`: the hosts an application trusts besides its own, written as for the framework's `trust_hosts`, and
  with `issuer` the issuer the application is under each of them. The OAuth server and the MCP endpoint had a copy each,
  and have to agree on it for a token to work. Where the copies differed, the OAuth server's way of reading a URL
  stays: a host is read as browsers read it.
- `bare_host`: a host as two are compared, in lower case, without a port, brackets or the dot that may end it.
- `seconds_to_wait`: the wait over a rate limit in whole seconds, rounded up and at least one, as the framework's
  `Retry-After` gives it. Four packages had a copy of their own.

### Removed

- `messages!`. 0.2.0 announced it, and no package uses it any more.

### Upgrading

- A package that still declares its messages with `messages!` keeps them as plain constants, answers with `lang::get!`,
  and brings its own `lang/<locale>.json`, registered with `app.translations`.
- An application that only gets this crate through a package has nothing to do for it. No table and no route parameter
  comes from this crate, and neither a package's `:ui` command nor `laravel wayfinder:generate` has to run for it.

## 0.2.2 – 2026-12-26

### Fixed

- `text!` stops the build for a key with a package's namespace, such as `mcp-access::tokens.write`, and for a key with
  spaces at either end, as it did for `permissions.roles.manage`. Capitals still don't make a key, so `Node.js` and
  `ASP.NET` stay texts.

## 0.2.1 – 2026-12-25

### Added

- `Text` and `text!`: an English text that is the key of its translation, such as the label of a permission, a token's
  ability or a tenant's setting. Only the macro makes one, from a string literal and also in a `const`; a key by name
  such as `permissions.roles.manage` stops the build. It serializes to its plain string and is read with `english()`.
  A package that takes a label takes a `Text`, so a test of the application finds every label where it is spelled.

## 0.2.0 – 2026-12-24

### Removed

- `ClientKey`. Laravel for Rust 0.5 has the same key for a rate limit: `request.ip_network()`, an IPv4 address as it
  is and an IPv6 address by its /64.

### Documentation

- `messages!` says that it goes in a later version: a package on Laravel for Rust 0.5 translates its messages with
  `lang::get!` and brings its own `lang/<locale>.json`.

### Upgrading

- Replace `ClientKey::from(request.ip())` with `request.ip_network()`. For an address and its /64 the key reads the
  same, so running limits keep counting.
- An application that only gets this crate through a package has nothing to do for it: the pages carry the package's
  version, so neither its command, such as `laravel api-tokens:ui`, nor `laravel wayfinder:generate` has to run.

## 0.1.4 – 2026-12-21

### Documentation

- The examples of `Pages`, in the guide and on the type, run as doctests: this crate stands in for a package and
  writes its own two example pages into a temporary application. A package's command, which needs Laravel for Rust,
  is described in a sentence instead of shown uncompiled.

## 0.1.3 – 2026-12-18

### Documentation

- The README is short: what the crate does, its examples and its status, with a note at the top that this is a community
  package, not made by Laravel. The reference moved to the guide on docs.rs (`docs/guide.md`, the crate documentation),
  whose examples compile as doctests, those of `Pages` aside.
- The crate metadata links the documentation and says it is a community package.
- The quick start first names what the crate needs, Rust 1.99, and that it doesn't depend on Laravel for Rust.

## 0.1.2 – 2026-12-13

### Added

- `random_token(length)`: random letters and digits from the operating system, as the packages' tokens, secrets and
  links are made, returning `NoRandomness` where the framework's `str::random` panics when the system has no
  randomness to give.
- `PlainSecret`: a secret as its client gets it, once. Only `expose` shows it; its debug output is
  `PlainSecret([removed])`, and it has no `Display` and no `Serialize`. It replaces the API tokens' `PlainTextToken`
  and the OAuth server's `PlainSecret`, whose debug output said `[redacted]`.
- `MenuItem`: a package's page for the application's menu, with its label, address and flag, made with
  `MenuItem::new`. Six packages had a copy of their own.
- `messages!`: declares the messages a package answers with as constants and lists them in `MESSAGES`, each under
  the package's prefix and the constant's name in lowercase. Two messages with the same text, or a prefix with
  anything but ASCII letters, digits and `_`, don't compile.

### Changed

- `is_secret_name` finds more secrets: the parts `code_verifier`, `assertion` and `hmac`, and the whole words `pw`,
  `pass`, `auth`, `sig`, `nonce` and `refresh`, so OAuth's PKCE verifier and client assertion, a short password
  field, an `X-Auth` header and a signature stay out of logs and records. A name kept out before is still kept out.
  OAuth's `state` stays readable on purpose: an application that wants it out adds it with `SecretNames::also`.

### Upgrading

- A log or record of a package that uses this list now shows `[removed]` for a field named, for example, `auth`,
  `pass` or `refresh`, where it showed the value before. An application that needs such a field readable takes it
  out with `SecretNames::except`.

### Documentation

- The documentation of `is_secret_name` and `ClientKey` no longer tells where they came from; the 0.1.0 entry
  below does.

## 0.1.1 – 2026-12-10

### Fixed

- `pages!` checks its paths when the package compiles, wherever its pages are kept: `let pages = pages![…]` with a
  path outside the package's two folders no longer compiles either, where before it compiled and panicked when it
  ran. Only such a path, which never worked, is affected.
- `Pages::new` refuses a package named only `laravel-rust-` (or with no name at all): it has no folders of its own,
  and `vendor//a.tsx` would have gone into `vendor/` itself.

## 0.1.0 – 2026-12-09

First release. Each piece was written several times over in this author's Laravel for Rust packages; this crate keeps
one copy of it.

### Added

- `Pages` and `pages!`: write a package's frontend pages into an application's `resources/js` and check that the
  application's copy is current, as the packages' `<name>:ui` commands and `assert_ui_current` did, with the same
  words. Where it differs from what the packages did:
  - A file where a folder goes is named as in the way; the packages failed reading below it.
  - A folder that can't be read is reported; four packages' checks passed over it.
  - A file that can't be read, written or removed comes back as `Refusal::Io`, for the command to print, instead of
    failing the command with an error of the framework.
  - `outdated` counts a page reached through a symbolic link as outdated, as the command won't write through it; the
    packages followed the link.
  - `Pages::new` takes only paths below the package's two folders, through plain names: an absolute path or one with
    `..` would have been written outside them. With `pages!` in a `const`, such a path doesn't compile.
  - `Refusal` says why in English; `Obstacle` and `Action` name each reason as a value, so a package that prints in
    other languages, as the sign-in package does, keeps its own sentences.
  - The debug output of `Pages` names each file by its path and length, not its contents, which would fill a log
    line or a test's failure with every page.
- `is_secret_name`, `SecretNames` and `REMOVED`: one list of secret names for the packages' logs and records, the
  union of the four lists in the audit log, the MCP log, the monitor and the developer tools: a name one of them kept
  out stays out with each of them, and a test holds the list to that. So each package keeps out more than before:
  the monitor's and the developer tools' `session`, `api_key` and `private_key` anywhere in a name (`session_count`,
  `api_key_id`), the audit log's `idempotency_key`, the MCP log's and the audit log's words such as `pin` and
  `privateKey`. `sessid` (`PHPSESSID`) is new to all of them. An application adds parts of names with `also` and
  takes out whole names, compared word by word, with `except`.
- `ClientKey`: whom a rate limit counts, an IPv6 client by its /64, from an `IpAddr`, `Ipv4Addr` or `Ipv6Addr`. Its
  key is written the shortest way (`2001:db8::/64`), so the sign-in package's limits, whose own key wrote every group
  (`2001:db8:0:0::/64`), start again once when it moves over.
- `sha256_hex` and `same_hash`: how a random secret is stored and compared in constant time.
