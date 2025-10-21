// file: http.rs

// A thin wrapper around reqwest that adds:
//  * logging
//  * transparent disk caching
//  * courtesy sleep between requests to the same host

//--------------------------------------------------------------------------------------------------

use std::collections::HashMap;
use std::path::PathBuf;
use std::thread::sleep;
use std::time::{Duration, Instant};

use reqwest;
use url::Url;

mod cache;
mod config;
mod datastructures;
mod errors;

use cache::Cache;
pub use config::ClientConfig;
pub use datastructures::{Request, Response};
pub use errors::HttpError;

//--------------------------------------------------------------------------------------------------

struct PreparedRequest<'a> {
    req: &'a Request,
    cache_key: String,
    cache_file: PathBuf,
    hostname: String,
    courtesy_sleep: Duration,
}

impl PreparedRequest<'_> {
    fn print_log(&self, loaded_from_cache: bool) -> () {
        println!(
            "[{}] {:^8} {}{}",
            self.cache_key,
            if loaded_from_cache {
                "[cached]".to_owned()
            } else if self.courtesy_sleep > Duration::from_millis(500) {
                format!("[{:.0}s]", self.courtesy_sleep.as_secs_f32())
            } else {
                "".to_string()
            },
            self.req.url,
            match &self.req.body {
                Some(body) => format!(
                    " [{} {} byte{}]",
                    self.req.method,
                    body.len(),
                    if body.len() == 1 { "" } else { "s" },
                ),
                None => "".to_owned(),
            },
        );
    }
}

//--------------------------------------------------------------------------------------------------

pub struct Client {
    config: ClientConfig,
    cache: Cache,
    client: reqwest::blocking::Client,
    last_request_per_hostname: HashMap<String, Instant>,
}

impl Client {
    pub fn new(config: ClientConfig) -> Self {
        let cache = Cache::new(&config);
        Client {
            config,
            cache,
            client: reqwest::blocking::Client::builder()
                .timeout(Duration::from_secs(60 * 10))
                .build()
                .unwrap(),
            last_request_per_hostname: HashMap::new(),
        }
    }

    pub fn get(&mut self, url: &str) -> Result<Response, HttpError> {
        self.fetch(&Request::get(url))
    }

    pub fn post(&mut self, url: &str, body: Vec<u8>) -> Result<Response, HttpError> {
        self.fetch(&Request::post(url, body))
    }

    pub fn fetch(&mut self, req: &Request) -> Result<Response, HttpError> {
        let preq = self.prepare_request(req);
        if !preq.req.force_cache_stale {
            if let Some(response) = self.cache.get(&preq.cache_file) {
                preq.print_log(true);
                return Ok(response);
            }
        }
        preq.print_log(false);
        sleep(preq.courtesy_sleep);
        let result = self.send(req);
        self.last_request_per_hostname
            .insert(preq.hostname.clone(), Instant::now());
        match result {
            Ok(response) => {
                self.cache.put(&preq.cache_file, &response);
                Ok(response)
            }
            Err(error) => Err(HttpError {
                message: error.to_string(),
            }),
        }
    }

    fn send(&self, req: &Request) -> Result<Response, HttpError> {
        let mut r = self.client.post(&req.url);
        if let Some(body) = &req.body {
            r = r.body(body.clone())
        }
        match r.send() {
            Ok(res) => {
                if let Ok(bytes) = res.bytes() {
                    let bytes: Vec<u8> = bytes.into();
                    Ok(Response { bytes })
                } else {
                    Err(HttpError {
                        message: "No HTTP error but no response data?".to_string(),
                    })
                }
            }
            Err(error) => Err(HttpError {
                message: error.to_string(),
            }),
        }
    }

    fn select_courtesy_sleep(&self, hostname: &str) -> Duration {
        if let Some(last) = self.last_request_per_hostname.get(hostname) {
            let elapsed = last.elapsed();
            let delay = self.config.courtesy_sleep.saturating_sub(elapsed);
            delay
        } else {
            Duration::ZERO
        }
    }

    fn prepare_request<'a>(&self, req: &'a Request) -> PreparedRequest<'a> {
        let cache_key = Cache::select_key(req);
        let cache_file = self.cache.select_file(&cache_key);
        let parsed_url = Url::parse(&req.url).unwrap();
        let hostname = parsed_url.host_str().unwrap().to_owned();
        let courtesy_sleep = self.select_courtesy_sleep(&hostname);
        PreparedRequest {
            req,
            cache_key,
            cache_file,
            hostname,
            courtesy_sleep,
        }
    }
}

//--------------------------------------------------------------------------------------------------
