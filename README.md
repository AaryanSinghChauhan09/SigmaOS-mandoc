# SigmaOS-mandoc

roff/man-page formatter — a mandoc-style parser that renders man pages written
in **man(7)** and **mdoc(7)** macro packages (plus the common groff escape
subset) to plain text or HTML.

- **Category:** Documentation / Developer Tools
- **Engine:** mandoc-inspired roff subset
- **Tier:** 2
- **Language:** Rust
- **Provides:** `sigmaos-mandoc`

Part of the [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS)
multi-repository component ecosystem.

## Features

- **Lexer** (`lex.rs`): request vs. text line classification, `\`-continuation
  joining, `."` comments.
- **Escape expander** (`expand.rs`): `\f`/`\fP` font switching, `\(xx` and
  `\*(xx)` character/string escapes, `.ds`/`.as` string definitions, zero-width
  and spacing escapes, overstrike `\b` content.
- **Parser** (`parse.rs`): `.TH`/`.Dt` headers, `.SH`/`.Sh` sections,
  `.SS`/`.Ss` subsections, paragraphs, `.TP`/`.IP`/`.It` tagged lists,
  `.nf`/`.fi` and `.Bd` literal blocks, `.RS`/`.RE` indent, `.ie`/`.if`/`.el`
  register conditionals, mdoc inline macros.
- **Renderers**: nroff-style filled text (`render/text.rs`, hanging-indent
  tags, configurable width) and semantic HTML (`render/html.rs`,
  `<dl>`/`<dt>`/`<dd>` for tagged lists, `<pre>` for literals).
- **Input**: plain roff or gzipped man pages (`.1.gz` …), auto-detected.

## Usage

```sh
sigmaos-mandoc /usr/share/man/man1/ls.1.gz          # text to stdout
sigmaos-mandoc --html ls.1.gz > ls.html             # HTML document
sigmaos-mandoc --width 60 page.1                    # narrower text
sigmaos-mandoc --sections page.1                    # list section headings
sigmaos-mandoc --stdin < page.1                     # read from stdin
```

## Known limits (honest subset)

- `tbl(1)` tables are passed through as literal text (not reformatted).
- Some groff requests (`.de` macro definitions, `` escapes beyond the
  common subset) are ignored rather than expanded.
- Number registers are only evaluated inside `.ie`/`.if` conditions.

## Build & Test

```sh
cargo build
cargo test          # 33 tests: unit + man/mdoc e2e fixtures
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

## Contract

This component declares its interface in `COMPONENT.toml`:

- `provides` — `sigmaos-mandoc`
- `depends_on` — `SigmaOS-system`

## License

GPL-3.0-or-later — see [LICENSE](LICENSE).
