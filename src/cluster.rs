use std::net::Ipv4Addr;
use std::sync::Arc;
use crate::config::NodeConfig;

#[derive(Clone)]
pub struct Node {
    ip: Ipv4Addr,
    port: i32,
    pub state: NodeState,
}

impl Node {
    pub fn new(ip: Ipv4Addr, port: i32, state: NodeState) -> Node {
        Node { ip, port, state }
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

pub struct Manager {
    pub this_node: Arc<Node>,
    pub peer_nodes: Arc<Vec<Node>>,
}

impl Manager {
    pub fn new(ip: Ipv4Addr, port: i32, initial_state: NodeState, peers: Vec<NodeConfig>) -> Manager {
        let this_node = Node::new(ip, port, initial_state);
        let this_node = Arc::new(this_node);

        let mut peer_nodes: Vec<Node> = vec![];
        for peer in peers {
            peer_nodes.push(Node::new(peer.ip, peer.port, NodeState::Follower()))
        }
        let peer_nodes = Arc::new(peer_nodes);
        
        Manager { this_node, peer_nodes }
    }

    pub fn get_this_node(&self) -> Arc<Node> {
        Arc::clone(&self.this_node)
    }

    pub fn get_peer_nodes(&self) -> Arc<Vec<Node>> {
        Arc::clone(&self.peer_nodes)
    }
}