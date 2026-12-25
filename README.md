# SigmaOS-mandoc

roff/man-page formatter — mandoc-style parser rendering man pages to UTF-8 text and HTML

- **Category:** Developer Tools
- **Engine:** mandoc
- **Tier:** 2
- **Language:** Rust
- **Provides:** sigmaos-mandoc

Part of the [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS)
multi-repository component ecosystem.

## Build & Test

```sh
cargo build
cargo test
```

## Contract

This component declares its interface in `COMPONENT.toml`:

- `provides` — capabilities other components may depend on
- `depends_on` — component names this component requires

## License

GPL-3.0-or-later — see [LICENSE](LICENSE).
