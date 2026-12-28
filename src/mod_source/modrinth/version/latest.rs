use color_eyre::{Result, eyre::eyre};
use reqwest::{Client, StatusCode};
use serde_json::from_str;

use crate::{
  config::mod_index::{ModMeta, ReleaseType},
  mod_source::modrinth::structs::UpdateRequest,
};

// https://docs.modrinth.com/api/operations/getlatestversionfromhash/
pub async fn get_latest_version(
  mod_meta: ModMeta,
  client: Client,
  release_channel: Vec<ReleaseType>,
) -> Result<Option<UpdateRequest>> {
  let response = match client
    .post(format!(
      "https://api.modrinth.com/v2/version_file/{}/update?algorithm=sha512",
      &mod_meta.hash
    ))
    .json(&mod_meta.to_request_parmemeters(release_channel))
    .send()
    .await
  {
    Ok(v) => v,
    Err(e) => return Err(eyre!("Request to Modrinth-Api failed: {}", e.to_string())),
  };
  match response.status() {
    StatusCode::BAD_REQUEST => {
      return Err(eyre!(
        "400 Bad Request, this shouldn't happen please report it!"
      ));
    }
    StatusCode::NOT_FOUND => {
      return Ok(None);
    }
    StatusCode::OK => {
      return Ok(Some(from_str::<UpdateRequest>(&response.text().await?)?));
    }
    _ => unreachable!(),
  }
}

#[cfg(test)]
mod tests {
  use reqwest::Client;
  use tokio::runtime::Runtime;

  use super::*;
  use crate::config::mod_index::ReleaseType;

  #[test]
  fn get_latest_version_test() {
    let mod_meta = ModMeta {
        version_id: "2xQdCMyG".to_string(),
        source: crate::config::mod_index::ModSource::MODRINTH,
        hash: "2da85c071c854223cc30c8e46794391b77e53f28ecdbbde59dc83b3dbbdfc74be9e68da9ed464e7f98b4361033899ba4f681ebff1f35edc2c60e599a59796f1c".to_string(),
        project_id: "9s6osm5g".to_string(),
        loaders: vec!["fabric".to_string()],
        mc_versions: vec!["1.20.1".to_string()],
        release_type: Some(ReleaseType::RELEASE),
        deps: vec![],
    };
    let client = Client::new();
    let rt = Runtime::new().unwrap();
    rt.block_on(get_latest_version(
      mod_meta,
      client,
      ReleaseType::ALPHA.to_vec(),
    ))
    .unwrap();
  }
}
