use crate::services::{IssService, OsdrService};
use crate::config::AppConfig;
use std::sync::Arc;
use tokio::time::{sleep, Duration};
use tracing::error;

#[derive(Clone)]
pub struct BackgroundScheduler {
    iss: IssService,
    osdr: OsdrService,
    cfg: Arc<AppConfig>,
}

impl BackgroundScheduler {
    pub fn new(iss: IssService, osdr: OsdrService, cfg: Arc<AppConfig>) -> Self {
        Self { iss, osdr, cfg }
    }

    pub async fn start(self) {
        let s1 = self.clone();
        tokio::spawn(async move {
            loop {
                if let Err(e) = s1.osdr.sync().await {
                    error!("osdr err: {e:?}");
                }
                sleep(Duration::from_secs(s1.cfg.fetch_every_seconds)).await;
            }
        });

        let s2 = self.clone();
        tokio::spawn(async move {
            loop {
                if let Err(e) = s2.iss.fetch_and_store().await {
                    error!("iss err: {e:?}");
                }
                sleep(Duration::from_secs(s2.cfg.iss_every_seconds)).await;
            }
        });
        // по аналогии добавить APOD/NEO/DONKI/SpaceX
    }
}
