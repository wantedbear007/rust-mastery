use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{mpsc, RwLock};
use tracing::{info, warn};

#[derive(Debug, Clone)]
pub struct RoomMessage {
    pub username: String,
    pub content: String,
    pub room: String,
}

pub struct Room {
    pub name: String,
    pub users: HashMap<String, mpsc::UnboundedSender<String>>,
}

pub struct ChatRoomManager {
    rooms: Arc<RwLock<HashMap<String, Room>>>,
}

impl ChatRoomManager {
    pub fn new() -> Self {
        let mut rooms = HashMap::new();
        rooms.insert(
            "general".to_string(),
            Room {
                name: "general".to_string(),
                users: HashMap::new(),
            },
        );
        ChatRoomManager {
            rooms: Arc::new(RwLock::new(rooms)),
        }
    }

    pub async fn join_room(
        &self,
        room_name: &str,
        username: &str,
        sender: mpsc::UnboundedSender<String>,
    ) {
        let mut rooms = self.rooms.write().await;
        let room = rooms
            .entry(room_name.to_string())
            .or_insert_with(|| Room {
                name: room_name.to_string(),
                users: HashMap::new(),
            });
        room.users.insert(username.to_string(), sender);
        info!("User '{}' joined room '{}'", username, room_name);
    }

    pub async fn leave_room(&self, room_name: &str, username: &str) {
        let mut rooms = self.rooms.write().await;
        if let Some(room) = rooms.get_mut(room_name) {
            room.users.remove(username);
            info!("User '{}' left room '{}'", username, room_name);
        }
    }

    pub async fn broadcast(&self, room_name: &str, message: &RoomMessage) {
        let rooms = self.rooms.read().await;
        if let Some(room) = rooms.get(room_name) {
            let msg_json = serde_json::json!({
                "type": "message",
                "username": message.username,
                "content": message.content,
                "room": message.room,
                "timestamp": chrono::Utc::now().to_rfc3339(),
            })
            .to_string();

            for (_, sender) in &room.users {
                if sender.send(msg_json.clone()).is_err() {
                    warn!(
                        "Failed to send message to user in room '{}'",
                        room_name
                    );
                }
            }
        }
    }
}
