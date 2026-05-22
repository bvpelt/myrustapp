mod api;
mod config;

use crate::api::auth_service::AuthService;
use crate::config::{AppConfig, load_config};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app_config: AppConfig = load_config()?;

    let mut auth_service = AuthService::new(&app_config);

    let token = auth_service.login().await?;

    println!("Token ontvangen:");
    println!("{}", token);

    Ok(())
}
