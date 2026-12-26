// Puts the icon inside the exe (only with the GNU tool chain, which has windres).
use std::{env, fs, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") || env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("gnu") {
        return;
    }
    let out = env::var("OUT_DIR").unwrap();
    let rc = format!("{out}/icon.rc");
    let obj = format!("{out}/icon.o");
    fs::write(&rc, "1 ICON \"assets/icon.ico\"\n").unwrap();
    let tool = if cfg!(windows) { "windres" } else { "x86_64-w64-mingw32-windres" };
    if Command::new(tool).args(["-I", ".", &rc, &obj]).status().is_ok_and(|s| s.success()) {
        println!("cargo:rustc-link-arg-bins={obj}");
    }
}
