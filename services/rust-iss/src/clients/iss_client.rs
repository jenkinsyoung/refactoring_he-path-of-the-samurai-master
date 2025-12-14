use crate::domain::{ApiError, ApiResult};
use reqwest::Client;
use serde_json::Value;
use std::time::Duration;

#[derive(Clone)]
pub struct IssClient {
    client: Client,
    url: String,
}

impl IssClient {
    pub fn new(url: String) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(20))
            .user_agent("Cassiopeia-rust-iss/1.0")
            .build()
            .expect("http client");
        Self { client, url }
    }

    pub async fn fetch(&self) -> ApiResult<Value> {
        let resp = self.client.get(&self.url).send().await?;
        if !resp.status().is_success() {
            return Err(ApiError::UpstreamForbidden);
        }
        let json = resp.json().await?;
        Ok(json)
    }
}
