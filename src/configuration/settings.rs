#![allow(deprecated)]
#![allow(dead_code)]

use config::{AsyncSource, Config, ConfigError, Environment, File, Map};

use std::{env, error::Error};

pub fn get_config() -> Config {
    let run_mode = env::var("RUN_MODE").unwrap_or_else(|_| "development".into());
    let env_settings = Environment::default();

    // Now that we're done, let's access our configuration

    // You can deserialize (and thus freeze) the entire configuration as
    Config::builder()
        // Start off by merging in the "default" configuration file
        .add_source(File::with_name("config/config"))
        // Add in the current environment file
        // Default to 'development' env
        // Note that this file is _optional_
        .add_source(File::with_name(&format!("config/config-{}", run_mode)).required(false))
        // Add in a local configuration file
        // This file shouldn't be checked in to git
        .add_source(env_settings.prefix("app").separator("_"))
        // You may also programmatically change settings
        .build()
        .unwrap()
}