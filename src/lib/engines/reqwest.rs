// file: engines/reqwest.rs

//--------------------------------------------------------------------------------------------------

use std::time::Duration;

use reqwest;

use crate::datastructures::headers::Headers;
use crate::datastructures::request::Request;
use crate::datastructures::response::Response;
use crate::engines::HttpEngineImpl;
use crate::errors::HublotError;

//--------------------------------------------------------------------------------------------------

pub struct ReqwestEngine {
    client: reqwest::blocking::Client,
}

impl ReqwestEngine {
    pub fn new() -> ReqwestEngine {
        ReqwestEngine {
            client: reqwest::blocking::Client::builder()
                .timeout(Duration::from_secs(60 * 10))
                .build()
                .unwrap(),
        }
    }
}

impl HttpEngineImpl for ReqwestEngine {
    fn send(&self, request: Request) -> Result<Response, HublotError> {
        let mut r = self.client.post(&request.url);
        if let Some(body) = &request.body {
            r = r.body(body.clone())
        }
        match r.send() {
            Ok(response) => Ok(Response {
                request,
                status_code: response.status().as_u16(),
                http_version: Some(format!("{:?}", response.version())),
                headers: get_headers(&response),
                body: get_body(response)?,
            }),
            Err(error) => Err(HublotError {
                message: error.to_string(),
            }),
        }
    }
}

fn get_headers(response: &reqwest::blocking::Response) -> Headers {
    let mut headers = Headers::new();
    for (key, value) in response.headers() {
        if let Ok(value) = value.to_str() {
            headers.insert(key.as_str(), value);
        } else {
            eprintln!("Dropping header {} whose value could not be decoded", key);
        }
    }
    headers
}

fn get_body(response: reqwest::blocking::Response) -> Result<Vec<u8>, HublotError> {
    match response.bytes() {
        Ok(bytes) => Ok(bytes.into()),
        Err(error) => Err(HublotError {
            message: format!("Couldn't read response body: {}", error.to_string()),
        }),
    }
}

//--------------------------------------------------------------------------------------------------
