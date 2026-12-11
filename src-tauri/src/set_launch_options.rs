use std::path::Path;
use crate::commands::LaunchOptions;

pub fn resolve_launch_options(_exe: &Path, _game_id: &str) -> LaunchOptions {
    LaunchOptions {
        cmd: vec![],
        args: vec![],
        cwd: None,
        env: vec![],
    }
}

pub fn persist_launch_options(
    _exe: &Path,
    _game_id: &str,
    _cmd: Vec<String>,
    _args: Vec<String>,
    _cwd: Option<String>,
    _env: Vec<(String, String)>,
) -> Result<LaunchOptions, String> {
    Ok(LaunchOptions {
        cmd: vec![],
        args: vec![],
        cwd: None,
        env: vec![],
    })
}
