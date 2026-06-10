use axum::{
    body::Body,
    http::{Request, StatusCode},
    middleware::Next,
    response::Response,
};
use std::sync::Arc;
use tokio::sync::{OwnedSemaphorePermit, Semaphore};

#[derive(Clone)]
pub struct ConcurrencyLimiter(Arc<Semaphore>);

impl ConcurrencyLimiter {
    pub fn new(permit_count: usize) -> Self {
        Self(Arc::new(Semaphore::new(permit_count)))
    }
}

pub async fn enforce_concurrency(
    limiter: ConcurrencyLimiter,
    req: Request<Body>,
    next: Next,
) -> Response {
    let permit: Result<OwnedSemaphorePermit, _> = limiter.0.clone().acquire_owned().await;

    if permit.is_err() {
        return Response::builder()
            .status(StatusCode::SERVICE_UNAVAILABLE)
            .body(Body::empty())
            .unwrap();
    }

    next.run(req).await
}
