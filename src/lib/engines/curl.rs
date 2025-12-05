// file: curl.rs

//--------------------------------------------------------------------------------------------------

use std::process::Command;
use std::sync::LazyLock;

use regex::bytes;

use crate::datastructures::headers::Headers;
use crate::datastructures::request::Request;
use crate::datastructures::response::Response;
use crate::engines::HttpEngineImpl;
use crate::errors::HublotError;

//--------------------------------------------------------------------------------------------------

static RE_EOH: LazyLock<bytes::Regex> = LazyLock::new(|| bytes::Regex::new(r"\r\n\r\n").unwrap());

pub struct CurlEngine {}

impl CurlEngine {
    pub fn new() -> Self {
        CurlEngine {}
    }
}

impl HttpEngineImpl for CurlEngine {
    fn send(&self, request: Request) -> Result<Response, HublotError> {
        let mut cmd = Command::new("curl-impersonate.sh");
        let cmd = cmd
            .arg(request.url.clone())
            .arg("--request")
            .arg(request.method.clone())
            .arg("--connect-timeout")
            .arg("30")
            .arg("--compressed")
            .arg("--include")
            .arg("--silent")
            .arg("--show-error");
        let output = match cmd.output() {
            Ok(output) => output.stdout,
            Err(error) => {
                return Err(HublotError::new(&format!("cURL error: {}", error)));
            }
        };
        let matched = RE_EOH
            .find(&output)
            .ok_or(HublotError::new("hublot could not parse cURL output"))?;
        Ok(Response {
            request,
            status_code: 200,
            http_version: None,
            headers: Headers::new(),
            body: output[matched.end()..].to_vec(),
        })
    }
}

//--------------------------------------------------------------------------------------------------
