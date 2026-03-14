pub mod config;
pub mod events;
pub mod game;
pub mod math;

pub use config::GameConfig;
pub use events::EventQueue;
pub use game::{Game, GameState};
pub use math::{Rect, Vec2};
