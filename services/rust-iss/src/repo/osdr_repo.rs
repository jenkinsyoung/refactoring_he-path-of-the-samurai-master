use crate::domain::ApiResult;
use chrono::{DateTime, NaiveDateTime, TimeZone, Utc};
use serde_json::Value;
use sqlx::{PgPool, Row};

#[derive(Clone)]
pub struct OsdrRepo {
    pool: PgPool,
}

impl OsdrRepo {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn upsert_items(&self, json: Value) -> ApiResult<usize> {
        let items = if let Some(a) = json.as_array() {
            a.clone()
        } else if let Some(v) = json.get("items").and_then(|x| x.as_array()) {
            v.clone()
        } else if let Some(v) = json.get("results").and_then(|x| x.as_array()) {
            v.clone()
        } else {
            vec![json.clone()]
        };

        let mut written = 0usize;
        for item in items {
            let id = s_pick(&item, &["dataset_id", "id", "uuid", "studyId", "accession", "osdr_id"]);
            let title = s_pick(&item, &["title", "name", "label"]);
            let status = s_pick(&item, &["status", "state", "lifecycle"]);
            let updated = t_pick(&item, &["updated", "updated_at", "modified", "lastUpdated", "timestamp"]);

            if let Some(ds) = id.clone() {
                sqlx::query(
                    "INSERT INTO osdr_items(dataset_id, title, status, updated_at, raw)
                     VALUES($1,$2,$3,$4,$5)
                     ON CONFLICT (dataset_id) DO UPDATE
                     SET title=EXCLUDED.title, status=EXCLUDED.status,
                         updated_at=EXCLUDED.updated_at, raw=EXCLUDED.raw",
                )
                .bind(ds)
                .bind(title)
                .bind(status)
                .bind(updated)
                .bind(item)
                .execute(&self.pool)
                .await?;
            } else {
                sqlx::query(
                    "INSERT INTO osdr_items(dataset_id, title, status, updated_at, raw)
                     VALUES($1,$2,$3,$4,$5)",
                )
                .bind::<Option<String>>(None)
                .bind(title)
                .bind(status)
                .bind(updated)
                .bind(item)
                .execute(&self.pool)
                .await?;
            }
            written += 1;
        }
        Ok(written)
    }

    pub async fn list(&self, limit: i64) -> ApiResult<Vec<Value>> {
        let rows = sqlx::query(
            "SELECT id, dataset_id, title, status, updated_at, inserted_at, raw
             FROM osdr_items
             ORDER BY inserted_at DESC
             LIMIT $1",
        )
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;

        Ok(rows
            .into_iter()
            .map(|r| {
                serde_json::json!({
                    "id": r.get::<i64,_>("id"),
                    "dataset_id": r.get::<Option<String>,_>("dataset_id"),
                    "title": r.get::<Option<String>,_>("title"),
                    "status": r.get::<Option<String>,_>("status"),
                    "updated_at": r.get::<Option<DateTime<Utc>>,_>("updated_at"),
                    "inserted_at": r.get::<DateTime<Utc>, _>("inserted_at"),
                    "raw": r.get::<Value,_>("raw"),
                })
            })
            .collect())
    }
}

fn s_pick(v: &Value, keys: &[&str]) -> Option<String> {
    for k in keys {
        if let Some(x) = v.get(*k) {
            if let Some(s) = x.as_str() {
                if !s.is_empty() {
                    return Some(s.to_string());
                }
            } else if x.is_number() {
                return Some(x.to_string());
            }
        }
    }
    None
}

fn t_pick(v: &Value, keys: &[&str]) -> Option<DateTime<Utc>> {
    for k in keys {
        if let Some(x) = v.get(*k) {
            if let Some(s) = x.as_str() {
                if let Ok(dt) = s.parse::<DateTime<Utc>>() {
                    return Some(dt);
                }
                if let Ok(ndt) = NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S") {
                    return Some(Utc.from_utc_datetime(&ndt));
                }
            } else if let Some(n) = x.as_i64() {
                return Some(Utc.timestamp_opt(n, 0).single().unwrap_or_else(Utc::now));
            }
        }
    }
    None
}
