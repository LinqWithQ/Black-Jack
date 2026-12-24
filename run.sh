#!/bin/sh
set -eu
cd "$(dirname "$0")"

# Cargo run only builds the selected binary. Build both helpers first.
cargo build --bin HouseServer --bin HouseServerMaintainer "$@"
exec cargo run --bin black-jack "$@"
