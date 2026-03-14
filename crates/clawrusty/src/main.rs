use std::env;
use engine::GameConfig;
use engine::Game;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() > 1 && args[1] == "--help" {
        println!("ClawRusty - Captain Claw reimplementation in Rust");
        println!("Usage: clawrusty [REZ_FILE]");
        println!();
        println!("  REZ_FILE    Path to CLAW.REZ archive (optional)");
        return;
    }

    // If REZ path provided, attempt to load and inspect it
    if args.len() > 1 {
        let rez_path = &args[1];
        println!("Loading REZ archive: {}", rez_path);
        match wap::RezArchive::load_from_file(rez_path) {
            Ok((archive, _data)) => {
                println!("Archive version: {}", archive.version);
                println!("Total files: {}", archive.file_count());
                println!();
                println!("File listing:");
                let files = archive.list_files();
                let display_limit = files.len().min(20);
                for path in files.iter().take(display_limit) {
                    if let Some(file) = archive.get_file(path) {
                        println!("  {} ({} bytes)", file.path, file.size);
                    }
                }
                if files.len() > display_limit {
                    println!("  ... and {} more files", files.len() - display_limit);
                }
            }
            Err(e) => {
                eprintln!("Failed to load REZ archive: {}", e);
                std::process::exit(1);
            }
        }
        return;
    }

    // Start the game
    let config = GameConfig::new();
    let mut game = Game::new(config);
    game.start();

    println!("ClawRusty engine initialized.");
    println!("Window: {}x{}", game.config.display.window_width, game.config.display.window_height);
    println!("REZ path: {}", game.config.paths.rez_path);
    println!("Game state: {:?}", game.state);
    println!();
    println!("No SDL2/rendering subsystem in this build — engine core only.");
    println!("Run with a REZ file path to inspect archive contents.");
}
