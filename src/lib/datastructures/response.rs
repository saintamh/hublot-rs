// file: datastructures/response.rs

//--------------------------------------------------------------------------------------------------

use super::headers::Headers;
use super::request::Request;

//--------------------------------------------------------------------------------------------------

#[derive(Debug, PartialEq)]
pub struct Response {
    // The http client can and will make small modifications to the request that it receives (e.g.
    // set default headers). The approach we take here is that the `client.fetch()` method takes
    // ownership of the Request object (which in most cases the calling user will no longer need
    // anyway), and it becomes part of the response.
    pub request: Request,

    pub status_code: u16,
    pub http_version: Option<String>,
    pub headers: Headers,

    // Technically some responses don't have a body (e.g. 204's), but they're the exception rather
    // than the rule, and making this a `Vec<u8>` rather than an `Option<Vec<u8>>` means users of
    // the library don't have to test and unwrap the body every time they want to use it.
    pub body: Vec<u8>,
}

impl Response {
    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.body).to_string()
    }
}

//--------------------------------------------------------------------------------------------------
