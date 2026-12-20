use std::{env, process::Command};

fn main() {
    let compiler = Command::new(env::var_os("RUSTC").expect("Cargo provides RUSTC"))
        .arg("--version")
        .output()
        .expect("rustc --version must execute");
    assert!(compiler.status.success(), "rustc --version failed");
    let version = String::from_utf8(compiler.stdout).expect("rustc version is UTF-8");
    println!("cargo:rustc-env=ML_RUSTC={}", version.trim());
    println!(
        "cargo:rustc-env=ML_TARGET={}",
        env::var("TARGET").expect("Cargo provides TARGET")
    );
    println!(
        "cargo:rustc-env=ML_PROFILE={}",
        env::var("PROFILE").expect("Cargo provides PROFILE")
    );
    println!(
        "cargo:rustc-env=ML_TARGET_FEATURES={}",
        env::var("CARGO_CFG_TARGET_FEATURE").unwrap_or_default()
    );
}
