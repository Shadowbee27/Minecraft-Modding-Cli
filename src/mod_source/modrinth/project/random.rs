use color_eyre::eyre::Result;
use reqwest::Client;
use serde_json::from_str;

use crate::{debug, mod_source::modrinth::structs::Project};

const API_URL: &str = "https://api.modrinth.com/v2/projects_random";
pub async fn modrinth_get_random_projects(
  count: u64,
  client: &Client,
) -> Result<Vec<Project>> {
  let resp = client
    .get(format!("{}?count={}", API_URL, count))
    .send()
    .await?
    .text()
    .await?;

  debug!(&resp);

  Ok(from_str::<Vec<Project>>(&resp)?)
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
