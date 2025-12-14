use axum::{middleware::Next, response::Response};
use axum::http::Request;
use tracing::error;

pub async fn logging<B>(req: Request<B>, next: Next<B>) -> Response {
    let path = req.uri().path().to_string();
    let method = req.method().clone();
    let res = next.run(req).await;
    let status = res.status();
    if status.is_server_error() {
        error!(?method, %path, %status, "request failed");
    }
    res
}
