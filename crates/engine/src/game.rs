use crate::config::GameConfig;
use crate::events::EventQueue;

/// Game state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameState {
    Initializing,
    MainMenu,
    Playing,
    Paused,
    GameOver,
    Exiting,
}

/// The main game structure that owns top-level subsystems.
pub struct Game {
    pub config: GameConfig,
    pub events: EventQueue,
    pub state: GameState,
    pub frame_count: u64,
}

impl Game {
    pub fn new(config: GameConfig) -> Self {
        Game {
            config,
            events: EventQueue::new(),
            state: GameState::Initializing,
            frame_count: 0,
        }
    }

    /// Transition the game to main menu state.
    pub fn start(&mut self) {
        self.state = GameState::MainMenu;
    }

    /// Signal the game to begin exiting.
    pub fn quit(&mut self) {
        self.state = GameState::Exiting;
    }

    /// Returns true if the game loop should continue.
    pub fn is_running(&self) -> bool {
        self.state != GameState::Exiting
    }

    /// Advance one frame: process events and increment counter.
    pub fn tick(&mut self) {
        use crate::events::GameEvent;
        let mut should_quit = false;
        self.events.drain(|event| match event {
            GameEvent::Quit => should_quit = true,
            GameEvent::Paused => {
                if self.state == GameState::Playing {
                    self.state = GameState::Paused;
                }
            }
            GameEvent::Resumed => {
                if self.state == GameState::Paused {
                    self.state = GameState::Playing;
                }
            }
            // Other events (player input, level loading, etc.) are handled by
            // higher-level game systems, not the core state machine.
            GameEvent::PlayerMove { .. }
            | GameEvent::PlayerJump
            | GameEvent::PlayerAttack
            | GameEvent::LevelLoaded { .. }
            | GameEvent::EntityDamaged { .. }
            | GameEvent::EntityDied { .. }
            | GameEvent::WindowResized { .. } => {}
        });
        if should_quit {
            self.state = GameState::Exiting;
        }
        self.frame_count += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::events::GameEvent;

    #[test]
    fn test_game_lifecycle() {
        let mut game = Game::new(GameConfig::default());
        assert_eq!(game.state, GameState::Initializing);
        game.start();
        assert_eq!(game.state, GameState::MainMenu);
        assert!(game.is_running());
        game.quit();
        assert_eq!(game.state, GameState::Exiting);
        assert!(!game.is_running());
    }

    #[test]
    fn test_game_tick_quit_event() {
        let mut game = Game::new(GameConfig::default());
        game.start();
        game.state = GameState::Playing;
        game.events.push(GameEvent::Quit);
        game.tick();
        assert_eq!(game.state, GameState::Exiting);
        assert_eq!(game.frame_count, 1);
    }

    #[test]
    fn test_game_pause_resume() {
        let mut game = Game::new(GameConfig::default());
        game.state = GameState::Playing;
        game.events.push(GameEvent::Paused);
        game.tick();
        assert_eq!(game.state, GameState::Paused);
        game.events.push(GameEvent::Resumed);
        game.tick();
        assert_eq!(game.state, GameState::Playing);
    }
}
