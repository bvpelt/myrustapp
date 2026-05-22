use crate::config::AppConfig;

use login::apis::configuration::Configuration;
use login::apis::login_api::{post_authenticate, post_login};
use login::models::LoginRequest;

pub struct AuthService {
    config: Configuration,
    username: String,
    password: String,
    email: String,
    token: Option<String>,
}

impl AuthService {
    pub fn new(app_config: &AppConfig) -> Self {
        let mut config = Configuration::new();

        config.base_path = app_config.login.base_url.clone();

        Self {
            config,
            username: app_config.auth.username.clone(),
            password: app_config.auth.password.clone(),
            email: app_config.auth.email.clone(),
            token: None,
        }
    }

    pub async fn login(&mut self) -> Result<String, Box<dyn std::error::Error>> {
        let request = LoginRequest::new(
            self.username.clone(),
            self.password.clone(),
            self.email.clone(),
        );

        let response = post_login(&self.config, request).await?;

        let token = response
            .token
            .expect("JWT token ontbreekt in login response");

        self.token = Some(token.clone());

        Ok(token)
    }

    pub fn token(&self) -> Option<String> {
        self.token.clone()
    }

    pub async fn authenticate(&mut self) -> anyhow::Result<String> {
        let request = LoginRequest::new(
            self.username.clone(),
            self.password.clone(),
            self.email.clone(),
        );

        let response = post_authenticate(&self.config, Some(request)).await?;

        let token = response
            .token
            .expect("JWT token ontbreekt in authenticate response");

        self.token = Some(token.clone());

        Ok(token)
    }
}
