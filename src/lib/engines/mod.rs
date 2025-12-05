// file: mod.rs

pub mod curl;
pub mod reqwest;

use crate::datastructures::request::Request;
use crate::datastructures::response::Response;
use crate::errors::HublotError;

#[derive(Clone)]
pub enum HttpEngine {
    Curl,
    Reqwest,
}

pub trait HttpEngineImpl {
    fn send(&self, request: Request) -> Result<Response, HublotError>;
}
