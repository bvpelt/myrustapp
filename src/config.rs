use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct AppConfig {
    pub login: LoginConfig,
    pub timeseries: TimeseriesConfig,
    pub auth: AuthConfig,
}

#[derive(Debug, Deserialize)]
pub struct LoginConfig {
    pub base_url: String,
}

#[derive(Debug, Deserialize)]
pub struct TimeseriesConfig {
    pub base_url: String,
}

#[derive(Debug, Deserialize)]
pub struct AuthConfig {
    pub username: String,
    pub password: String,
    pub email: String,
}

pub fn load_config() -> Result<AppConfig, config::ConfigError> {
    config::Config::builder()
        .add_source(config::File::with_name("config/application"))
        .build()?
        .try_deserialize()
}
