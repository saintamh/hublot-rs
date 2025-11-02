// file: cache.rs

//--------------------------------------------------------------------------------------------------

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use hex;
use sha2::{Digest, Sha256};

use crate::config::ClientConfig;
use crate::datastructures::{Request, Response};

//--------------------------------------------------------------------------------------------------

pub struct Cache {
    root: PathBuf,
    max_age: Duration,
}

impl Cache {
    pub fn new(config: &ClientConfig) -> Self {
        Cache {
            root: Path::new(&config.cache_root).to_path_buf(),
            max_age: config.max_cache_age,
        }
    }

    pub fn get(&self, cache_file: &PathBuf) -> Option<Response> {
        if let Ok(metadata) = fs::metadata(cache_file) {
            if let Ok(mtime) = metadata.modified() {
                if mtime + self.max_age > SystemTime::now() {
                    // cache is fresh
                    return match fs::read(cache_file) {
                        Ok(bytes) => Some(Response { bytes }),
                        Err(_ignored) => None,
                    };
                }
            }
        }
        None
    }

    pub fn put(&self, cache_file: &PathBuf, response: &Response) -> Result<(), Box<dyn Error>> {
        if let Some(parent) = cache_file.parent() {
            if !parent.exists() {
                std::fs::create_dir_all(parent)?;
            }
        }
        fs::write(cache_file, &response.bytes)?;
        Ok(())
    }

    pub fn select_key(req: &Request) -> String {
        let mut data: Vec<u8> = req.url.as_bytes().into();
        if let Some(body) = &req.body {
            data.extend(body);
        }
        let digest = Sha256::digest(data);
        let hex_digest = hex::encode(&digest);
        hex_digest[..16].to_owned()
    }

    pub fn select_file(&self, key: &String) -> PathBuf {
        self.root.join(key)
    }
}

//--------------------------------------------------------------------------------------------------
