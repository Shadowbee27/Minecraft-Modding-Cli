use std::fmt::Display;

use modrinth_api::types::{VersionDependency, VersionDependencyDependencyType};
use serde::{Deserialize, Serialize};

use crate::config::mod_index::ReleaseType;

#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub struct LatestVersionRequestBody {
  pub version_types: Vec<ReleaseType>,
  pub game_versions: Vec<String>,
  pub loaders: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub struct License {
  id: String,
  name: String,
  url: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub enum ProjectStatus {
  #[serde(rename(deserialize = "approved", serialize = "approved"))]
  Approved,
  #[serde(rename(deserialize = "archived", serialize = "archived"))]
  Archived,
  #[serde(rename(deserialize = "unlisted", serialize = "unlisted"))]
  Unlisted,
  #[serde(rename(deserialize = "private", serialize = "private"))]
  Private,
  #[serde(rename(deserialize = "draft", serialize = "draft"))]
  Draft,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize, Serialize, Default)]
pub enum SearchIndex {
  #[default]
  #[serde(rename(deserialize = "relevance", serialize = "relevance"))]
  Relevance,
  #[serde(rename(deserialize = "downloads", serialize = "downloads"))]
  Downloads,
  #[serde(rename(deserialize = "follows", serialize = "follows"))]
  Follows,
  #[serde(rename(deserialize = "newest", serialize = "newest"))]
  Newest,
  #[serde(rename(deserialize = "updated", serialize = "updated"))]
  Updated,
}

impl Display for SearchIndex {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    match self {
      SearchIndex::Relevance => write!(f, "relevance"),
      SearchIndex::Downloads => write!(f, "downloads"),
      SearchIndex::Follows => write!(f, "follows"),
      SearchIndex::Newest => write!(f, "newest"),
      SearchIndex::Updated => write!(f, "updated"),
    }
  }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub struct Deps {
  pub version_id: Option<String>,
  pub project_id: Option<String>,
  pub file_name: Option<String>,
  pub dependency_type: DepsType,
}

impl From<&VersionDependency> for Deps {
  fn from(value: &VersionDependency) -> Self {
    let value = value.clone();
    Self {
      version_id: value.version_id,
      project_id: value.project_id,
      file_name: value.file_name,
      dependency_type: value.dependency_type.into(),
    }
  }
}

#[derive(
  Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord, Hash,
)]
pub enum DepsType {
  #[serde(rename(deserialize = "required", serialize = "required"))]
  Required,
  #[serde(rename(deserialize = "optional", serialize = "optional"))]
  Optional,
  #[serde(rename(deserialize = "incompatible", serialize = "incompatible"))]
  Incompatible,
  #[serde(rename(deserialize = "embedded", serialize = "embedded"))]
  Embedded,
}

impl From<VersionDependencyDependencyType> for DepsType {
  fn from(value: VersionDependencyDependencyType) -> Self {
    match value {
      VersionDependencyDependencyType::Required => DepsType::Required,
      VersionDependencyDependencyType::Optional => DepsType::Optional,
      VersionDependencyDependencyType::Incompatible => DepsType::Incompatible,
      VersionDependencyDependencyType::Embedded => DepsType::Embedded,
    }
  }
}
