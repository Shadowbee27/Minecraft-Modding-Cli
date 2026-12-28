use color_eyre::eyre::Result;
use reqwest::Client;

use crate::mod_source::modrinth::structs::UserInfo;

const API_URL: &str = "https://api.modrinth.com/v2/user";
pub async fn modrinth_get_user(id: &str, client: &Client) -> Result<UserInfo> {
  Ok(
    client
      .get(format!("{}/{}", API_URL, id))
      .send()
      .await?
      .json::<UserInfo>()
      .await?,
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
