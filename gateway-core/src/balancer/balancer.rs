use std::sync::Arc;
use crate::registry::node::Node;
use crate::errors::{GatewayError, Result};

pub struct Balancer;

impl Balancer {
    pub fn select_best_node(nodes: &[Arc<Node>], model_name: &str) -> Result<Arc<Node>> {
        let candidates: Vec<&Arc<Node>> = nodes
            .iter()
            .filter(|n| n.supported_models.contains(&model_name.to_string()) && n.is_available())
            .collect();

        if candidates.is_empty() {
            return Err(GatewayError::ModelNotFound(model_name.to_string()));
        }

        // Least Connections logic
        let best = candidates
            .iter()
            .min_by_key(|n| n.in_flight.load(std::sync::atomic::Ordering::Relaxed))
            .unwrap();

        Ok(Arc::clone(best))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_select_best_node_balanced() {
        let nodes = vec![
            Arc::new(Node::new("n1", "url1", vec!["m1".to_string()], 2)),
            Arc::new(Node::new("n2", "url2", vec!["m1".to_string()], 2)),
        ];

        // Start with n1 having more load
        nodes[0].increment_load();
        
        let result = Balancer::select_best_node(&nodes, "m1").unwrap();
        assert_eq!(result.id, "n2");
    }

    #[test]
    fn test_select_best_node_not_found() {
        let nodes = vec![
            Arc::new(Node::new("n1", "url1", vec!["m1".to_string()], 2)),
        ];
        
        let result = Balancer::select_best_node(&nodes, "m2");
        assert!(matches!(result, Err(GatewayError::ModelNotFound(_))));
    }
}
