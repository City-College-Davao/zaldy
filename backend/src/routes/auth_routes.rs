use axum::{
    extract::State,
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
    Json,
    Router,
};
use serde::Deserialize;
use serde_json::json;
use crate::api::auth::AppState;

#[derive(Debug, Deserialize)]
struct ContactForm {
    name: String,
    email: String,
    message: String,
}

pub fn auth_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(root))
        .route("/contact", post(contact))
}

async fn root() -> &'static str {
    "Backend is running"
}

async fn contact(
    State(state): State<AppState>,
    Json(payload): Json<ContactForm>,
) -> impl IntoResponse {
    tracing::info!(name = %payload.name, email = %payload.email, "Contact form received");

    if let Err(error) = sqlx::query(
        r#"INSERT INTO contacts (name, email, message) VALUES ($1, $2, $3)"#,
    )
    .bind(&payload.name)
    .bind(&payload.email)
    .bind(&payload.message)
    .execute(&state.db)
    .await
    {
        tracing::error!(error = %error, "Failed to insert contact message");
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({
                "status": "error",
                "message": "Unable to save contact message.",
            })),
        );
    }

    (
        StatusCode::OK,
        Json(json!({
            "status": "success",
            "message": "Message received",
        })),
    )
}
