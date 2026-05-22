use crate::room::{ChatRoomManager, RoomMessage};
use axum::extract::ws::{Message, WebSocket};
use futures_util::{SinkExt, StreamExt};
use std::sync::Arc;
use tokio::sync::mpsc;
use tracing::info;

pub async fn handle_socket(
    socket: WebSocket,
    username: String,
    room_name: String,
    manager: Arc<ChatRoomManager>,
) {
    let (mut ws_sender, mut ws_receiver) = socket.split();

    let (tx, mut rx) = mpsc::unbounded_channel::<String>();

    manager.join_room(&room_name, &username, tx).await;

    let join_msg = RoomMessage {
        username: "system".to_string(),
        content: format!("{} joined the chat", username),
        room: room_name.clone(),
    };
    manager.broadcast(&room_name, &join_msg).await;

    let send_task = tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            if ws_sender.send(Message::Text(msg.into())).await.is_err() {
                break;
            }
        }
    });

    let recv_task = {
        let manager = manager.clone();
        let room_name = room_name.clone();
        let username = username.clone();
        tokio::spawn(async move {
            while let Some(Ok(msg)) = ws_receiver.next().await {
                if let Message::Text(text) = msg {
                    if let Ok(parsed) =
                        serde_json::from_str::<serde_json::Value>(&text)
                    {
                        let content = parsed
                            .get("content")
                            .and_then(|c| c.as_str())
                            .unwrap_or("")
                            .to_string();
                        let room_msg = RoomMessage {
                            username: username.clone(),
                            content,
                            room: room_name.clone(),
                        };
                        manager.broadcast(&room_name, &room_msg).await;
                    }
                }
            }
        })
    };

    tokio::select! {
        _ = send_task => {},
        _ = recv_task => {},
    }

    let leave_msg = RoomMessage {
        username: "system".to_string(),
        content: format!("{} left the chat", username),
        room: room_name.clone(),
    };
    manager.broadcast(&room_name, &leave_msg).await;
    manager.leave_room(&room_name, &username).await;
    info!("User '{}' disconnected", username);
}
