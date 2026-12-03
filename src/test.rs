/// Test module with fictional files for Emulai.
/// Biblioteca de prueba con archivos ficticios para validar el núcleo.

use std::path::Path;
use std::fs;

// Fictional game data for testing
const FICTIONAL_GAMES: &[&str] = &[
    "Super Mario World (USA).sfc",
    "The Legend of Zelda (USA).smc",
    "Sonic the Hedgehog (E).bin",
    "Final Fantasy VI (USA).fig",
    "Street Fighter II (World).sf2",
];

/// Returns a list of fictional game files for testing.
pub fn fictional_games() -> Vec<String> {
    FICTIONAL_GAMES.iter()
        .map(|&s| s.to_string())
        .collect()
}

/// Creates a temporary directory with fictional ROM files for testing.
/// The original files are preserved (treated as read-only).
pub fn create_fictional_test_dir() -> std::path::PathBuf {
    let temp_dir = std::env::temp_dir().join("emulai_test_fictional");
    
    // Clean up if exists
    let _ = fs::remove_dir_all(&temp_dir);
    
    // Create the directory
    fs::create_dir_all(&temp_dir).expect("No se pudo crear el directorio de prueba");
    
    // Create fictional ROM files
    for game in FICTIONAL_GAMES {
        let file_path = temp_dir.join(game);
        fs::write(&file_path, "// Fictional ROM file for testing\n").expect("No se pudo crear el archivo de prueba");
    }
    
    temp_dir
}

/// Validates that a file path is within the allowed library directory.
/// This ensures user ROMs are treated as read-only.
pub fn validate_rom_path(library_root: &Path, rom_path: &Path) -> bool {
    // Normalize both paths
    let normalized_root = library_root.canonicalize().ok();
    let normalized_rom = rom_path.canonicalize().ok();
    
    match (normalized_root, normalized_rom) {
        (Some(root), Some(rom)) => {
            // Check that the ROM path is within the library root
            rom.starts_with(&root)
        }
        _ => {
            // If we can't canonicalize, do a simple string check
            // Convert Path to string using display and use as_ref()
            let rom_str = rom_path.to_string_lossy().into_owned();
            let root_str = library_root.to_string_lossy().into_owned();
            rom_str.starts_with(&root_str)
        }
    }
}

/// Tests structure for the fictional file library.
#[derive(Debug, Clone)]
pub struct TestGame {
    /// Name of the game
    pub name: String,
    /// Path to the ROM file
    pub rom_path: String,
    /// File size (fictional)
    pub size: u64,
    /// Category/console type
    pub category: String,
}

impl TestGame {
    /// Creates a new test game from a fictional filename.
    pub fn from_filename(filename: &str) -> Self {
        let name = filename.to_string();
        let category = match filename.split('.').next().or_else(|| filename.split('(').next()) {
            Some(n) => n.trim().to_string(),
            None => "Unknown".to_string(),
        };
        
        TestGame {
            name,
            rom_path: filename.to_string(),
            size: 0, // Size not known for fictional files
            category,
        }
    }
    
    /// Returns the display name for the game.
    pub fn display_name(&self) -> String {
        format!("{} [{}]", self.name, self.category)
    }
}

/// Creates test games from the fictional game list.
pub fn create_test_games() -> Vec<TestGame> {
    fictional_games()
        .iter()
        .map(|f| TestGame::from_filename(f))
        .collect()
}

/// Prints all fictional test games to stdout.
pub fn print_test_games() {
    let games = create_test_games();
    println!("--- Archivos de prueba ficticios ---");
    for game in &games {
        println!("{} ({} bytes)", game.display_name(), game.size);
    }
    println!("-----------------------------------");
}
