# laravel-rust-support

An open-source crate: the small pieces the Laravel for Rust packages of this family share. The crate is meant to
be read and reused by others, so it is held to library standards, not application standards.

## Layout

- The crate is the repository root: `src/` with one module per piece (`pages`, `secrets`, `token`, `digest`, `menu`,
  `text`, `host`, `wait`, `conflict`), tests of the public API in `tests/`, inner workings in the modules' own tests.
- `resources/js/` — two files that stand in for a package's pages in `tests/pages.rs`. The published crate leaves
  them out (`include` in `Cargo.toml`).
- `.agents/skills/` — agent skills (see Skills below).

## Commands

- Lint: `cargo clippy --all-targets --all-features --locked -- -D warnings`
- Test: `cargo test --all-features --locked`
- Format: `cargo fmt --all`
- Docs: `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features --locked`
- Package: `cargo package --locked` (builds the crate on its own, as crates.io will)
- Dependencies: `cargo deny check`; `scripts/deny-like-ci.sh` runs it as CI does (needs Docker).
- CI's Rust: `scripts/rust-like-ci.sh` runs the Rust job's steps with the Rust CI pins
  (`.github/rust-version`), in Docker; a newer clippy finds more than an older one. Run it on a
  clean checkout: `cargo package` refuses uncommitted changes.

Tests need no database, no `.env` and no server.

## Skills

Load the relevant skill under `.agents/skills/` (Claude Code finds them through `.claude/skills`;
`skills-lock.json` pins the ones installed with `npx skills add`):

- `rust-best-practices` — general Rust: borrowing, errors, clippy, docs.

## Rules for the crate

- No dependency on `laravel-rust`: a new framework version must never wait for this crate. A piece that needs the
  framework belongs in the package that uses it, or in the framework.
- A dependency is one the framework already brings (`sha2`, `hex`, `subtle`, `url`), justified in `Cargo.toml` (license,
  maintenance, why std doesn't cover it); `cargo deny check` stays green.
- Only what at least two packages share comes here. Wording a package prints keeps its text word for word, since
  the packages' own tests check it.
- Follow the [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/checklist.html) and the
  [Pragmatic Rust Guidelines](https://microsoft.github.io/rust-guidelines/). The public API reads
  like Laravel's: names say the effect, no boolean arguments, every public item documented.
- Lints live in `Cargo.toml` (the Pragmatic Rust Guidelines' set, plus: no `unsafe`, no
  `unwrap`/`expect`/`panic!`/`todo!` outside tests, no `#[allow]`); `lib.rs` adds `missing_docs`.
  Fix a lint rather than silencing it; when silencing is right, use `#[expect(.., reason = "..")]`.
- Standards first: secret names follow the OWASP Logging Cheat Sheet and Rails' `filter_parameters`, the /64
  RFC 4291 and RFC 6177, the stored hash NIST SP 800-63B. The guide (`docs/guide.md`) names the source.
- No dead code, leftovers or comments that narrate the code; comments only for a non-obvious *why*.
- Semver: anything public changes only in a new minor version while the crate is 0.x, with a `CHANGELOG.md` entry
  that says what a package does about it. A name that becomes a secret is a change of behavior for every package's
  records: say so in the changelog.
