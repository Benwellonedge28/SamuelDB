//! Ordinary entry is refusal-only; no external archive is opened.
#![forbid(unsafe_code)]
#[cfg(all(test, feature = "u1-f"))]
mod reader;
fn main() -> std::process::ExitCode {
    eprintln!("archive verification unavailable for external sources");
    std::process::ExitCode::FAILURE
}
