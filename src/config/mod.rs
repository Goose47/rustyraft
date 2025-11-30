use std::{fs};
use std::net::Ipv4Addr;

use serde::Deserialize;

#[derive(Deserialize, Debug)]
pub struct Config {
    pub ip: Ipv4Addr,
    pub port: i32,
    pub initial_leader: bool,
    pub peers: Vec<NodeConfig>
}

#[derive(Deserialize, Debug)]
pub struct NodeConfig {
    pub ip: Ipv4Addr,
    pub port: i32,
}

pub fn read_config(config_path: &str) -> Result<Config, String> {
    let contents = match fs::read_to_string(config_path) {
        Ok(contents) => contents,
        Err(err) => { return Err(format!("failed to read config file: {}", err)) }
    };
    toml::from_str(&contents).unwrap_or_else(|err| {
        Err(format!("failed to parse config file: {}", err))
    })
}