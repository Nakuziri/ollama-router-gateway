use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct OllamaRequest {
    pub model: String,
    pub prompt: Option<String>,
    pub stream: Option<bool>,
    pub options: Option<serde_json::Value>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct OllamaResponse {
    pub model: String,
    pub response: Option<String>,
    pub done: bool,
    pub context: Option<Vec<usize>>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct NodeConfig {
    pub id: String,
    pub url: String,
    pub supported_models: Vec<String>,
    pub max_concurrency: usize,
}
