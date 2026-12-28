use color_eyre::eyre::{Context, Result, eyre};
use reqwest::Client;

use crate::mod_source::modrinth::structs::Project;

const API_URL: &str = "https://api.modrinth.com/v2/project";
pub async fn modrinth_get_project_info(id: &str, client: &Client) -> Result<Project> {
  Ok(
    match client.get(format!("{}/{}", API_URL, id)).send().await {
      Ok(resp) => resp,
      Err(e) => return Err(eyre!("Request to Modrinth-Api failed: {}", e.to_string())),
    }
    .json::<Project>()
    .await
    .wrap_err("Failed to prase JSON. REPORT THIS TO THE DEVELOPER")?,
  )
}

#[cfg(test)]
mod tests {
  use tokio::runtime::Runtime;

  use super::*;

  #[test]
  fn modrinth_api_project_info() {
    let runtime = Runtime::new().unwrap();
    // Check with fabric-api
    dbg!(
      runtime
        .block_on(modrinth_get_project_info("P7dR8mSH", &Client::new()))
        .unwrap()
    );
  }
}
