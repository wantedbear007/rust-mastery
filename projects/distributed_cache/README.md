# Distributed Cache

A distributed in-memory cache implementing consistent hashing for sharding, data replication for fault tolerance, and a gossip protocol for cluster membership. This project teaches distributed systems concepts in Rust.

## Overview

This project implements a distributed cache system that spans multiple nodes, providing horizontal scalability and fault tolerance. It demonstrates core distributed systems concepts including consistent hashing for even data distribution across nodes, replication for data durability, a gossip-style protocol for cluster membership discovery, and automatic rebalancing when nodes join or leave. The cache exposes a simple key-value API over TCP, making it usable as a drop-in replacement for single-node caches in distributed architectures.

## Architecture

```
src/
├── main.rs      — Cache node, consistent hashing, replication, gossip protocol, TCP server
```

**Planned module structure** (as the project requires implementation):
- `node.rs` — CacheNode: local key-value store, peer connections, replication logic
- `hashring.rs` — Consistent hash ring with virtual nodes for even distribution
- `gossip.rs` — Gossip protocol: membership list, heartbeat, failure detection
- `protocol.rs` — Wire protocol for inter-node communication
- `replication.rs` — Replication factor handling, read-repair, hinted handoff
- `client.rs` — Client library for interacting with the cache cluster

**Architecture Overview**:
- Each node in the cluster runs a TCP server for client requests and a gossip port for intra-cluster communication
- A consistent hash ring divides the key space among all nodes using virtual nodes (vnodes)
- Each key is stored on the primary node determined by the hash ring, plus `N-1` replicas for fault tolerance
- Nodes gossip periodically — each node maintains a membership list with heartbeat counters and IP:port entries
- When a node joins, the hash ring redistributes some keys to the new node (with minimal movement)
- When a node fails (missed heartbeats), replicas take over and hinted handoff queues writes for later recovery

## How to Run

```bash
# Start a single cache node (bootstrap)
cargo run -p distributed-cache -- --port 7001 --cluster 127.0.0.1:7001

# Start additional nodes, pointing to any existing cluster member
cargo run -p distributed-cache -- --port 7002 --cluster 127.0.0.1:7001
cargo run -p distributed-cache -- --port 7003 --cluster 127.0.0.1:7001
```

## API Documentation

### Client Commands

| Command   | Arguments                | Description                        |
|-----------|--------------------------|------------------------------------|
| `GET`     | `<key>`                  | Retrieve a value by key            |
| `SET`     | `<key> <value> [ttl]`    | Store a value with optional TTL    |
| `DELETE`  | `<key>`                  | Remove a key                       |
| `NODES`   |                          | List cluster nodes                 |
| `STATS`   |                          | Show cache statistics per node     |

### Configuration

| Parameter            | Type        | Default | Description                             |
|----------------------|-------------|---------|-----------------------------------------|
| `port`               | `u16`       | 7001    | TCP port for client connections         |
| `gossip_port`        | `u16`       | port+1  | Port for inter-node gossip protocol     |
| `replication_factor` | `usize`     | 2       | Number of replicas per key              |
| `vnodes`             | `usize`     | 128     | Virtual nodes per physical node         |
| `gossip_interval`    | `Duration`  | 1s      | How often to send gossip messages       |
| `failure_timeout`    | `Duration`  | 5s      | Time without heartbeat before declared dead |
| `cleanup_interval`   | `Duration`  | 60s     | Stale entry cleanup interval            |

## File Structure

```
distributed_cache/
├── Cargo.toml    — Tokio, serde, serde_json, bytes, dashmap, uuid, tracing, anyhow
└── src/
    └── main.rs   — Cache node, hash ring, gossip protocol, replication, TCP protocol
```

## Key Rust Concepts Demonstrated

- **Consistent Hashing**: Hash ring with virtual nodes for scalable, balanced key distribution
- **Gossip Protocol**: Peer-to-peer membership dissemination with heartbeat-based failure detection
- **TCP Server**: Tokio-based TCP server handling concurrent client connections
- **DashMap**: Concurrent key-value storage on each node with sharded access
- **Replication**: Writing to N nodes for durability, read repair for consistency
- **Serialization**: Serde for encoding cache entries and gossip messages over the wire
- **Async Streaming**: Tokio's `TcpStream` and `AsyncRead`/`AsyncWrite` for network communication
- **Timeout Handling**: Failure detection with timeout-based heartbeat monitoring
- **Socket Programming**: Binding multiple ports, connecting to peers, message framing
- **Byte-level Protocols**: Binary message format with `bytes::Bytes` for efficient buffer management
- **Cluster Topology**: Representing and updating cluster membership dynamically
- **Auto-rebalancing**: Minimal key redistribution when cluster membership changes

## Learning Outcomes

After completing this project, you will be able to:
- Implement consistent hashing with virtual nodes for distributed data placement
- Design and implement a gossip protocol for cluster membership management
- Build a multi-node TCP server with client and inter-node communication
- Implement data replication for fault tolerance and read repair
- Handle node joins and failures with automatic rebalancing
- Work with distributed systems concepts like hinted handoff and sloppy quorum
- Use DashMap for concurrent in-memory storage
- Design wire protocols for distributed system communication

## Extension Ideas

- Implement quorum-based reads and writes for tunable consistency
- Add hinted handoff to handle temporary node failures
- Implement read repair to fix stale replicas on read
- Add anti-entropy (Merkle tree) reconciliation for long-term consistency
- Implement cache eviction policies (LRU, LFU, TTL-based)
- Add a gossip-based load balancer for hot key distribution
- Implement multi-datacenter replication with latency-aware routing
- Add TLS encryption for inter-node communication
- Implement a REST API layer using Axum alongside the TCP protocol
- Add metrics collection (hit rate, latency, replication lag)

## Troubleshooting

| Problem                          | Solution                                               |
|----------------------------------|--------------------------------------------------------|
| Nodes can't find each other      | Check that gossip_port and advertised addresses match  |
| Keys not found on GET            | Ensure consistent hashing uses identical hash ring config on all nodes |
| Split-brain scenario             | Increase gossip interval and failure timeout tuning    |
| Rebalancing too slow             | Adjust vnode count or gossip frequency                 |
| Memory usage too high            | Add TTL-based eviction or LRU cache policy             |
| High latency on writes           | Reduce replication factor or use async writes          |
| Failed node not detected         | Check gossip messages are being exchanged between nodes |

## Keywords

distributed cache, consistent hashing, gossip protocol, replication, sharding, hash ring, virtual nodes, cluster membership, heartbeat, failure detection, DashMap, Tokio, TCP server, fault tolerance, scalability, read repair, hinted handoff, distributed systems, key-value store, auto-rebalancing

## Related Modules

Complete these before starting this project:
- **advanced/async_tokio** — Tokio async patterns for network services
- **advanced/networking** — TCP sockets and network protocol design
- **advanced/tcp_server** — Building TCP servers with connection handling
- **projects/tcp_chat_server** — TCP server with concurrent connections
- **projects/mini_redis** — Key-value store design and protocol implementation
- **projects/job_queue** — Background processing and scheduling patterns
