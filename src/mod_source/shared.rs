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
