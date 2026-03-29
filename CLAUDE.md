# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

This is a Rust implementation of JDK Manager (similar to SDKMAN) - a CLI tool for managing multiple JDK installations.

## Common Commands

### Build Commands

- `cargo build` - Build the project in debug mode (default)
- `cargo build --release` - Build optimized release version (slower to build, faster to run)
- `cargo run` - Build and run the project in one step
- `cargo check` - Quick syntax and type checking without building (faster than `cargo build`)

### Test Commands

- `cargo test` - Run all tests
- `cargo test <filter>` - Run tests matching the filter pattern (e.g., `cargo test cli` runs tests with "cli" in the name)
- `cargo test -- --show-output` - Run tests with output (useful for debugging test failures with println! output)
- `cargo test -- --nocapture` - Run tests without capturing stdout (shows println! output during test execution)

### Lint and Format Commands

- `cargo fmt` - Format all Rust files according to Rust style guidelines
- `cargo clippy` - Run comprehensive lint checks and catch common mistakes
- `cargo fmt -- --check` - Check if code is properly formatted without making changes (useful for CI)

## Project Structure

```
.
├── Cargo.toml          # Rust project configuration
├── src/
│   └── main.rs         # Entry point
├── example-java/       # Java test project for interoperability testing
│   └── jdkman/
│       ├── pom.xml
│       └── src/
│           ├── main/
│           │   ├── java/         # Java source
│           │   └── rust/         # JNI Rust source
│           │       └── src/
│           │           └── main.rs
│           └── test/
└── CLAUDE.md           # This file
```

## Architecture

This is a Rust CLI application with the following characteristics:

- **Entry Point**: `src/main.rs` - Contains the main application logic
- **Java Interop**: The `example-java` directory contains a Java project that can be used to test Java interoperability features of this CLI tool
- **Build System**: Uses Cargo (Rust's package manager and build system)
- **Rust Edition**: Uses Rust 2024 edition

## Development Workflow

1. Make code changes
2. Run `cargo check` for quick validation (fastest feedback loop)
3. Run `cargo fmt` to format
4. Run `cargo clippy` to lint
5. Run `cargo test` to test
6. Run `cargo build` to verify compilation
7. For release builds, use `cargo build --release`

## Hooks Configuration

The project uses Cargo's built-in tools for formatting and linting. After editing Rust files:

- `cargo fmt` automatically formats code
- `cargo clippy` runs lint checks
- `cargo check` verifies compilation

Configure these in `~/.claude/settings.json` for automatic execution after editing `.rs` files.
