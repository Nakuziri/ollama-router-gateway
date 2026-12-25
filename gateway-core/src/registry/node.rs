use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use dashmap::DashMap;
use serde::{Serialize, Deserialize};
use crate::errors::{GatewayError, Result};

#[derive(Debug, Serialize, Deserialize)]
pub struct Node {
    pub id: String,
    pub url: String,
    pub supported_models: Vec<String>,
    pub max_concurrency: AtomicUsize,
    pub in_flight: AtomicUsize,
}

impl Node {
    pub fn new(id: &str, url: &str, supported_models: Vec<String>, max_concurrency: usize) -> Self {
        Self {
            id: id.to_string(),
            url: url.to_string(),
            supported_models,
            max_concurrency: AtomicUsize::new(max_concurrency),
            in_flight: AtomicUsize::new(0),
        }
    }

    pub fn is_available(&self) -> bool {
        self.in_flight.load(Ordering::Relaxed) < self.max_concurrency.load(Ordering::Relaxed)
    }

    pub fn increment_load(&self) {
        self.in_flight.fetch_add(1, Ordering::SeqCst);
    }

    pub fn decrement_load(&self) {
        self.in_flight.fetch_sub(1, Ordering::SeqCst);
    }

    pub fn set_max_concurrency(&self, val: usize) {
        self.max_concurrency.store(val, Ordering::SeqCst);
    }

    pub async fn check_health(&self) -> bool {
        match reqwest::get(&self.url).await {
            Ok(resp) => resp.status().is_success(),
            Err(_) => false,
        }
    }
}

pub struct Registry {
    pub nodes: DashMap<String, Arc<Node>>,
}

impl Registry {
    pub fn new() -> Self {
        Self {
            nodes: DashMap::new(),
        }
    }

    pub fn add_node(&self, node: Node) {
        self.nodes.insert(node.id.clone(), Arc::new(node));
    }

    pub fn get_node(&self, id: &str) -> Option<Arc<Node>> {
        self.nodes.get(id).map(|r| Arc::clone(r.value()))
    }

    pub fn get_all_nodes(&self) -> Vec<Arc<Node>> {
        self.nodes.iter().map(|r| Arc::clone(r.value())).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_registry_add_and_get() {
        let registry = Registry::new();
        let node = Node::new("n1", "http://localhost:1", vec!["m1".to_string()], 2);
        registry.add_node(node);
        
        assert!(registry.get_node("n1").is_some());
        assert!(registry.get_node("n2").is_none());
    }

    #[test]
    fn test_node_availability() {
        let node = Node::new("n1", "http://localhost:1", vec!["m1".to_string()], 1);
        assert!(node.is_available());
        
        node.increment_load();
        assert!(!node.is_available());
        
        node.decrement_load();
        assert!(node.is_available());
    }
}
