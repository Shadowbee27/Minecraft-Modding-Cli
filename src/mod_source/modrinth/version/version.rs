use color_eyre::eyre::{Context, Result, eyre};
use reqwest::Client;

use crate::mod_source::modrinth::structs::ModrinthVersionInfo;

const API_URL: &str = "https://api.modrinth.com/v2/version";

pub async fn modrinth_get_version_info(
  id: &str,
  client: &Client,
) -> Result<ModrinthVersionInfo> {
  Ok(
    match client.get(format!("{}/{}", API_URL, id)).send().await {
      Ok(v) => v,
      Err(e) => return Err(eyre!("Request to Modrinth-Api failed: {}", e.to_string())),
    }
    .json::<ModrinthVersionInfo>()
    .await
    .wrap_err("Failed to prase JSON. REPORT THIS TO THE DEVELOPER!")?,
  )
}

#[cfg(test)]
mod tests {
  use tokio::runtime::Runtime;

  use super::*;

  #[test]
  fn modrinth_api_version_info() {
    let runtime = Runtime::new().unwrap();
    // Check with fabric-api 0.170.1+26.4.1
    dbg!(
      runtime
        .block_on(modrinth_get_version_info("PBs6hru1", &Client::new()))
        .unwrap()
    );
  }
}
