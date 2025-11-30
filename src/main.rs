use std::env;
use std::net::Ipv4Addr;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use log::{info, warn};
use reqwest::{Client};
use raft::logger::Logger;
use raft::config::{read_config};
use raft::transport::router;
use raft::transport::server::Server;
use raft::transport::router::create_router;

#[tokio::main]
async fn main() {
    let full_command: Vec<String> = env::args().collect();
    if full_command.len() != 2 {
        println!("usage: raft <config_path>");
    }
    let config = match read_config(&full_command[1]) {
        Ok(config) => config,
        Err(e) => {
            println!("{}", e);
            return
        },
    };

    Logger::setup(format!("{}:{}", config.ip, config.port));

    let mut this_node = Node::new(config.ip, config.port);
    if config.initial_leader {
        this_node.state = NodeState::Leader();
    }
    let this_node = Arc::new(this_node);

    let mut peer_nodes: Vec<Node> = vec![];
    for peer in config.peers {
        peer_nodes.push(Node::new(peer.ip, peer.port))
    }
    let peer_nodes = Arc::new(peer_nodes);

    let this_node_clone = Arc::clone(&this_node);
    let peer_nodes_clone = Arc::clone(&peer_nodes);
    tokio::spawn(async move {
        loop {
            match this_node_clone.state {
                NodeState::Follower() => {
                    // just happy life
                },
                NodeState::Candidate() => {
                    // start election
                },
                NodeState::Leader() => 'block: {
                    let client = Client::builder().timeout(Duration::from_secs(3)).build().unwrap();
                    let available_node_counter = Arc::new(Mutex::new(0));

                    let mut tasks = vec![];
                    for node in peer_nodes_clone.iter() {
                        let client = client.clone();
                        let available_node_counter = Arc::clone(&available_node_counter);
                        let node = node.clone();

                        let future = async move {
                            let url = format!("http://{}/append_entry", node.socket_string());
                            let payload = router::AppendEntryRequest {};
                            match client.post(url).json(&payload).send().await {
                                Ok(response) => {
                                    let json = match response.json::<router::AppendEntryResponse>().await {
                                        Ok(json) => json,
                                        Err(err) => {
                                            warn!("node {} sent bad payload: {}", node.socket_string(), err);
                                            return;
                                        },
                                    };
                                    if !json.ok {
                                        warn!("node {} reported an error", node.socket_string());
                                    }

                                    let mut counter = available_node_counter.lock().unwrap();
                                    *counter += 1;
                                    info!("node {} is available", node.socket_string());
                                }
                                Err(err) => {
                                    warn!("node {} is unavailable: {}", node.socket_string(), err);
                                    return;
                                }
                            }
                        };
                        tasks.push(tokio::spawn(future));
                    }

                    for task in tasks {
                        let _ = task.await;
                    }

                    let available_node_counter = *available_node_counter.lock().unwrap();

                    if available_node_counter < peer_nodes_clone.len() / 2 {
                        warn!("cluster is unhealthy: more than 50% nodes are unavailable");
                        break 'block;
                    }

                    if available_node_counter != peer_nodes_clone.len() {
                        warn!("cluster is partly healthy: {} nodes are unavailable", peer_nodes_clone.len() - available_node_counter);
                        break 'block;
                    }
                    warn!("cluster is healthy: all nodes are available");
                },
            }

            tokio::time::sleep(Duration::from_millis(500)).await;
        }
    });

    let router = create_router();
    let server = Server::new(config.ip, config.port);

    server.serve(router).await
}

#[derive(Clone)]
pub struct Node {
    ip: Ipv4Addr,
    port: i32,
    pub state: NodeState,
}

impl Node {
    pub fn new(ip: Ipv4Addr, port: i32) -> Node {
        Node { ip, port, state: NodeState::Follower() }
    }

    pub fn socket_string(&self) -> String {
        format!("{}:{}", self.ip.to_string(), self.port)
    }
}

#[derive(Clone)]
pub enum NodeState {
    Follower(),
    Candidate(),
    Leader(),
}