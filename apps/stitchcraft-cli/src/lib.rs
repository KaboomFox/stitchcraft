//! The `stitch` command line as a library: its grammar ([`cli`]), its subcommands ([`commands`]), safe file
//! writing ([`files`]), pictures traced by VectorCraft's command line ([`trace`]), their subjects cut
//! out ([`subject`]) and photos laid in a few colours of their own ([`photo`]) first.
//!
//! The binary (`src/main.rs`) only parses arguments and prints; everything else lives here so the
//! subcommands are tested without a terminal, and so `cargo xtask docs` can generate the command-line
//! reference from the same definition users run.
#![forbid(unsafe_code)]
// An app, not a library crate: the command line reads and writes files and its environment, which
// `clippy.toml` keeps out of library crates. Its geometry is the engine's.
#![allow(clippy::disallowed_methods)]

pub mod aside;
pub mod cli;
pub mod colours;
pub mod commands;
pub mod craft_fonts;
pub mod files;
pub mod fonts;
pub mod guide;
pub mod join;
pub mod keep;
pub mod param_schema;
pub mod patch;
pub mod phone;
pub mod photo;
pub mod resize;
pub mod rethread;
pub mod subject;
pub mod text;
pub mod trace;
