use serde::{Deserialize, Serialize};

use crate::config::mod_index::ReleaseType;

#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub struct LatestVersionRequestBody {
  pub version_types: Vec<ReleaseType>,
  pub game_versions: Vec<String>,
  pub loaders: Vec<String>,
}
