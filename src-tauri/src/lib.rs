use std::path::{Path, PathBuf};

pub mod bridge;
pub mod commands;
pub mod covers;
pub mod rom_covers;
pub mod db;
pub mod downloads;
pub mod integrations;
pub mod log;
pub mod procs;
pub mod scanners;
pub mod set_launch_options;
pub mod settings;
pub mod util;

pub use bridge::*;
pub use commands::*;
pub use util::launch_game;
pub use util::shell_exec_folder_with_parent;
pub use util::shell_exec_with_parent;

pub fn app_dir() -> PathBuf {
    util::app_dir()
}

pub fn app_image_dir(p: &Path) -> PathBuf {
    util::app_image_dir(&p.to_path_buf())
}
