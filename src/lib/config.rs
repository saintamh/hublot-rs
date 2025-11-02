// file: config.rs

//--------------------------------------------------------------------------------------------------

use std::time::Duration;

use crate::HttpEngine;

//--------------------------------------------------------------------------------------------------

pub struct ClientConfig {
    pub engine: HttpEngine,
    pub cache_root: String,
    pub max_cache_age: Duration,
    pub courtesy_sleep: Duration,
}

//--------------------------------------------------------------------------------------------------
