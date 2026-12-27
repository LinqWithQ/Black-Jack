use std::{env, path::PathBuf};

fn main() {
    println!("cargo::rerun-if-changed=src/table");

    // The house spawns a standalone C++ executable, so link it with the C++ driver.
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let compiler = cc::Build::new().cpp(true).std("c++17").get_compiler();
    let status = compiler
        .to_command()
        .args([
            "src/table/BasicTableServer.cpp",
            "src/table/CardDeck.cpp",
            "src/table/Player.cpp",
        ])
        .arg("-o")
        .arg(out.join("BasicTableServer"))
        .status()
        .expect("failed to run the C++ compiler for the table server");

    assert!(
        status.success(),
        "table server compilation failed: {status}"
    );
}
