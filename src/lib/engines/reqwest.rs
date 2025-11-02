// file: engines/reqwest.rs

//--------------------------------------------------------------------------------------------------

use std::time::Duration;

use reqwest;

use crate::datastructures::{Request, Response};
use crate::engines::HttpEngineImpl;
use crate::errors::HttpError;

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
}

//--------------------------------------------------------------------------------------------------
