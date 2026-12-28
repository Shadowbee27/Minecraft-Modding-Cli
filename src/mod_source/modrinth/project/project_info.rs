use color_eyre::eyre::Result;
use reqwest::Client;

use crate::mod_source::modrinth::structs::Project;

const API_URL: &str = "https://api.modrinth.com/v2/project";
pub async fn modrinth_get_project_info(id: &str, client: &Client) -> Result<Project> {
  Ok(
    client
      .get(format!("{}/{}", API_URL, id))
      .send()
      .await?
      .json::<Project>()
      .await?,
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
