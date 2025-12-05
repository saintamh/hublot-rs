// file: http.rs

//--------------------------------------------------------------------------------------------------

use std::collections::HashMap;
use std::path::PathBuf;
use std::thread::sleep;
use std::time::{Duration, Instant};

use url::Url;

use crate::cache::Cache;
use crate::config::ClientConfig;
use crate::datastructures::headers::Headers;
use crate::datastructures::request::Request;
use crate::datastructures::response::Response;
use crate::engines::{self, HttpEngine, HttpEngineImpl};
use crate::errors::HublotError;

//--------------------------------------------------------------------------------------------------

struct RequestMetadata {
    cache_key: String,
    cache_file: PathBuf,
    hostname: String,
    courtesy_sleep: Duration,
}

fn print_log(request: &Request, meta: &RequestMetadata, loaded_from_cache: bool) -> () {
    println!(
        "[{}] {:^8} {}{}",
        meta.cache_key,
        if loaded_from_cache {
            "[cached]".to_owned()
        } else if meta.courtesy_sleep > Duration::from_millis(500) {
            format!("[{:.0}s]", meta.courtesy_sleep.as_secs_f32())
        } else {
            "".to_string()
        },
        request.url,
        match &request.body {
            Some(body) => format!(
                " [{} {} byte{}]",
                request.method,
                body.len(),
                if body.len() == 1 { "" } else { "s" },
            ),
            None => "".to_owned(),
        },
    );
}

//--------------------------------------------------------------------------------------------------

pub struct Client {
    config: ClientConfig,
    cache: Cache,
    engine: Box<dyn HttpEngineImpl>,
    last_request_per_hostname: HashMap<String, Instant>,
}

impl Client {
    pub fn new(config: ClientConfig) -> Self {
        let engine = config.engine.clone();
        let cache = Cache::new(&config);
        Client {
            config,
            cache,
            engine: match engine {
                HttpEngine::Curl => Box::new(engines::curl::CurlEngine::new()),
                HttpEngine::Reqwest => Box::new(engines::reqwest::ReqwestEngine::new()),
            },
            last_request_per_hostname: HashMap::new(),
        }
    }

    pub fn get(&mut self, url: &str) -> Result<Response, HublotError> {
        self.fetch(Request::get(url))
    }

    pub fn post(&mut self, url: &str, body: Vec<u8>) -> Result<Response, HublotError> {
        self.fetch(Request::post(url, body))
    }

    // Header prep
    //  - insert Content-Length if needed
    //  - insert cookies, eventually
    //
    // The updated headers should be visible in the cache file

    pub fn fetch(&mut self, mut request: Request) -> Result<Response, HublotError> {
        self.preprocess_request(&mut request);
        let meta = self.compile_metadata(&request)?;
        let cache_file = meta.cache_file.clone();
        let hostname = meta.hostname.clone();
        if !request.force_cache_stale {
            if let Some(response) = self.cache.get(&cache_file) {
                print_log(&request, &meta, true);
                return Ok(response);
            }
        }
        print_log(&request, &meta, false);
        sleep(meta.courtesy_sleep);
        let result = self.engine.send(request);
        self.last_request_per_hostname
            .insert(hostname, Instant::now());
        match result {
            Ok(mut response) => {
                self.postprocess_response(&mut response);
                self.cache.put(&cache_file, &response).map_err(|error| {
                    HublotError::new(&format!("Couldn't write to cache: {}", error))
                })?;
                Ok(response)
            }
            Err(error) => Err(HublotError {
                message: error.to_string(),
            }),
        }
    }

    fn preprocess_request(&self, request: &mut Request) {
        if let Some(body) = &request.body {
            self.fill_in_content_length(&mut request.headers, &body);
        }
    }

    fn postprocess_response(&self, response: &mut Response) {
        self.fill_in_content_length(&mut response.headers, &response.body);
    }

    fn fill_in_content_length(&self, headers: &mut Headers, body: &Vec<u8>) {
        if !headers.contains_key("Content-Length") {
            headers.insert("Content-Length", &body.len().to_string());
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

    fn compile_metadata<'a>(&self, request: &Request) -> Result<RequestMetadata, HublotError> {
        let cache_key = Cache::select_key(request);
        let cache_file = self.cache.select_file(&cache_key);
        let parsed_url = Url::parse(&request.url)
            .map_err(|error| HublotError::new(&format!("Couldn't parse URL: {}", error)))?;
        let hostname = parsed_url.host_str().unwrap().to_owned();
        let courtesy_sleep = self.select_courtesy_sleep(&hostname);
        Ok(RequestMetadata {
            cache_key,
            cache_file,
            hostname,
            courtesy_sleep,
        })
    }
}

//--------------------------------------------------------------------------------------------------
