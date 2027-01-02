//! The cloud copy, from this computer's side: puts a server in the person's own Cloudflare account, sends it the notes of
//! the projects they turned on, and does here what an AI did there. The server itself is in cloud/, beside src-tauri.

pub mod cloudflare;
mod done_here;
mod kept;
mod key;
pub mod phones;
mod problem;
pub mod round;
pub mod server;
pub mod shared;
mod turn_off;
pub mod update;
pub mod version;
pub mod what;

pub use kept::Kept;
/// What nobody can guess: what a Dogear shows where someone shares a project with it.
pub use key::secret;
pub use problem::{Problem, Result};
pub use turn_off::turn_off;
