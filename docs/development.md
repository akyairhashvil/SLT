# Development Environment Setup

## Prerequisites

- Rust 1.70+ (install via [rustup](https://rustup.rs/))
- Git

## Setup

1. Clone the repository:
   ```bash
   git clone https://github.com/akyairhashvil/SLT.git
   cd SLT
   ```

2. Install dependencies:
   ```bash
   cargo build
   ```

3. Run tests:
   ```bash
   cargo test
   ```

4. Run linting:
   ```bash
   cargo clippy
   ```

5. Format code:
   ```bash
   cargo fmt
   ```

## Development Workflow

- Use `cargo run` to launch the application
- Tests are run with `cargo test`
- CI/CD handles building, testing, and linting on pushes/PRs

## Code Style

- Follow Rust conventions
- Use `cargo fmt` for formatting
- Use `cargo clippy` for linting
- Write tests for new features

## Architecture

See [ROADMAP.md](../ROADMAP.md) for detailed architecture and feature roadmap.