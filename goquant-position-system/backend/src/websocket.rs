use tokio::net::{TcpListener, TcpStream};
use tokio_tungstenite::{accept_async, tungstenite::Message};
use futures_util::{StreamExt, SinkExt};
use tracing::{info, error};

pub async fn start_websocket_server(addr: &str) {
    let listener = TcpListener::bind(addr).await.expect("Failed to bind WebSocket server");
    info!("WebSocket server listening on {}", addr);

    while let Ok((stream, addr)) = listener.accept().await {
        tokio::spawn(handle_connection(stream, addr));
    }
}

async fn handle_connection(stream: TcpStream, addr: std::net::SocketAddr) {
    info!("New WebSocket connection from {}", addr);

    let ws_stream = match accept_async(stream).await {
        Ok(ws) => ws,
        Err(e) => {
            error!("WebSocket connection error: {}", e);
            return;
        }
    };

    let (mut write, mut read) = ws_stream.split();

    // Send welcome message
    let _ = write.send(Message::Text(
        r#"{"type":"welcome","message":"Connected to GoQuant Position System"}"#.to_string()
    )).await;

    while let Some(msg) = read.next().await {
        match msg {
            Ok(Message::Text(text)) => {
                info!("Received: {}", text);
                // TODO: Handle different message types
                // - Subscribe to position updates
                // - Subscribe to price feeds
                // - Unsubscribe
            }
            Ok(Message::Close(_)) => {
                info!("Connection closed by {}", addr);
                break;
            }
            Err(e) => {
                error!("Error receiving message: {}", e);
                break;
            }
            _ => {}
        }
    }
}
