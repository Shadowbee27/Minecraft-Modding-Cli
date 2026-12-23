use color_eyre::Result;
use color_eyre::eyre::Ok;
use semver::Version;
use serde::{Deserialize, Serialize};
use std::{
  fs::{self, create_dir_all, exists},
  path::PathBuf,
};

use crate::mod_source::{modrinth::structs::Deps, shared::LatestVersionRequestBody};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModsIndex {
  pub path: PathBuf,
  pub version: Version,
  pub mod_meta: Option<Vec<ModMeta>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ModMeta {
  #[serde(default)]
  pub version_id: String,
  pub source: ModSource,
  pub hash: String,
  pub project_id: String,
  pub loaders: Vec<String>,
  pub mc_versions: Vec<String>,
  #[serde(default)]
  pub deps: Vec<Deps>,
  pub release_type: Option<ReleaseType>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize, Serialize, Default)]
pub enum ReleaseType {
  #[serde(rename(deserialize = "release", serialize = "release"))]
  RELEASE,
  #[serde(rename(deserialize = "beta", serialize = "beta"))]
  #[default]
  BETA,
  #[serde(rename(deserialize = "alpha", serialize = "alpha"))]
  ALPHA,
}

impl ReleaseType {
  /// Creates a vec of all applying Release Channels (ALPHA -> ALPHA, Beta, Release)
  pub fn to_vec(self) -> Vec<ReleaseType> {
    match self {
      ReleaseType::RELEASE => vec![Self::RELEASE],
      ReleaseType::BETA => vec![Self::BETA, Self::RELEASE],
      ReleaseType::ALPHA => vec![Self::ALPHA, Self::BETA, Self::RELEASE],
    }
  }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum ModSource {
  MODRINTH,
  // CURSEFORGE,
  #[default]
  UNKNOWN,
}

impl ModMeta {
  pub fn to_request_parmemeters(
    self,
    release_channel: Vec<ReleaseType>,
  ) -> LatestVersionRequestBody {
    LatestVersionRequestBody {
      version_types: release_channel,
      game_versions: self.mc_versions,
      loaders: self.loaders,
    }
  }
}

impl ModsIndex {
  pub fn new(folder: PathBuf) -> Result<ModsIndex> {
    let mut index = ModsIndex {
      path: folder.clone(),
      ..Default::default()
    };

    if !exists(&folder)? {
      create_dir_all(folder)?;
    }

    index.write_conf()?;
    Ok(index)
  }

  /// This expects the folder to exist
  pub fn write_conf(&mut self) -> Result<()> {
    let path = self.path.join(".mcmc-index/");
    if !self.path.is_empty() {
      self.path = self.path.canonicalize().unwrap();
    }
    if !exists(&path)? {
      fs::create_dir_all(&path)?;
    }

    fs::write(path.join("mods.json"), serde_json::to_string(self)?)?;
    Ok(())
  }
}

impl Default for ModsIndex {
  fn default() -> Self {
    ModsIndex {
      path: PathBuf::new(),
      mod_meta: None,
      version: Version::parse("0.0.0").unwrap(),
    }
  }
}
