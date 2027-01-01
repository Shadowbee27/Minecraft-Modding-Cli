use std::{
  fs::{self, create_dir_all, exists},
  path::PathBuf,
};

use color_eyre::{Result, eyre::Ok};
use modrinth_api::types::VersionVersionType;
use semver::Version;
use serde::{Deserialize, Serialize};

use crate::mod_source::shared::{Deps, LatestVersionRequestBody};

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

impl From<VersionVersionType> for ReleaseType {
  fn from(value: VersionVersionType) -> Self {
    match value {
      VersionVersionType::Release => ReleaseType::RELEASE,
      VersionVersionType::Beta => ReleaseType::BETA,
      VersionVersionType::Alpha => ReleaseType::ALPHA,
    }
  }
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

#[derive(
  Debug, Clone, Copy, Serialize, Deserialize, Default, PartialEq, Eq, PartialOrd, Ord,
)]
pub enum ModSource {
  MODRINTH,
  // CURSEFORGE,
  #[default]
  UNKNOWN,
}

impl ModMeta {
  pub fn from_modrinth_api_version(
    response: modrinth_api::types::Version,
    hash: String,
  ) -> ModMeta {
    ModMeta {
      version_id: response.id,
      source: ModSource::MODRINTH,
      hash,
      project_id: response.project_id,
      loaders: response.loaders,
      mc_versions: response.game_versions,
      deps: response.dependencies.iter().map(|dep| dep.into()).collect(),
      release_type: Some(response.version_type.into()),
    }
  }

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
