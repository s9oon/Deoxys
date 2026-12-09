//! The backend as a library: main.rs starts it, and tests in tests/ can use it directly
pub mod auth;
pub mod extractors;
pub mod hub;
pub mod messages;
pub mod rooms;
pub mod routes;
pub mod state;
pub mod users;
pub mod websocket;
