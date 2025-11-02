// file: curl.rs

//--------------------------------------------------------------------------------------------------

use std::process::Command;
use std::sync::LazyLock;

use regex::bytes;

use crate::datastructures::{Request, Response};
use crate::engines::HttpEngineImpl;
use crate::errors::HttpError;

//--------------------------------------------------------------------------------------------------

static RE_EOH: LazyLock<bytes::Regex> = LazyLock::new(|| bytes::Regex::new(r"\r\n\r\n").unwrap());

pub struct CurlEngine {}

impl CurlEngine {
    pub fn new() -> Self {
        CurlEngine {}
    }
}

impl HttpEngineImpl for CurlEngine {
    fn send(&self, req: &Request) -> Result<Response, HttpError> {
        let mut cmd = Command::new("curl-impersonate.sh");
        let cmd = cmd
            .arg(req.url.clone())
            .arg("--request")
            .arg(req.method.clone())
            .arg("--connect-timeout")
            .arg("30")
            .arg("--compressed")
            .arg("--include")
            .arg("--silent")
            .arg("--show-error");
        let output = match cmd.output() {
            Ok(output) => output.stdout,
            Err(error) => {
                return Err(HttpError::new(&format!("Curl error: {}", error)));
            }
        };
        let matched = RE_EOH
            .find(&output)
            .ok_or(HttpError::new("hublot could not parse cUrl output"))?;
        Ok(Response {
            bytes: output[matched.end()..].to_vec(),
        })
    }
}

//--------------------------------------------------------------------------------------------------
