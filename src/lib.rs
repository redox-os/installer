#[macro_use]
extern crate serde_derive;

#[cfg(feature = "cli")]
pub mod cli;
mod config;
#[cfg(feature = "installer")]
mod disk_wrapper;
#[cfg(feature = "installer")]
mod installer;
#[cfg(feature = "cli")]
pub mod sys;
#[cfg(feature = "installer")]
pub use crate::installer::*;

pub use crate::config::file::format_bytes;
pub use crate::config::file::FileConfig;
pub use crate::config::package::PackageConfig;
pub use crate::config::Config;
