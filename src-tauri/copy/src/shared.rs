//! A project that several people work on. For it, what's in the cloud copy of whoever shares it is what counts, and every
//! PC follows that: it takes what's new there, and sends what was changed here. Where both changed something, both changes
//! stay (notes/src/shared.rs). The server's side is in cloud/src/shared.ts.

mod asks;
mod follow;
mod here;
mod link;
mod outbox;
mod seen;
mod send;
mod take;
mod together;

pub use asks::{About, Invitation, Invited, Joined, Lock, Member, Person};
pub use follow::{Following, Now, OfProject, Shares};
pub use link::{Link, to_send};
pub use together::{Together, settle_in, settle_out};
