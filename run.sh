#!/bin/sh
set -eu
cd "$(dirname "$0")"

# Cargo run only builds the selected binary. Build the house first.
cargo build --bin house "$@"
exec cargo run --bin black-jack "$@"
