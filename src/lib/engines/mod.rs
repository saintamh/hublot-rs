// file: mod.rs

pub mod curl;
pub mod reqwest;

use crate::datastructures::{Request, Response};
use crate::errors::HttpError;

#[derive(Clone)]
pub enum HttpEngine {
    Curl,
    Reqwest,
}

pub trait HttpEngineImpl {
    fn send(&self, req: &Request) -> Result<Response, HttpError>;
}
