use std::{fs::File, io::Read};

use serde::Deserialize;
use serde_yaml;

#[derive(Deserialize)]
pub struct ApplicationConfig {
    pub baseurl: String,
    pub mainhost: String,
    pub subdomain: String,
    pub address: String,
    pub port_http: u16,
    pub port_vfup: u16,
    pub db_host: String,
    pub db_port: u16,
    pub db_user: String,
    pub db_pass: String,
    pub db_name: String,
}

const FILE_PATH: &str = "./vtel.conf.yaml";

impl ApplicationConfig {
    pub fn from(file_path: &str) -> Result<ApplicationConfig, Box<dyn std::error::Error>> {
        let mut file = File::open(file_path)?;
        let mut buffer = String::new();

        file.read_to_string(&mut buffer)?;

        Ok(serde_yaml::from_str::<ApplicationConfig>(&buffer)?)
    }
}

pub fn load_conf() -> Result<ApplicationConfig, Box<dyn std::error::Error>> {
    ApplicationConfig::from(FILE_PATH)
}