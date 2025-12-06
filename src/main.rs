use std::env;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use log::{info, warn};
use reqwest::{Client};
use raft::cluster;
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
    let mut state = cluster::NodeState::Follower();
    if config.initial_leader {
        state = cluster::NodeState::Leader()
    }
    let manager = cluster::Manager::new(config.ip, config.port, state, config.peers);
    let manager = Arc::new(manager);

    tokio::spawn(async move {
        let manager = Arc::clone(&manager);
        let this_node = manager.get_this_node();
        loop {
            match this_node.state {
                cluster::NodeState::Follower() => {
                    // just happy life
                },
                cluster::NodeState::Candidate() => {
                    // start election
                },
                cluster::NodeState::Leader() => 'block: {
                    let client = Client::builder().timeout(Duration::from_secs(3)).build().unwrap();
                    let available_node_counter = Arc::new(Mutex::new(0));

                    let mut tasks = vec![];
                    let nodes = manager.get_peer_nodes();
                    for node in nodes.iter() {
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

                    if available_node_counter < nodes.len() / 2 {
                        warn!("cluster is unhealthy: more than 50% nodes are unavailable");
                        break 'block;
                    }

                    if available_node_counter != nodes.len() {
                        warn!("cluster is partly healthy: {} nodes are unavailable", nodes.len() - available_node_counter);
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
