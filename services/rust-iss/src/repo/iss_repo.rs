use crate::domain::{ApiResult, IssRecord};
use chrono::{DateTime, Utc};
use serde_json::Value;
use sqlx::{PgPool, Row};

#[derive(Clone)]
pub struct IssRepo {
    pool: PgPool,
}

impl IssRepo {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn last(&self) -> ApiResult<Option<IssRecord>> {
        let row_opt = sqlx::query(
            "SELECT fetched_at, source_url, payload
             FROM iss_fetch_log
             ORDER BY id DESC LIMIT 1",
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(row_opt.map(|r| IssRecord {
            fetched_at: r.get::<DateTime<Utc>, _>("fetched_at"),
            source_url: r.get("source_url"),
            payload: r.get::<Value, _>("payload"),
        }))
    }

    pub async fn last_two(&self) -> ApiResult<Vec<IssRecord>> {
        let rows = sqlx::query(
            "SELECT fetched_at, source_url, payload
             FROM iss_fetch_log
             ORDER BY id DESC LIMIT 2",
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(rows
            .into_iter()
            .map(|r| IssRecord {
                fetched_at: r.get("fetched_at"),
                source_url: r.get("source_url"),
                payload: r.get("payload"),
            })
            .collect())
    }

    pub async fn insert(&self, url: &str, payload: Value) -> ApiResult<()> {
        sqlx::query(
            "INSERT INTO iss_fetch_log (source_url, payload)
             VALUES ($1, $2)",
        )
        .bind(url)
        .bind(payload)
        .execute(&self.pool)
        .await?;
        Ok(())
    }
}
