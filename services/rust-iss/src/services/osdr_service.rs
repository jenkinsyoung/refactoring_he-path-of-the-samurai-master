use crate::domain::{ApiResult};
use crate::repo::OsdrRepo;
use reqwest::Client;
use serde_json::Value;
use std::time::Duration;

#[derive(Clone)]
pub struct OsdrService {
    repo: OsdrRepo,
    client: Client,
    url: String,
    key: String,
}

impl OsdrService {
    pub fn new(repo: OsdrRepo, url: String, key: String) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(30))
            .build()
            .expect("osdr client");
        Self { repo, client, url, key }
    }

    pub async fn sync(&self) -> ApiResult<usize> {
        let mut req = self.client.get(&self.url);
        if !self.key.is_empty() {
            req = req.query(&[("api_key", &self.key)]);
        }
        let resp = req.send().await?;
        if !resp.status().is_success() {
            return Err(crate::domain::ApiError::UpstreamForbidden);
        }
        let json: Value = resp.json().await?;
        self.repo.upsert_items(json).await
    }

    pub async fn list(&self, limit: i64) -> ApiResult<Vec<Value>> {
        self.repo.list(limit).await
    }
}
