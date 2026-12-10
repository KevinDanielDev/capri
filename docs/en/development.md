# Development

[Español](../es/development.md) | English

This guide describes the current reproducible development workflow. It covers the existing Rust workspace and the Node.js tools used only for repository documentation validation.

## Requirements

- Linux is the initial supported development and CI platform.
- Rust is installed through the toolchain declared in `rust-toolchain.toml`.
- Node.js is installed using `.node-version`.
- npm uses the version declared by `package.json` through `packageManager`.

Node.js and npm are development tools only. They are not CAPRI build, runtime, or distribution dependencies.

## Clone and run

```bash
git clone https://github.com/KevinDanielDev/capri.git
cd capri
git switch develop
cargo run -p capri-cli
```

The current executable initializes the workspace boundaries and exits. It does not provide implemented AI behavior.

## Documentation tooling

Install the exact versioned development tools without lifecycle scripts:

```bash
npm ci --ignore-scripts
```

Check formatting and Markdown without modifying files:

```bash
npm run validate
```

Apply the repository's configured formatting corrections when intentionally updating documentation:

```bash
npm run format:write
```

## Rust validation

Run the existing locked workspace checks:

```bash
cargo check --workspace --locked
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

The test command currently succeeds with no implemented unit tests. A successful test command is not evidence of product test coverage.

## Dependency auditing

Install the pinned cargo-audit version when it is not already available:

```bash
cargo install cargo-audit --version 0.23.0 --locked
```

Run the audit with the installed executable:

```bash
cargo audit
```

The Rust CI workflow refreshes the RustSec database before auditing. Do not add cargo-audit to the workspace dependencies.

## Documentation expectations

Documentation changes should update the English and Spanish versions when the subject applies to both languages. Use the versioned repository configuration and commands; do not rely on floating tool versions, global installations, temporary configuration files, or environment-specific paths.

Detailed contribution guidance, governance, releases, dependency handling, and security reporting are documented separately and linked from the project README.
