// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. See LICENSE. Adapted for the Servo backend only.
use std::{env,fs,path::PathBuf};
fn main(){
    assert!(cfg!(feature="servo") && !cfg!(feature="gecko"), "This snapshot supports the Servo backend only");
    let out=PathBuf::from(env::var_os("OUT_DIR").unwrap());
    for file in ["properties.rs","css-properties.html"] {
        let input = format!("generated/{file}");
        println!("cargo:rerun-if-changed={input}");
        fs::copy(&input,out.join(file)).unwrap();
    }
    println!("cargo:out_dir={}",out.display());
}
