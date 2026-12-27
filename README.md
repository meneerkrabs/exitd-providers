# exitd-providers

A Rust library and batch validator for local metadata catalogs. One UTF-8 file per provider. No registry access needed with a current Rust toolchain installed.

```sh
cargo run --frozen -- fixtures/amber.provider fixtures/lilac.provider
cargo run --frozen -- fixtures/invalid.provider  # expected: line 2: InvalidId, exit 1
```

The CLI processes paths in order, prints `ok ID` for each accepted entry and sends diagnostics to stderr. A repeated ID among valid documents, a read error or an invalid document makes the batch exit 1 without stopping subsequent checks. Success exits 0; no paths exits 2. Supply ordinary local files only.

## Schema 1

```text
schema=1
id=amber-1
name=Amber Archive
tags=sample,archive
```

Exactly these four keys, once each, in any order. Split each line at the first `=`. LF or CRLF, optional final newline, no blank lines, comments or implicit trimming. Maximum 4096 bytes including line endings.

- `schema`: literal `1`.
- `id`: 1–32 ASCII characters, starting with a lowercase letter. Remaining characters are lowercase letters, digits or single hyphens. No trailing hyphen.
- `name`: 1–80 Unicode scalar values without control characters or surrounding whitespace. Treat as untrusted display text.
- `tags`: 1–16 distinct comma-separated identifiers following the same grammar as `id`.

## Library

Use `exitd-providers = { path = "../exitd-providers" }` in the dependencies of a neighboring crate. `parse` borrows the input; the returned provider exposes read-only values and sorted tags. Match `Error.kind` rather than parsing the diagnostic. `Error.line` is one-based when present.

```rust
let text = "schema=1\nid=demo\nname=Demo\ntags=sample";
let entry = exitd_providers::parse(text).unwrap();
assert_eq!(entry.id(), "demo");
```

## Provenance and limits

New, AI-assisted implementation and synthetic fixtures written for this repository. No imported private sources, vendored adapters, production datasets or GPL dependencies. MIT (see LICENSE). The Rust standard library is the only library used. The format is independent; no compatibility with any external system is assumed. Validation checks structure, not authenticity, availability or ownership. No network clients, VPN, proxy, endpoints or provider implementations.

Inspect the exact source and dependency graph and reproduce the CI checks:

```sh
git rev-parse HEAD
git ls-tree -r HEAD
cargo tree --frozen
cargo fmt --check
cargo clippy --frozen --all-targets -- -D warnings
cargo test --frozen
```
