# Lists all available commands.
list:
    @just --list

# Builds the library in release mode.
build:
    cargo build --release

# Detects problems using rustfmt, clippy, and cargo check, and runs the linter and analyzer.
check:
    cargo +nightly fmt --all -- --check --unstable-features
    cargo +nightly clippy --workspace --all-targets --all-features -- -D warnings
    cargo +nightly check --workspace --locked

# Fixes linting problems automatically using clippy, cargo fix, and rustfmt.
fix:
    cargo +nightly clippy --workspace --all-targets --all-features --fix --allow-dirty --allow-staged
    cargo +nightly fix --workspace --allow-dirty --allow-staged
    cargo +nightly fmt --all -- --unstable-features

# Runs all tests in the workspace.
test:
    cargo test --workspace --locked --all-targets

# Cleans all build artifacts from the workspace.
clean:
    cargo clean --workspace
