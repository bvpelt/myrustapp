# Rust

## Compilation

### First time
Use Cargo.toml in top directory with this content:
```toml
[workspace]
members = [
    ".",
    "xtask",
]

resolver = "2"

[package]
name = "myrustapp"
version = "0.1.0"
edition = "2024"

```
Since there are no packages generated yet.

```bash
# Generate openapi code
cargo xtask
```
Continue at [Next times](#next-times)

### Next times
Use Cargo.toml in top directory with this content:
```toml
[workspace]
members = [
    ".",
    "xtask",
]

resolver = "2"

[package]
name = "myrustapp"
version = "0.1.0"
edition = "2024"

[dependencies]
authentication = { path = "generated/authentication" }
login = { path = "generated/login" }
timeseries = { path = "generated/timeseries" }
```

```bash
# Compile code
cargo check

# Run code
cargo run
```

### Formatteren code

```bash
# format all code
cargo fmt
```