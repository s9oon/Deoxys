use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use shared::ServerMsg;
use tokio::sync::mpsc::{self, UnboundedReceiver, UnboundedSender};

use crate::{messages, rooms, state::AppState};

/// Who is connected right now, and the chat logic that uses it.
/// Each socket task drains its own mailbox onto its socket, so any task can reach any user through here
#[derive(Default)]
pub struct Hub {
    /// user id -> (connection id -> mailbox). A user can have several connections (two devices, a reconnect)
    // std Mutex, not tokio's: the lock is never held across an .await
    clients: Mutex<HashMap<i64, HashMap<u64, UnboundedSender<ServerMsg>>>>,
    /// Hands out connection ids
    next_connection: AtomicU64,
}

impl Hub {
    /// A socket opened: gives it a mailbox. Returns the connection id to pass to `leave`,
    /// and the inbox the socket task drains onto its socket
    pub fn join(&self, user_id: i64) -> (u64, UnboundedReceiver<ServerMsg>) {
        let (mailbox, inbox) = mpsc::unbounded_channel();
        let connection_id = self.next_connection.fetch_add(1, Ordering::Relaxed);
        self.clients
            .lock()
            .unwrap()
            .entry(user_id)
            .or_default()
            .insert(connection_id, mailbox);
        (connection_id, inbox)
    }

    /// The socket closed: forget that connection only, and the user once they have none left
    pub fn leave(&self, user_id: i64, connection_id: u64) {
        let mut clients = self.clients.lock().unwrap();
        if let Some(connections) = clients.get_mut(&user_id) {
            connections.remove(&connection_id);
            if connections.is_empty() {
                clients.remove(&user_id);
            }
        }
    }

    /// Drops `msg` in every mailbox of each user who is connected; anyone offline is skipped
    pub fn send_to(&self, user_ids: &[i64], msg: &ServerMsg) {
        let clients = self.clients.lock().unwrap();
        for user_id in user_ids {
            for mailbox in clients.get(user_id).into_iter().flat_map(HashMap::values) {
                // Err only means that connection is closing; leave() will clean it up
                let _ = mailbox.send(msg.clone());
            }
        }
    }

    /// Saves a chat message, then delivers the stored row to every connected member of the room.
    /// The caller checks membership first
    pub async fn post_chat(
        &self,
        state: &AppState,
        room_id: i64,
        user_id: i64,
        text: &str,
    ) -> Result<(), sqlx::Error> {
        // Save first, so members only ever receive what was stored (with its real id and created_at)
        let message = messages::db::insert_user_message(state, room_id, user_id, text).await?;
        let members = rooms::db::member_ids(state, room_id).await?;

        // No .await from here on, so the lock inside send_to is never held across one
        self.send_to(&members, &ServerMsg::Chat { message });
        Ok(())
    }
}
