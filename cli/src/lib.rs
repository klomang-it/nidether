#![allow(clippy::arithmetic_side_effects)]
extern crate self as nidether_cli;

mod cli;
pub mod error;
pub mod extensions;
mod helpers;
mod imports;
mod matchers;
pub mod modules;
mod notifier;
pub mod result;
pub mod utils;
mod wizards;

pub use cli::{NidetherCli, Options, TerminalOptions, TerminalTarget, nidether_cli};
pub use workflow_terminal::Terminal;
