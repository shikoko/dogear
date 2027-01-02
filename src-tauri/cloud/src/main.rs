//! Answers one message from an AI, or what your iPhone asks, in the cloud copy's server (cloud/src/tools.ts beside src-tauri).
//! The server gives it on standard input, with the notes as files in memory, and gets the answer on standard output.

use std::io;
use std::path::PathBuf;
use std::process::ExitCode;

use dogear_notes::error::Result;
use dogear_notes::mcp::cloud;
use dogear_notes::phone;
use serde_json::Value;

/// Where the server puts the notes.
const NOTES: &str = "/notes";

fn answer() -> Result<()> {
    let question: Value = serde_json::from_reader(io::stdin().lock())?;
    let (notes, out) = (PathBuf::from(NOTES), io::stdout().lock());
    Ok(match question.get("phone") {
        Some(asked) => serde_json::to_writer(out, &phone::answer(notes, serde_json::from_value(asked.clone())?)?),
        None => serde_json::to_writer(out, &cloud::answer(notes, serde_json::from_value(question)?)?),
    }?)
}

fn main() -> ExitCode {
    match answer() {
        Ok(()) => ExitCode::SUCCESS,
        Err(problem) => {
            eprintln!("{problem}");
            ExitCode::FAILURE
        }
    }
}
