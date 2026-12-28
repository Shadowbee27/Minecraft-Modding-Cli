use std::fmt;

use color_eyre::eyre::{Context, Result, eyre};
use reqwest::{StatusCode, blocking::Client};

use super::super::structs::VersionFile;
use crate::{
  config::mod_index::{ModMeta, ModSource::MODRINTH},
  mod_source::modrinth::MODRINTH_API_URL,
};

const API_EXT: &str = "v2/version_file/";

pub fn get_version_from_hash<T: fmt::Display>(
  hash: T,
  mod_meta: &mut ModMeta,
) -> Result<()> {
  let url = format!(
    "{}{}{}{}",
    MODRINTH_API_URL, API_EXT, hash, "?algorithm=sha512"
  );
  let resp = match Client::new().get(url).send() {
    Ok(resp) => resp,
    Err(e) => return Err(eyre!("Request to Modrinth-Api failed: {}", e.to_string())),
  };

  if resp.status() == StatusCode::OK {
    let resp_json = resp
      .json::<VersionFile>()
      .wrap_err("Failed to prase JSON. REPORT THIS TO THE DEVELOPER")?;
    mod_meta.loaders = resp_json.loaders;
    mod_meta.mc_versions = resp_json.game_versions;
    mod_meta.project_id = resp_json.project_id;
    mod_meta.source = MODRINTH;
    mod_meta.deps = resp_json.dependencies;
    mod_meta.version_id = resp_json.version_id;
  }

  Ok(())
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn v2_version_file() {
    get_version_from_hash(
      "72b0fcbe9d6d4bce3bc88d08ac0ee7c1df90c6b3",
      &mut ModMeta::default(),
    )
    .unwrap();
  }
}
