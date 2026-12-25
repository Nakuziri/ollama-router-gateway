mod handlers;

use axum::Router;
use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use gateway_core::registry::node::Registry;
use gateway_core::registry::node::Node;

use handlers::proxy::AppState;

fn load_env() {
    if let Ok(content) = std::fs::read_to_string(".env") {
        for line in content.lines() {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some((key, value)) = line.split_once('=') {
                std::env::set_var(key.trim(), value.trim());
            }
        }
    }
}

#[tokio::main]
async fn main() {
    load_env();
    
    let registry = Arc::new(Registry::new());
    
    let node1_id = std::env::var("NODE_1_ID").unwrap_or_else(|_| "server-1".to_string());
    let node1_url = std::env::var("NODE_1_URL").unwrap_or_else(|_| "http://192.168.1.182:11434".to_string());
    let node1_models = std::env::var("NODE_1_MODELS").unwrap_or_else(|_| "llama3,codellama".to_string()).split(',').map(|s| s.to_string()).collect();
    let node1_concurrency = std::env::var("NODE_1_CONCURRENCY").unwrap_or_else(|_| "2".to_string()).parse().unwrap_or(2);
    
    let node2_id = std::env::var("NODE_2_ID").unwrap_or_else(|_| "pc-1".to_string());
    let node2_url = std::env::var("NODE_2_URL").unwrap_or_else(|_| "http://127.0.0.1:11434".to_string());
    let node2_models = std::env::var("NODE_2_MODELS").unwrap_or_else(|_| "llama3".to_string()).split(',').map(|s| s.to_string()).collect();
    let node2_concurrency = std::env::var("NODE_2_CONCURRENCY").unwrap_or_else(|_| "1".to_string()).parse().unwrap_or(1);

    registry.add_node(Node::new(&node1_id, &node1_url, node1_models, node1_concurrency));
    registry.add_node(Node::new(&node2_id, &node2_url, node2_models, node2_concurrency));

    let state = Arc::new(AppState { 
        registry: registry.clone(),
        client: reqwest::Client::new()
    });

    // Health Check & Load Watcher Task
    let registry_clone = registry.clone();
    tokio::spawn(async move {
        let mut sys = sysinfo::System::new_all().expect("Failed to initialize sysinfo");
        let mut interval = tokio::time::interval(std::time::Duration::from_secs(5));
        loop {
            interval.tick().await;
            sys.refresh_all();
            
            let cpu_usage = sys.global_cpu_usage();
            let nodes = registry_clone.get_all_nodes();
            
            for node in nodes {
                // Health check
                let is_healthy = node.check_health().await;
                
                // Non-invasive Load Watcher
                // If CPU usage > 80%, throttle to 1, else try to restore original (simulated)
                if cpu_usage > 80.0 {
                    if node.max_concurrency.load(Ordering::Relaxed) > 1 {
                        node.set_max_concurrency(1);
                        println!("High Load Detected ({:.2}%). Throttling Node: {}", cpu_usage, node.id);
                    }
                } else {
                    // Slowly restore if possible (simple logic)
                    // In a production app, we'd store the "base" concurrency in the registry
                    if node.max_concurrency.load(Ordering::Relaxed) < 2 {
                        node.set_max_concurrency(2);
                        println!("Load Normal ({:.2}%). Restoring Node: {}", cpu_usage, node.id);
                    }
                }
            }
        }
    });

    let port = std::env::var("GATEWAY_PORT").unwrap_or_else(|_| "8000".to_string()).parse().unwrap_or(8000);

    let app = Router::new()
        .route("/api/generate", axum::routing::post(handlers::proxy::handle_generate))
        .with_state(state);

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    println!("Gateway running on {}", addr);
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
