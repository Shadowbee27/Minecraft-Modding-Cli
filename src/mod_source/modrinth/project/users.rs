use color_eyre::eyre::{Context, Result, eyre};
use reqwest::Client;

use crate::mod_source::modrinth::structs::UserInfo;

const API_URL: &str = "https://api.modrinth.com/v2/user";
pub async fn modrinth_get_user(id: &str, client: &Client) -> Result<UserInfo> {
  Ok(
    match client.get(format!("{}/{}", API_URL, id)).send().await {
      Ok(resp) => resp,
      Err(e) => return Err(eyre!("Request to Modrinth-Api failed: {}", e.to_string())),
    }
    .json::<UserInfo>()
    .await
    .wrap_err("Failed to prase JSON. REPORT THIS TO THE DEVELOPER")?,
  )
}

#[cfg(test)]
mod tests {
  use tokio::runtime::Runtime;

  use super::*;

  #[test]
  fn modrinth_api_user() {
    let runtime = Runtime::new().unwrap();
    dbg!(
      runtime
        .block_on(modrinth_get_user("modmuss50", &Client::new()))
        .unwrap()
    );
  }
}
