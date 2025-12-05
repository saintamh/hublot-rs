// file: errors.rs

//--------------------------------------------------------------------------------------------------

use std::error::Error;
use std::fmt;

//--------------------------------------------------------------------------------------------------

#[derive(Debug)]
pub struct HublotError {
    pub message: String,
}

impl HublotError {
    pub fn new(message: &str) -> Self {
        HublotError {
            message: message.to_owned(),
        }
    }
}

impl Error for HublotError {}

impl fmt::Display for HublotError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}

//--------------------------------------------------------------------------------------------------
