# Laravel Rust Support

Die kleinen Bausteine, die sich die Community-Pakete eines Autors für [Laravel for
Rust](https://github.com/laravel/rust-framework) teilen: die Seiten eines Pakets schreiben, sensible Feldnamen erkennen,
zufällige Geheimnisse, Menüeinträge, Texte und vertrauenswürdige Hosts.

Das ist ein Community-Paket. Laravel stellt es nicht her, pflegt es nicht und befürwortet es nicht.

[![crates.io](https://img.shields.io/crates/v/laravel-rust-support.svg)](https://crates.io/crates/laravel-rust-support)
[![docs.rs](https://img.shields.io/docsrs/laravel-rust-support)](https://docs.rs/laravel-rust-support)
[![CI](https://github.com/bastianhenneberg/laravel-rust-support/actions/workflows/ci.yml/badge.svg)](https://github.com/bastianhenneberg/laravel-rust-support/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/crates/l/laravel-rust-support.svg)](LICENSE)

[English](README.md)

**Eine Anwendung braucht dieses Crate selten selbst.** Es ist der geteilte Code der anderen `laravel-rust-*`-Pakete
dieses Autors, die es mitbringen, und ist veröffentlicht, damit jeder Baustein an einer Stelle geschrieben, getestet und
behoben wird. Es hat keinen Service-Provider, keine Routen und hängt nicht von `laravel-rust` ab.

- **`Pages`** schreibt die Seiten eines Pakets in `resources/js` der Anwendung und lässt einen Test scheitern, wenn die
  Kopie der Anwendung veraltet ist.
- **`is_secret_name`, `SecretNames`** sagen, ob ein Feld, ein Header oder ein Parameter ein Geheimnis enthält, damit
  sein Wert nicht in Logs und Protokolle gelangt.
- **`random_token`, `PlainSecret`, `sha256_hex`, `same_hash`** ziehen ein zufälliges Geheimnis und geben einen
  Fehler zurück, wenn das Betriebssystem keinen Zufall liefert, halten es aus der Debug-Ausgabe heraus und speichern
  und vergleichen es.
- **`MenuItem`** ist eine Seite eines Pakets für das Menü der Anwendung.
- **`Text`, `text!`** sind ein englischer Text, der zugleich der Schlüssel seiner Übersetzung ist, etwa das Label eines
  Rechts; ein Schlüssel mit Namen kompiliert nicht.
- **`TrustedHosts`, `bare_host`** sind die Hosts, denen eine Anwendung neben ihrem eigenen vertraut, und der Issuer,
  der sie unter jedem davon ist.
- **`seconds_to_wait`** ist die Wartezeit an einem Rate-Limit in ganzen Sekunden, wie `Retry-After` sie nennt.
- **`is_transaction_conflict`** erkennt einen Datenbankfehler, nach dem ein neuer Versuch der Transaktion gelingen kann,
  etwa einen Deadlock.

## Schnellstart

Rust 1.99. Das Crate hängt nicht von Laravel for Rust ab.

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

Die [Dokumentation auf docs.rs](https://docs.rs/laravel-rust-support) (auf Englisch) zeigt jeden Baustein, mit den
Regeln hinter den geheimen Namen.

## Stand

Früh und in Bewegung mit Laravel for Rust (0.x). Eine Minor-Version kann bestehenden Code brechen; jeder Bruch steht im
[CHANGELOG](CHANGELOG.md), mit den Schritten zum Umstieg. Sicherheitskorrekturen gibt es für die neueste Minor-Version:
Sicherheitslücken bitte vertraulich melden, wie in [SECURITY.md](SECURITY.md) beschrieben.

## Lizenz

MIT, siehe [LICENSE](LICENSE).
