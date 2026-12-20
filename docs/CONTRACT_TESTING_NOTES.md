# Contract testing notes — atto-xo.github.io

## What contract this repo holds

`atto-xo.github.io` is the public site repository (bootstrap crate
`atto-xo-github-io-rust-check` under `tools/rust-bootstrap/`, phase `P2`). Its
contract is the **site link policy**: every href/link target must resolve
inside the site root — relative, ASCII-safe, no escapes. The public API is
`safe_relative_path` plus the `REPOSITORY`/`PHASE` constants.

## What the new tests cover

`tools/rust-bootstrap/tests/site_added_contract.rs` (5 tests) exercises the
existing public API:

- Accepted paths: workflow/site-relative paths (`workflows/ci.yml`,
  `posts/2026/cycle-1.html`, `assets/site.css`), dotted segment names.
- Rejected paths: empty, absolute, leading/interior `..`, explicit `.`, empty
  segments, spaces, non-ASCII, query characters.
- Property checks: **prefix closure** — every proper prefix of an accepted
  path is accepted; appending clean segments preserves acceptance; a single
  `..` inserted at any slot of a clean path rejects it.
- Metadata stability (`REPOSITORY == "atto-xo.github.io"`, `PHASE == "P2"`).
- A shape assertion that `contracts/site_contract.atto` exists and contains
  `define module`, `pub fnc`, and `end`.

## How to run

```bash
cd /Users/maca5/codes/atto-xo/atto-xo.github.io
cargo test --manifest-path tools/rust-bootstrap/Cargo.toml --all-targets
```

Result at time of writing: 5/5 new tests pass, plus the crate's existing unit
test — 6 total, 0 failures.

## What the `.atto` sketch expresses

`contracts/site_contract.atto` sketches the link policy in conservative
AttoLang: `is_safe_site_path`, `page_is_linkable`, and
`release_note_is_visible` using the guard idiom and `int`/`bool` types. Shape
is validated by the Rust test; `atto check` waits on the oreslang-compiler
backend.