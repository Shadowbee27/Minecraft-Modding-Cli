use std::{
  fs::{DirEntry, File, read_dir},
  io::{BufReader, Read},
  time::Instant,
};

use color_eyre::Result;
use modrinth_api::{Client, types::GetLatestVersionFromHashAlgorithm};
use rayon::iter::{IntoParallelRefIterator, ParallelIterator};
use sha2::{Digest, Sha512};
use tokio::runtime::Runtime;

use crate::{
  config::mod_index::{ModMeta, ModsIndex},
  debug,
  mod_source::ModSource,
  tui::dialogs::mod_source::preferred_mod_source,
};

pub fn index_mods(index: &mut ModsIndex) -> Result<()> {
  debug!(&index);
  let files = read_dir(&index.path)?;

  let mut jars: Vec<DirEntry> = Vec::new();

  for file in files {
    if let Ok(f) = file
      && f.path().extension().unwrap_or_default().to_str() == Some("jar")
    {
      jars.push(f);
    }
  }

  if jars.is_empty() {
    return Ok(());
  }

  let mod_source = preferred_mod_source()?;

  let time = Instant::now();

  let client = Client::new("v2/version_file/").unwrap();
  let rt = Runtime::new().unwrap();

  let mod_meta_vec: Vec<ModMeta> = jars
    .par_iter()
    .map(|j| {
      let mut mod_meta = ModMeta::default();
      let path = j.path();
      mod_meta.hash = get_sha256(path).unwrap();

      if mod_source == ModSource::MODRINTH {
        rt.block_on(
          client
            .get_latest_version_from_hash()
            .algorithm(GetLatestVersionFromHashAlgorithm::Sha512)
            .hash(mod_meta.hash.clone())
            .send(),
        )
        .unwrap();
      }

      mod_meta
    })
    .collect();

  debug!(time.elapsed());

  index.mod_meta = Some(mod_meta_vec);
  Ok(())
}

fn get_sha256<T: std::marker::Send + std::convert::AsRef<std::path::Path>>(
  path: T,
) -> Result<String> {
  let file = File::open(path)?;
  let mut reader = BufReader::new(file);

  let mut buffer = [0u8];

  let mut hasher = Sha512::new();

  loop {
    let bytes_read = reader.read(&mut buffer)?;

    if bytes_read == 0 {
      break;
    }

    hasher.update(&buffer[..bytes_read]);
  }

  let hash = hasher.finalize();
  Ok(hex::encode(hash))
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_hash() {
    assert_eq!(
      get_sha256("../../LICENSE").unwrap(),
      "2a2ed9c46fe8a905f4698e463c69dadfff277a54cd6befa0d485b47754d5910f2d6f305495df331513c9fe83ced67ce3f72c6563612c30fae46f5f9b4f8efb57"
    );
  }
}
