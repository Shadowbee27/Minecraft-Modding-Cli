use serde::{Deserialize, Serialize};

use crate::software::McVersion;

#[derive(Debug, Clone, Deserialize)]
pub struct VersionFile {
  pub game_versions: Vec<String>,
  pub loaders: Vec<String>,

  #[serde(rename(deserialize = "id"))]
  pub version_id: String,

  pub project_id: String,
  pub dependencies: Vec<Deps>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Deps {
  pub version_id: Option<String>,
  pub project_id: Option<String>,
  pub file_name: Option<String>,
  pub dependency_type: DepsType,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord)]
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

#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub struct UpdateRequest {
  pub downloads: u64,
  pub date_published: String,
  pub author_id: String,
  pub project_id: String,
  #[serde(rename(deserialize = "id", serialize = "id"))]
  pub version_id: String,
  pub loaders: Vec<String>,
  pub game_versions: Vec<McVersion>,
  pub changelog: String,
  pub version_number: String,
  #[serde(rename(deserialize = "name", serialize = "name"))]
  pub version_name: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub struct UpdateResponse {}
