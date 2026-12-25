pub mod errors;
pub mod models;

pub use errors::*;
pub use models::*;

#[test]
fn test_errors_visible() {
    let _ = GatewayError::NodeOffline("test".to_string());
}
