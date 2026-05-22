use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;
use tokio::sync::mpsc;
use tracing::{info, warn};

/// A connected chat client with its own write channel for outbound messages.
#[derive(Debug)]
pub struct Client {
    /// The nickname chosen by the client on connect.
    pub nickname: String,
    /// Channel sender used by the server to push messages to this client.
    pub sender: mpsc::UnboundedSender<String>,
}

impl Client {
    /// Create a new Client with the given nickname and sender channel.
    pub fn new(nickname: String, sender: mpsc::UnboundedSender<String>) -> Self {
        Self { nickname, sender }
    }
}

/// Handle an individual client connection: prompt for nickname, then relay messages.
///
/// Reads lines from `stream`, forwards them to the server's message channel,
/// and writes messages received from the server's broadcast channel back to the stream.
pub async fn handle_client(
    stream: TcpStream,
    msg_tx: mpsc::UnboundedSender<(String, String)>,
    mut broadcast_rx: mpsc::UnboundedReceiver<String>,
) -> anyhow::Result<()> {
    let (reader, mut writer) = stream.into_split();
    let mut buf_reader = BufReader::new(reader);
    let mut line = String::new();

    // Ask the client for a nickname.
    writer.write_all(b"Welcome! Enter your nickname: ").await?;
    line.clear();
    buf_reader.read_line(&mut line).await?;
    let nickname = line.trim().to_string();
    if nickname.is_empty() {
        warn!("Client disconnected without providing a nickname");
        return Ok(());
    }

    info!("Client joined as '{}'", nickname);
    let join_msg = format!("{} joined the chat", nickname);
    let _ = msg_tx.send((join_msg, nickname.clone()));

    // Spawn a task to forward broadcast messages to this client's writer.
    let broadcast_task = tokio::spawn(async move {
        while let Some(msg) = broadcast_rx.recv().await {
            let framed = format!("{}\n", msg);
            if writer.write_all(framed.as_bytes()).await.is_err() {
                break;
            }
        }
    });

    // Read lines from the client and send them to the server.
    loop {
        line.clear();
        match buf_reader.read_line(&mut line).await {
            Ok(0) => break, // EOF
            Ok(_) => {
                let content = line.trim().to_string();
                if content.is_empty() {
                    continue;
                }
                if content == "/quit" {
                    break;
                }
                let _ = msg_tx.send((content, nickname.clone()));
            }
            Err(e) => {
                warn!("Error reading from {}: {}", nickname, e);
                break;
            }
        }
    }

    // Clean up: client left.
    let leave_msg = format!("{} left the chat", nickname);
    let _ = msg_tx.send((leave_msg, nickname.clone()));
    info!("Client '{}' disconnected", nickname);
    broadcast_task.abort();
    Ok(())
}
