// file: datastructures/request.rs

//--------------------------------------------------------------------------------------------------

use super::headers::Headers;

//--------------------------------------------------------------------------------------------------

#[derive(Debug, PartialEq)]
pub struct Request {
    pub method: String,
    pub url: String,
    pub headers: Headers,
    pub body: Option<Vec<u8>>,
    pub force_cache_stale: bool,
}

impl Request {
    pub fn get(url: &str) -> Self {
        Request {
            method: "GET".to_owned(),
            url: url.to_owned(),
            headers: Headers::new(),
            body: None,
            force_cache_stale: false,
        }
    }

    pub fn post(url: &str, body: Vec<u8>) -> Self {
        Request {
            method: "POST".to_owned(),
            url: url.to_owned(),
            headers: Headers::new(),
            body: Some(body),
            force_cache_stale: false,
        }
    }
}

//--------------------------------------------------------------------------------------------------
