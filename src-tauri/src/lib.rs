pub mod commands;
pub mod core;

use std::sync::atomic::AtomicBool;

pub static QUITTING: AtomicBool = AtomicBool::new(false);

#[cfg(feature = "gui")]
mod desktop;
#[cfg(feature = "gui")]
pub use desktop::*;
