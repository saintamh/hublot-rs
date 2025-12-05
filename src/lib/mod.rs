// file: http.rs

// An thin wrapper around HTTP clients. Provides a single API over either `Reqwest` or `cUrl`
//
// In addition, this library offers:
//
//  * logging
//  * transparent disk caching
//  * courtesy sleep between requests to the same host

//--------------------------------------------------------------------------------------------------

mod cache;
mod client;
mod config;
mod datastructures;
mod engines;
mod errors;

pub use client::Client;
pub use config::ClientConfig;
pub use datastructures::headers::Headers;
pub use datastructures::request::Request;
pub use datastructures::response::Response;
pub use engines::HttpEngine;
pub use errors::HublotError;

//--------------------------------------------------------------------------------------------------
