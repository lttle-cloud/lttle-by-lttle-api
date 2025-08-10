use anyhow::Result;
use axum::{
    Json, Router,
    body::Bytes,
    extract::{Request, State},
    http::StatusCode,
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::post,
};
use tokio::net::TcpListener;

use crate::{device, model::JobCreateInput, repository::Repository};

pub struct ApiServerConfig {
    pub address: String,
    pub api_key: String,
}

#[derive(serde::Serialize)]
struct AddMessageResponse {
    job_id: i32,
}

async fn add_message(
    State(state): State<ApiState>,
    Json(input): Json<JobCreateInput>,
) -> impl IntoResponse {
    let Ok(job) = state.repository.jobs().create_job(input).await else {
        return (StatusCode::BAD_REQUEST, "Failed to create job").into_response();
    };

    (
        StatusCode::CREATED,
        Json(AddMessageResponse { job_id: job.id }),
    )
        .into_response()
}

async fn device_message(State(state): State<ApiState>, input_bytes: Bytes) -> impl IntoResponse {
    let Ok(result_bytes) =
        device::handle_device_message(input_bytes.to_vec(), state.repository.clone()).await
    else {
        return (StatusCode::BAD_REQUEST, "Failed to process device message").into_response();
    };

    (StatusCode::OK, result_bytes).into_response()
}

#[derive(Clone)]
pub struct ApiState {
    repository: Repository,
    api_key: String,
}

pub async fn start_api_server(config: &ApiServerConfig, repo: Repository) -> Result<()> {
    let state = ApiState {
        repository: repo,
        api_key: config.api_key.clone(),
    };

    let router = Router::new()
        .route("/api/message", post(add_message))
        .route("/api/device", post(device_message))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            auth_middleware,
        ))
        .with_state(state);

    let listener = TcpListener::bind(&config.address).await?;
    println!("API server running on http://{}", &config.address);

    axum::serve(listener, router).await?;

    Ok(())
}

async fn auth_middleware(State(state): State<ApiState>, request: Request, next: Next) -> Response {
    if state.api_key.is_empty() {
        return (StatusCode::UNAUTHORIZED, "API key is required").into_response();
    }

    let Some(api_key) = request
        .headers()
        .get("x-api-key")
        .and_then(|header| header.to_str().ok())
    else {
        return (StatusCode::UNAUTHORIZED, "API key is required").into_response();
    };

    if api_key != state.api_key {
        return (StatusCode::UNAUTHORIZED, "Invalid API key").into_response();
    }

    next.run(request).await
}
