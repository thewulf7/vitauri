use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    let frontend_dir = Path::new("frontend");
    let output_path = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR is set by Cargo"))
        .join("frontend-ir.json");

    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=frontend/compile.mjs");
    println!("cargo:rerun-if-changed=frontend/package.json");
    println!("cargo:rerun-if-changed=frontend/package-lock.json");
    println!("cargo:rerun-if-changed=static/frontend/app.tsx");
    println!("cargo:rerun-if-changed=static/frontend/vitauri-runtime.js");

    let npm = env::var("NPM").unwrap_or_else(|_| "npm".to_string());
    let status = Command::new(&npm)
        .current_dir(frontend_dir)
        .arg("run")
        .arg("build-ir")
        .arg("--")
        .arg("--out")
        .arg(&output_path)
        .status();

    match status {
        Ok(exit_status) if exit_status.success() => {}
        Ok(exit_status) => panic!(
            "frontend IR generation failed with status {}. Run `npm ci --prefix frontend` and try again.",
            exit_status
        ),
        Err(error) => panic!(
            "failed to run `{}` for frontend IR generation: {}. Install Node.js/npm and run `npm ci --prefix frontend`.",
            npm, error
        ),
    }
}