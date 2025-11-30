use std::net::Ipv4Addr;
use axum::Router;

pub struct Server {
    ip: Ipv4Addr,
    port: i32,
}

impl Server {
    pub fn new(ip: Ipv4Addr, port: i32) -> Server {
        Server { ip, port }
    }
    
    pub async fn serve(&self, router: Router) {
        let socket = format!("{}:{}", self.ip.to_string(), self.port);
        let listener = tokio::net::TcpListener::bind(socket).await.unwrap();
        axum::serve(listener, router).await.unwrap();
    }
}