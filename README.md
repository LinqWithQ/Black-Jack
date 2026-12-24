# Black-Jack

On Linux, install Rust with Cargo and a C++17 compiler such as g++. Build and
start the game with one command.

```sh
./run.sh
```

Use `./run.sh --release` for an optimized build, or `cargo build --bins` to
compile all four programs without starting them. The script builds `HouseServer`
and `HouseServerMaintainer` first because `cargo run --bin black-jack` alone
only builds the client and its dependencies.

Cargo runs `build.rs` when a file under `src/table/` changes. It compiles
`TableServer.cpp` and `CardDeck.cpp` into a standalone executable in Cargo's
`OUT_DIR`. The house uses that path, so there is no manual g++ step. To choose
a compiler, run `CXX=clang++ ./run.sh`.

Rebuilding leaves running servers alone. After changing server code, let the
old processes exit before testing a fresh session.
