use thiserror::Error;

#[derive(Debug, Error)]
pub enum GatewayError {
    #[error("Node {0} is offline")]
    NodeOffline(String),

    #[error("Model {0} is not available on any node")]
    ModelNotFound(String),

    #[error("Request body is malformed: {0}")]
    MalformedRequest(String),

    #[error("Downstream error from node {0}: {1}")]
    DownstreamError(String, String),

    #[error("Maximum concurrency limit reached for node {0}")]
    RateLimited(String),

    #[error("Internal server error: {0}")]
    Internal(String),
}

pub type Result<T> = std::result::Result<T, GatewayError>;
