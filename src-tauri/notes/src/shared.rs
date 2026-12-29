//! A project that several people work on, as its files are here. The cloud copy says what's right, and every PC follows it
//! (copy/src/shared): this puts there's in its place here, together with what was changed here meanwhile. So nothing that
//! anyone typed is lost, whoever was first.

mod lines;
mod merge;
pub mod place;
mod take;

pub use merge::is_only_the_place;
pub use take::words;
