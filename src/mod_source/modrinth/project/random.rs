use color_eyre::eyre::{Context, Result, eyre};
use reqwest::Client;

use crate::mod_source::modrinth::structs::Project;

const API_URL: &str = "https://api.modrinth.com/v2/projects_random";
pub async fn modrinth_get_random_projects(
  count: u64,
  client: &Client,
) -> Result<Vec<Project>> {
  Ok(
    match client
      .get(format!("{}?count={}", API_URL, count))
      .send()
      .await
    {
      Ok(v) => v,
      Err(e) => return Err(eyre!("Request to Modrinth-Api failed: {}", e.to_string())),
    }
    .json::<Vec<Project>>()
    .await
    .wrap_err("Failed to prase JSON. REPORT THIS TO THE DEVELOPER")?,
  )
}

#[cfg(test)]
mod tests {
  use tokio::runtime::Runtime;

  use super::*;

  #[test]
  fn modrinth_api_random_project() {
    let runtime = Runtime::new().unwrap();
    dbg!(
      runtime
        .block_on(modrinth_get_random_projects(1, &Client::new()))
        .unwrap()
    );
  }

  #[test]
  fn modrinth_api_random_projects() {
    let runtime = Runtime::new().unwrap();
    dbg!(
      runtime
        .block_on(modrinth_get_random_projects(10, &Client::new()))
        .unwrap()
    );
  }
}
