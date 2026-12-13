# Laravel Rust Support

Die kleinen Bausteine, die sich die [Laravel-for-Rust](https://laravel.com/rust/docs)-Pakete dieser Familie teilen: an einer Stelle geschrieben, getestet und behoben statt einmal in jedem Paket.

| Baustein | Was er tut | Genutzt von |
| --- | --- | --- |
| `Pages` | Schreibt die Seiten eines Pakets in `resources/js` der Anwendung und lässt einen Test scheitern, wenn die Kopie der Anwendung nicht mehr die des Pakets ist. | jedem Paket mit Seiten und einem Befehl `<name>:ui` |
| `is_secret_name`, `SecretNames` | Sagt, ob ein Feld, ein Header oder ein Parameter ein Geheimnis enthält, damit sein Wert nicht in Logs und Protokolle gelangt. | Audit, MCP-Protokoll, Monitor, DevTools |
| `ClientKey` | Wen eine Drossel zählt: eine IPv4-Adresse so, wie sie ist, eine IPv6-Adresse nach ihrem /64. | Anmeldung, API-Tokens, OAuth |
| `random_token`, `PlainSecret` | Zieht ein zufälliges Geheimnis, ohne abzustürzen, wenn das System keinen Zufall hat, und hält es aus jeder Logzeile, bis sein Client es hat. | API-Tokens, OAuth, Anmeldung |
| `sha256_hex`, `same_hash` | Wie ein zufälliges Geheimnis, etwa ein API-Token, gespeichert und wieder verglichen wird. | API-Tokens, OAuth, Anmeldung |
| `MenuItem` | Eine Seite eines Pakets für das Menü der Anwendung, als Daten. | jedes Paket mit Seiten |
| `messages!` | Legt die Meldungen eines Pakets an, jede unter einem Namen, nach dem sie übersetzt wird. | API-Tokens, OAuth, MCP-Zugang, Rechte |

Dies ist ein Community-Paket. Es wird nicht von Laravel erstellt, gepflegt oder empfohlen. English: [README.md](https://github.com/bastianhenneberg/laravel-rust-support/blob/main/README.md).

**Frühe Version.** Das Crate ist jung, seine API kann sich vor 1.0 noch ändern. Die Versionen folgen semver: Eine Änderung, die deinen Code bricht, kommt mit einer neuen Minor-Version (0.x) und einem Hinweis in CHANGELOG.md. Sicherheitslücken bitte vertraulich melden, wie in [SECURITY.md](https://github.com/bastianhenneberg/laravel-rust-support/blob/main/SECURITY.md) beschrieben.

Eine Anwendung braucht das Crate selten selbst: Es kommt mit den Paketen. Es hat keinen Service-Provider, keinen Schalter und keine Routen, und es hängt nicht von `laravel-rust` ab. Darum passt es zu jeder Framework-Version, auf der die Pakete stehen.

## Die Laravel-Idee, auf die Rust-Art

- **Dateien eines Pakets veröffentlichen** heißt in Laravel `vendor:publish`. Hier schreibt der Befehl des Pakets seine Seiten, ersetzt nur Dateien mit seiner eigenen ersten Zeile, schreibt nie durch einen symbolischen Link und ersetzt jede Datei in einem Schritt. Ein Test der Anwendung ruft `assert_current` auf: Nach `cargo update` ist die Testsuite rot, bis die Seiten neu geschrieben sind, statt still abzuweichen.
- **Geheimnisse aus Logs heraushalten** ist in Laravel ein Konfigurations-Array (`$dontFlash`, Telescopes `hideRequestParameters`). Hier ist es eine getestete Funktion, die sich die Pakete teilen. Eine Anwendung ergänzt Namen oder nimmt sie aus, mit einem Wert: `SecretNames`.
- **Drosseln** zählen in Laravel nach `$request->ip()`. Hier zählt ein `ClientKey` einen IPv6-Client nach seinem /64, dem Mindesten, was ein Anschluss bekommt. Wer darin die Adresse wechselt, bekommt keine neuen Versuche.
- **Gespeicherte Tokens** sind in Sanctum `Str::random(40)` und `hash('sha256', $token)`. Hier ist das Ziehen ein Fehler, den die Anfrage beantworten kann, kein Absturz, das Klartext-Token kann nicht aus Versehen in eine Logzeile geraten, und der Vergleich dauert gleich lange, egal wie viel von einem Rateversuch stimmte.
- **Übersetzungen** gehen in Laravel nach ihrem Text, `__('Unauthenticated.')`. Hier hat jede Meldung einen Namen mit dem Präfix des Pakets, den `messages!` aus ihrer Konstante macht: Eine umformulierte Meldung behält ihre Übersetzung, und die Namen zweier Pakete können nicht kollidieren.

## Voraussetzungen

- Rust 1.99 oder neuer.

## Installieren

Die Pakete bringen es mit. Ein eigenes Paket fügt es so hinzu:

```sh
cargo add laravel-rust-support
```

## Die Seiten eines Pakets

Ein Paket hält seine Seiten in seinem eigenen `resources/js`, in zwei Ordnern, die nach dem Crate ohne `laravel-rust-` heißen: `pages/vendor/<name>` für die Seiten, die Inertia rendert, und `vendor/<name>` für das, was sie teilen. Die Anwendung bekommt dieselben Pfade.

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

`pages!` liest jede Datei, wenn das Paket kompiliert, und nimmt Name und Version des Crates von Cargo. Jede Datei, die die Anwendung bekommt, beginnt mit einer Zeile, die Paket und Version nennt. Der Befehl ersetzt und löscht nur Dateien mit dieser Zeile. Ein Pfad außerhalb der zwei Ordner des Pakets, `pages/vendor/<name>/` und `vendor/<name>/`, oder einer mit `..` kompiliert nicht.

Er schreibt nichts und sagt, was zu tun ist, solange

- eine shadcn/ui-Komponente, die die Seiten importieren (`'@/components/ui/<name>'`), in `resources/js/components/ui` fehlt,
- eine eigene Datei der Anwendung dort liegt, wo eine Seite hingehört, oder ein Ordner, wo eine Datei hingehört, oder eine Datei, wo ein Ordner hingehört,
- ein symbolischer Link im Weg liegt, der das Schreiben anderswohin lenken könnte,
- die temporäre Datei einer Seite (`<datei>.<name>-tmp`) von einem abgebrochenen Lauf übrig ist.

`Display` sagt jede Weigerung auf Englisch. Ein Paket, das andere Sprachen spricht, schreibt seine eigenen Sätze aus dem, was die Weigerung enthält: die fehlenden Komponenten, jeden Pfad im Weg mit einem `Obstacle`, und bei einer Datei, die sich nicht lesen oder schreiben lässt, die `Action` und den Fehler des Systems.

Ein Test im Paket hält seine Liste vollständig:

```rust,ignore
#[test]
fn the_list_names_every_file_of_the_package_folders() -> std::io::Result<()> {
    let own = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("resources/js");

    assert_eq!(PAGES.unlisted(&own)?, Vec::<String>::new());
    Ok(())
}
```

## Geheimnis-Namen

```rust
use laravel_rust_support::{SecretNames, is_secret_name};

assert!(is_secret_name("password_confirmation"));
assert!(is_secret_name("X-Api-Key"));
assert!(!is_secret_name("primary_key"));

let secrets = SecretNames::default().also(["iban"]).except(["password_reset"]);
assert!(secrets.is_secret("customer_iban"));
assert!(!secrets.is_secret("password_reset"));
```

Ein Name wird in Wörter zerlegt, an allem außer Buchstaben und Ziffern und dort, wo ein Großbuchstabe auf einen Kleinbuchstaben folgt. `X-Api-Key`, `api.key`, `api_key` und `apiKey` sind also derselbe Name. Er enthält ein Geheimnis

- durch einen Teil, irgendwo darin, mit `-` und `.` als `_` gelesen: `passw`, `passphrase`, `secret`, `token`, `crypt`, `credential`, `authorization`, `bearer`, `cookie`, `certificate`, `signature`, `session`, `sessid`, `api_key`, `apikey`, `private_key`, `code_verifier`, `assertion`, `hmac` (also bleiben auch `session_count` und `PHPSESSID` draußen);
- durch ein ganzes Wort: `pwd`, `pw`, `pass`, `auth`, `otp`, `totp`, `pin`, `jwt`, `salt`, `ssn`, `cvv`, `cvc`, `sid`, `dsn`, `mnemonic`, `sig`, `nonce`, `refresh` (so bleiben `pinned`, `author` und `passed` lesbar);
- durch sein letztes Wort `key`, `keys`, `code` oder `codes` (`api_key`, `recovery_codes`), außer das Wort davor nennt etwas, das niemand geheim hält (`primary_key`, `zip_code`, `cache_key`, …).

Die Namen folgen Rails' `filter_parameters` und den „Data to exclude“ des [OWASP Logging Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/Logging_Cheat_Sheet.html) (OWASP ASVS 4.0.3 V7.1.1), dazu den geheimen Parametern von OAuth ([RFC 7636](https://www.rfc-editor.org/rfc/rfc7636) `code_verifier`, [RFC 7523](https://www.rfc-editor.org/rfc/rfc7523) `client_assertion`). OAuths `state` bleibt lesbar: Es schützt eine einzige Weiterleitung, und `state` ist eine häufige Spalte, deren Änderungen ein Audit-Log zeigen soll; eine Anwendung, die es draußen haben will, ergänzt es mit `also`. `REMOVED`, also `[removed]`, ist das, was aus dem Wert eines Geheimnisses wird, wo ein Paket ihn protokolliert.

`also` ergänzt Namensteile, die in einer Anwendung Geheimnisse sind, etwa `iban`. `except` nimmt ganze Namen aus, die nur wie ein Geheimnis aussehen, etwa ein Ja/Nein namens `password_reset`, Wort für Wort verglichen, `passwordReset` ist also derselbe Name; es geht allem anderen vor.

## Drossel-Schlüssel

```rust
use std::net::IpAddr;
use laravel_rust_support::ClientKey;

let ip: IpAddr = "2001:db8:1:2:aaaa::1".parse().unwrap();
assert_eq!(format!("login:{}", ClientKey::from(ip)), "login:2001:db8:1:2::/64");
```

Übergib die Adresse, der das Framework vertraut, `request.ip()`: Sie sieht schon durch die Proxies der Anwendung hindurch. Eine IPv4-Adresse in IPv6-Schreibweise (`::ffff:203.0.113.5`) zählt als die IPv4-Adresse. Das /64 folgt [RFC 4291 §2.5.1](https://www.rfc-editor.org/rfc/rfc4291#section-2.5.1) und [RFC 6177](https://www.rfc-editor.org/rfc/rfc6177).

## Zufällige Geheimnisse

```rust
use laravel_rust_support::{PlainSecret, random_token, same_hash, sha256_hex};

let plain = PlainSecret::from(format!("tok_{}", random_token(43)?));
let stored = sha256_hex(plain.expose());

assert!(same_hash(&stored, &sha256_hex(plain.expose())));
assert_eq!(format!("{plain:?}"), "PlainSecret([removed])");
# Ok::<(), laravel_rust_support::NoRandomness>(())
```

`random_token` zieht Buchstaben und Ziffern vom Betriebssystem, je etwa 5,95 Bit, 43 davon also etwa 256 Bit. Hat das System keinen Zufall zu geben, kommt `NoRandomness` zurück, und die Anfrage antwortet mit einem Fehler, wo `str::random` des Frameworks abstürzt.

`PlainSecret` hält ein Geheimnis, bis sein Client es hat: Nur `expose` zeigt es, seine Debug-Ausgabe ist `PlainSecret([removed])`, und es hat weder `Display` noch `Serialize`.

Ein schneller Hash genügt für ein Geheimnis mit mindestens 112 zufälligen Bits ([NIST SP 800-63B §5.1.2.2](https://pages.nist.gov/800-63-3/sp800-63b.html#sec5)), etwa eines aus `random_token`. Nie für ein Passwort: Das braucht den langsamen Hash des Frameworks.

## Menüeinträge

```rust
use laravel_rust_support::MenuItem;

let item = MenuItem::new("api-tokens.title", "/api-tokens", "api-tokens");
assert_eq!(item.label, "api-tokens.title");
```

`menu()` eines Pakets gibt seine Seiten als `MenuItem`s: den Schlüssel des Namens im Wortlaut des Pakets, die Adresse, unter der die Anwendung seine Routen eingehängt hat, und den Schalter, der an sein muss. Wo sie erscheinen, entscheidet die Anwendung. Ein Paket exportiert den Typ weiter, `pub use laravel_rust_support::MenuItem;`, damit die Anwendung dieses Crate nicht braucht.

## Meldungen

```rust
mod messages {
    laravel_rust_support::messages! {
        prefix = "api_tokens_";

        /// The message of a `401`: the request carries no token, or one that doesn't work.
        UNAUTHENTICATED = "Unauthenticated.";
    }
}

assert_eq!(messages::MESSAGES, [("api_tokens_unauthenticated", "Unauthenticated.")]);
```

Jede Meldung wird eine `pub const` mit ihrem englischen Text und ein Eintrag in `MESSAGES` unter ihrem Namen: Präfix und Name der Konstante in Kleinbuchstaben. Eine Anwendung übersetzt sie nach diesen Namen, so taucht eine neue Meldung nach einem Update in ihren Übersetzungen auf, und eine umformulierte behält ihre Übersetzung. Zwei Meldungen mit demselben Text oder ein Präfix mit anderem als ASCII-Buchstaben, Ziffern und `_` kompilieren nicht.

## Grenzen

- `Pages` schreibt über `std::fs` und verlässt sich darauf, dass `rename` eine Datei in einem Schritt ersetzt. Das gilt unter Linux, macOS und Windows innerhalb eines Dateisystems. Seine Tests laufen unter Linux.
- Geheimnis-Namen sind englisch. Ein Feld in einer anderen Sprache, etwa `passwort`, wird nur über `also` erkannt.

## Entwickeln

`cargo test`. Die zwei Dateien in `resources/js` stehen in den Tests für die Seiten eines Pakets; das veröffentlichte Crate lässt sie weg. `scripts/rust-like-ci.sh` führt den Rust-Job der CI lokal mit der Rust-Version aus, die die CI festhält, `scripts/deny-like-ci.sh` die Prüfung der Abhängigkeiten.

## Lizenz

MIT, siehe [LICENSE](LICENSE).
