use std::{path::PathBuf, process::Command};

use color_eyre::Result;

pub mod java_manager;
pub mod maven;
pub mod reqwest;
pub mod safe_delete;

pub fn get_current_full_dir() -> Result<PathBuf> {
  let mut cmd = Command::new("pwd");
  Ok(PathBuf::from(
    String::from_utf8(cmd.output()?.stdout)?.replace("\n", ""),
  ))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Arch {
  X64,
  X32,
}
