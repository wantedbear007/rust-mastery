mod cache_node;
mod client;
mod hash_ring;

use cache_node::CacheNode;
use client::CacheClient;
use tracing_subscriber::EnvFilter;

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let nodes = vec![
        CacheNode::new("node-1".into(), "127.0.0.1:8001".into()),
        CacheNode::new("node-2".into(), "127.0.0.1:8002".into()),
        CacheNode::new("node-3".into(), "127.0.0.1:8003".into()),
    ];

    let client = CacheClient::new(nodes);

    tracing::info!("Setting key1 -> value1");
    client.set("key1".into(), "value1".into());

    tracing::info!("Setting key2 -> value2");
    client.set("key2".into(), "value2".into());

    tracing::info!("key1 = {:?}", client.get("key1"));
    tracing::info!("key2 = {:?}", client.get("key2"));

    tracing::info!("Deleting key1");
    client.delete("key1");
    tracing::info!("key1 after delete = {:?}", client.get("key1"));

    tracing::info!("All operations completed successfully");
}
