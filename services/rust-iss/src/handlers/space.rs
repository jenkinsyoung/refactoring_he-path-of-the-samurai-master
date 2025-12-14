use axum::{extract::{Path, Query, State}, Json};
use serde_json::json;
use std::collections::HashMap;

use crate::{
    domain::{ApiResult},
    services::{CacheService, IssService, OsdrService},
};

#[derive(Clone)]
pub struct SpaceState {
    pub cache: CacheService,
    pub iss: IssService,
    pub osdr: OsdrService,
}

pub async fn latest(
    Path(src): Path<String>,
    State(st): State<SpaceState>,
) -> ApiResult<Json<serde_json::Value>> {
    if let Some(v) = st.cache.latest(&src).await? {
        Ok(Json(v))
    } else {
        Ok(Json(json!({ "source": src, "message": "no data" })))
    }
}

// refresh и summary по аналогии с вашим кодом: вызываем fetch_* сервисы и записываем через CacheService
