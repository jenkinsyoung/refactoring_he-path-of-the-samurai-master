use axum::{extract::State, Json};
use serde_json::json;

use crate::{
    domain::{ApiError, ApiResult},
    services::IssService,
};

#[derive(Clone)]
pub struct IssState {
    pub iss_service: IssService,
}

pub async fn last(State(st): State<IssState>) -> ApiResult<Json<serde_json::Value>> {
    if let Some(rec) = st.iss_service.last().await? {
        Ok(Json(json!({
            "ok": true,
            "data": {
                "fetched_at": rec.fetched_at,
                "source_url": rec.source_url,
                "payload": rec.payload
            }
        })))
    } else {
        Err(ApiError::NotFound)
    }
}

pub async fn trigger(State(st): State<IssState>) -> ApiResult<Json<serde_json::Value>> {
    let rec = st.iss_service.fetch_and_store().await?;
    Ok(Json(json!({
        "ok": true,
        "data": {
            "fetched_at": rec.fetched_at,
            "source_url": rec.source_url,
            "payload": rec.payload
        }
    })))
}

pub async fn trend(State(st): State<IssState>) -> ApiResult<Json<serde_json::Value>> {
    let t = st.iss_service.trend().await?;
    Ok(Json(json!({
        "ok": true,
        "data": t
    })))
}
