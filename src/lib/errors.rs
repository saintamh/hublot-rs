// file: errors.rs

//--------------------------------------------------------------------------------------------------

use std::error::Error;
use std::fmt;

//--------------------------------------------------------------------------------------------------

#[derive(Debug)]
pub struct HttpError {
    pub message: String,
}

impl Error for HttpError {}

impl fmt::Display for HttpError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}

//--------------------------------------------------------------------------------------------------
