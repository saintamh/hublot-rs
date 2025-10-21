// file: datastructures.rs

//--------------------------------------------------------------------------------------------------

pub struct Request {
    pub method: String,
    pub url: String,
    pub body: Option<Vec<u8>>,
    pub force_cache_stale: bool,
}

impl Request {
    pub fn get(url: &str) -> Self {
        Request {
            method: "GET".to_owned(),
            url: url.to_owned(),
            body: None,
            force_cache_stale: false,
        }
    }

    pub fn post(url: &str, body: Vec<u8>) -> Self {
        Request {
            method: "POST".to_owned(),
            url: url.to_owned(),
            body: Some(body),
            force_cache_stale: false,
        }
    }
}

//--------------------------------------------------------------------------------------------------

pub struct Response {
    // status_code: u16,
    // reason: Option<String>,
    pub bytes: Vec<u8>,
}

impl Response {
    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.bytes).to_string()
    }
}

//--------------------------------------------------------------------------------------------------
