// file: errors.rs

//--------------------------------------------------------------------------------------------------

use std::error::Error;
use std::fmt;

//--------------------------------------------------------------------------------------------------

#[derive(Debug)]
pub struct HttpError {
    pub message: String,
}

impl HttpError {
    pub fn new(message: &str) -> Self {
        HttpError {
            message: message.to_owned(),
        }
    }
}

impl Error for HttpError {}

impl fmt::Display for HttpError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}

//--------------------------------------------------------------------------------------------------
