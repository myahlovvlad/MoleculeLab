use std::{env, process::Command};

fn main() {
    let compiler = Command::new(env::var_os("RUSTC").expect("Cargo provides RUSTC"))
        .arg("--version")
        .output()
        .expect("rustc --version must execute");
    assert!(compiler.status.success(), "rustc --version failed");
    let version = String::from_utf8(compiler.stdout).expect("rustc version is UTF-8");
    println!("cargo:rustc-env=PROBE_RUSTC={}", version.trim());
    println!(
        "cargo:rustc-env=PROBE_TARGET={}",
        env::var("TARGET").unwrap()
    );
}
