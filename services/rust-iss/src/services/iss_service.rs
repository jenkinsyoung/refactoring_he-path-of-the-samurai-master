use crate::clients::IssClient;
use crate::domain::{ApiResult, IssRecord, IssTrend};
use crate::repo::IssRepo;
use chrono::Utc;
use serde_json::Value;

#[derive(Clone)]
pub struct IssService {
    repo: IssRepo,
    client: IssClient,
}

impl IssService {
    pub fn new(repo: IssRepo, client: IssClient) -> Self {
        Self { repo, client }
    }

    pub async fn last(&self) -> ApiResult<Option<IssRecord>> {
        self.repo.last().await
    }

    pub async fn fetch_and_store(&self) -> ApiResult<IssRecord> {
        let json: Value = self.client.fetch().await?;
        self.repo.insert(&self.client.url, json.clone()).await?;
        Ok(IssRecord {
            fetched_at: Utc::now(),
            source_url: self.client.url.clone(),
            payload: json,
        })
    }

    pub async fn trend(&self) -> ApiResult<IssTrend> {
        let rows = self.repo.last_two().await?;
        if rows.len() < 2 {
            return Ok(IssTrend {
                movement: false,
                delta_km: 0.0,
                dt_sec: 0.0,
                velocity_kmh: None,
                from_time: None,
                to_time: None,
                from_lat: None,
                from_lon: None,
                to_lat: None,
                to_lon: None,
            });
        }

        let p1 = &rows[1].payload;
        let p2 = &rows[0].payload;
        let t1 = rows[1].fetched_at;
        let t2 = rows[0].fetched_at;

        let lat1 = num(&p1["latitude"]);
        let lon1 = num(&p1["longitude"]);
        let lat2 = num(&p2["latitude"]);
        let lon2 = num(&p2["longitude"]);
        let v2 = num(&p2["velocity"]);

        let mut delta_km = 0.0;
        let mut movement = false;
        if let (Some(a1), Some(o1), Some(a2), Some(o2)) = (lat1, lon1, lat2, lon2) {
            delta_km = haversine_km(a1, o1, a2, o2);
            movement = delta_km > 0.1;
        }
        let dt_sec = (t2 - t1).num_milliseconds() as f64 / 1000.0;

        Ok(IssTrend {
            movement,
            delta_km,
            dt_sec,
            velocity_kmh: v2,
            from_time: Some(t1),
            to_time: Some(t2),
            from_lat: lat1,
            from_lon: lon1,
            to_lat: lat2,
            to_lon: lon2,
        })
    }
}

fn num(v: &Value) -> Option<f64> {
    if let Some(x) = v.as_f64() {
        return Some(x);
    }
    if let Some(s) = v.as_str() {
        return s.parse::<f64>().ok();
    }
    None
}

fn haversine_km(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    let rlat1 = lat1.to_radians();
    let rlat2 = lat2.to_radians();
    let dlat = (lat2 - lat1).to_radians();
    let dlon = (lon2 - lon1).to_radians();
    let a = (dlat / 2.0).sin().powi(2)
        + rlat1.cos() * rlat2.cos() * (dlon / 2.0).sin().powi(2);
    let c = 2.0 * a.sqrt().atan2((1.0 - a).sqrt());
    6371.0 * c
}
