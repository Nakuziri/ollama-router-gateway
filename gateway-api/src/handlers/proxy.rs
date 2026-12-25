use axum::extract::Json;
use axum::response::{IntoResponse, Response};
use axum::Router;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::sync::Semaphore;

use gateway_common::models::{OllamaRequest, OllamaResponse};
use gateway_core::registry::node::Registry;
use gateway_core::balancer::balancer::Balancer;
use gateway_core::intent::matcher::{match_intent, get_recommended_model};
use gateway_common::errors::{GatewayError, Result};

pub struct AppState {
    pub registry: Arc<Registry>,
    pub client: reqwest::Client,
}

pub async fn handle_generate(
    axum::extract::State(state): axum::extract::State<Arc<AppState>>,
    Json(payload): Json<OllamaRequest>,
) -> impl IntoResponse {
    let intent = match_intent(&payload.prompt.clone().unwrap_or_default());
    let model_to_use = if payload.model.is_empty() {
        get_recommended_model(intent)
    } else {
        payload.model.clone()
    };

    let nodes = state.registry.get_all_nodes();
    match Balancer::select_best_node(&nodes, &model_to_use) {
        Ok(node) => {
            // Concurrency limit check (simulated with semaphore if per-node logic is added to Registry)
            // For now, we'll just use the Node's internal in_flight count.
            node.increment_load();
            
            let res = state.client.post(&node.url)
                .json(&payload)
                .send()
                .await;

            match res {
                Ok(resp) => {
                    let body = resp.json::<OllamaResponse>().await.unwrap_or_default();
                    node.decrement_load();
                    (axum::http::StatusCode::OK, Json(body).into_response())
                }
                Err(e) => {
                    node.decrement_load();
                    (axum::http::StatusCode::INTERNAL_SERVER_ERROR, e.to_string().into_response())
                }
            }
        }
        Err(e) => {
            (axum::http::StatusCode::SERVICE_UNAVAILABLE, e.to_string().into_response())
        }
    }
}
