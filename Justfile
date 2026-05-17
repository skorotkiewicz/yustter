# Justfile
# https://github.com/casey/just

[private]
default:
    @just --list

build:
    cargo build --release --features "z3solver llm"

run *args:
    cargo run --features "z3solver llm" -- {{ args }}

query *text:
    cargo run --release -- --text "{{text}}"

query-z3 *text:
    cargo run --release --features "z3solver" -- --text "{{text}}"

query-all *text:
    cargo run --release --all-features -- --text "{{text}}" --llm --llm-endpoint http://192.168.0.124:8888/v1/chat/completions

fmt:
    cargo fmt
    cargo clippy --all-targets --all-features -- -D warnings
    # @command -v shear >/dev/null 2>&1 || cargo install shear
    # cargo shear --fix

check:
    cargo fmt --check
    cargo clippy --all-targets --all-features -- -D warnings

install-hook:
    #!/usr/bin/env bash
    cat > .git/hooks/pre-commit << 'EOF'
    #!/bin/sh
    set -e
    echo "Running pre-commit quality checks..."
    just check
    EOF
    chmod +x .git/hooks/pre-commit
    echo "Pre-commit hook installation confirmed."

remove-hook:
    rm .git/hooks/pre-commit
    echo "Pre-commit hook uninstallation confirmed."

# Run unit tests
test: fmt
    cargo test
