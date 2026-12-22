# SigmaOS-math

> SigmaOS-math CLI — front-end over the `SigmaOS_math` integration library

Mathematics component integration: symbol lookup, expression helpers,
launch/status, and version reporting.

## Details

- **Kind:** binary + library (`SigmaOS-math` / `SigmaOS_math`)
- **Language:** Rust
- **Maturity:** implemented — see `COMPONENT.toml`
- **License:** GPL-3.0-or-later

## Build & Test

```sh
cargo build --release
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## Usage

```sh
sigmaos-math <launch|status|version|symbols>
sigmaos-math --help
```

## See Also

- [SigmaOS-science](https://github.com/AaryanSinghChauhan09/SigmaOS-science)
- [SigmaOS-education](https://github.com/AaryanSinghChauhan09/SigmaOS-education)
