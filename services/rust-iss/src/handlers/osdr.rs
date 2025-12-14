use axum::{extract::State, Json};
use serde_json::json;

use crate::{domain::ApiResult, services::OsdrService};

#[derive(Clone)]
pub struct OsdrState {
    pub osdr_service: OsdrService,
}

pub async fn sync(State(st): State<OsdrState>) -> ApiResult<Json<serde_json::Value>> {
    let written = st.osdr_service.sync().await?;
    Ok(Json(json!({ "ok": true, "written": written })))
}

pub async fn list(State(st): State<OsdrState>) -> ApiResult<Json<serde_json::Value>> {
    let limit = std::env::var("OSDR_LIST_LIMIT")
        .ok()
        .and_then(|s| s.parse::<i64>().ok())
        .unwrap_or(20);
    let items = st.osdr_service.list(limit).await?;
    Ok(Json(json!({ "ok": true, "items": items })))
}
