# SigmaOS-mandoc — Status

> **Last Inspected:** 2026-12-25 | **Component ID:** `sigmaos-mandoc` | **License:** `GPL-3.0-or-later`

## 1. Current Working Status

- **Description:** roff/man-page formatter — mandoc-style parser rendering man pages to UTF-8 text and HTML
- **Working State:** **Working** — renders real system man pages
- **Component Metadata:** Name `SigmaOS-mandoc` · Version `0.1.0` · Tier `2`
- **Declared Maturity:** `Beta`
- **Primary Language & Build:** `Rust` (`Cargo.toml`)

## 2. Evidence

- **Working State**: Working — renders real system man pages
- **Declared Maturity**: Beta
- **Test Evidence**: 33 tests green (lex/expand/parse unit tests, text/HTML renderer tests, man(7)/mdoc(7) e2e fixtures); `cargo fmt --check` and `clippy -D warnings` clean; live verification against `/usr/share/man/man1/ls.1.gz`
- **Next Milestone**: `tbl(1)` table reformatting and deeper mdoc(7) coverage (`.Bl -column`, `.Bd -centered/-ragged`, `.de`/`.am` macro definitions)
- **CI Workflows**: Not yet — candidate for `cargo test` matrix in `.github/workflows/`
- **Git State**: Local commit; GitHub repo creation pending (rate limit)

## 3. Architecture

Pipeline: `lex` → `parse` (man+mdoc request subset) → `render::{text,html}`.
Input auto-detects gzip (`.gz` man pages) via magic bytes.

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Beta`
- **Next milestone:** tbl(1) table support and full mdoc(7) inline macro coverage
- **Test evidence:** 33 tests: lex/expand/parse/render unit tests + man(7)/mdoc(7) e2e fixtures; verified against real /usr/share/man pages (ls.1.gz)
- Declared next milestone: tbl(1) table support and full mdoc(7) inline macro coverage
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
