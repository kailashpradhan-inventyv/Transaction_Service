use config::{Config, Value};
pub mod settings;
use lazy_static::lazy_static;
use serde::de::Deserialize;
use std::env;
use std::error::Error;
use std::sync::RwLock;

lazy_static! {
    pub static ref CONFIG: RwLock<Config> = RwLock::new(settings::get_config());
}

pub fn get<'de, T: Deserialize<'de>>(key: &str) -> T {
    CONFIG.read().unwrap().get(key).unwrap()
}

pub fn update_config_entry(key: &str, new_value: Value) -> Result<(), Box<dyn Error>> {
    // Acquire the read lock to clone the current config
    let current_config = CONFIG.read().unwrap().clone();

    // Create a new ConfigBuilder and merge the current configuration
    let config_builder = Config::builder()
        .add_source(current_config)
        .set_override(key, new_value)?; // Use set_override to update the value

    // Build the updated configuration
    let updated_config = config_builder.build()?;

    // Acquire write lock on CONFIG and update it
    let mut config = CONFIG.write().unwrap();
    *config = updated_config;

    println!("Config entry '{}' updated successfully.", key);
    Ok(())
}

pub async fn initialize_config() -> Result<(), Box<dyn Error>> {
    let config_result = settings::get_config();
    //braces to explicitly drop the write lock on CONFIG
    // This is important to avoid deadlocks when using the config later as used here to update it
    {
        let mut m_config = CONFIG.write().unwrap();
        *m_config = config_result;
    }
    return Ok(())
}
