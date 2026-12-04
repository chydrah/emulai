/// Catálogo de juegos editables con portadas, categorías y organización por consola.
/// Editable catalog with covers, categories and console organization.

use std::collections::HashMap;
use std::path::Path;

// Category of a game console or genre.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Category {
    Nes,
    Snes,
    Genesis,
    N64,
    Playstation,
    Playstation2,
    GameBoy,
    GameBoyAdvance,
    NintendoDs,
    GameGear,
    NeoGeo,
    Atari,
    Pc,
    Other,
}

impl From<&str> for Category {
    fn from(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "nes" => Category::Nes,
            "snes" => Category::Snes,
            "genesis" => Category::Genesis,
            "n64" => Category::N64,
            "playstation" | "ps1" => Category::Playstation,
            "playstation 2" | "ps2" => Category::Playstation2,
            "game boy" => Category::GameBoy,
            "game boy advance" => Category::GameBoyAdvance,
            "nintendo ds" => Category::NintendoDs,
            "sega game gear" => Category::GameGear,
            "neo geo" => Category::NeoGeo,
            "atari" => Category::Atari,
            "pc" => Category::Pc,
            _ => Category::Other,
        }
    }
}

impl std::fmt::Display for Category {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Category::Nes => write!(f, "NES"),
            Category::Snes => write!(f, "SNES"),
            Category::Genesis => write!(f, "Genesis"),
            Category::N64 => write!(f, "N64"),
            Category::Playstation => write!(f, "PlayStation"),
            Category::Playstation2 => write!(f, "PS2"),
            Category::GameBoy => write!(f, "Game Boy"),
            Category::GameBoyAdvance => write!(f, "GBA"),
            Category::NintendoDs => write!(f, "NDS"),
            Category::GameGear => write!(f, "Game Gear"),
            Category::NeoGeo => write!(f, "NeoGeo"),
            Category::Atari => write!(f, "Atari"),
            Category::Pc => write!(f, "PC"),
            Category::Other => write!(f, "Otro"),
        }
    }
}

// A game in the catalog with its metadata.
#[derive(Debug, Clone)]
pub struct CatalogGame {
    // Original filename
    pub name: String,
    // Display name
    pub display_name: String,
    // Category/console type
    pub category: Category,
    // Cover image path (relative or local)
    pub cover_path: Option<String>,
    // Whether the cover is custom
    pub is_custom_cover: bool,
    // Arguments for the emulator
    pub emulator_args: Vec<String>,
}

impl CatalogGame {
    // Creates a new catalog game from a filename.
    pub fn from_filename(filename: &str, category: Category) -> Self {
        let name = filename.to_string();
        let display_name = Self::extract_display_name(filename);

        CatalogGame {
            name,
            display_name,
            category,
            cover_path: None,
            is_custom_cover: false,
            emulator_args: Vec::new(),
        }
    }

    // Extracts a display name from a filename.
    fn extract_display_name(filename: &str) -> String {
        let name = filename.split('.').next().unwrap_or(filename);
        let name = name.split('(').next().unwrap_or(name).trim();
        name.to_string()
    }

    // Sets a custom cover path.
    pub fn set_cover(&mut self, path: String, is_custom: bool) {
        self.cover_path = Some(path);
        self.is_custom_cover = is_custom;
    }

    // Gets the cover path if available.
    pub fn cover_path(&self) -> Option<&str> {
        self.cover_path.as_deref()
    }

    // Gets the category display name.
    pub fn category_display(&self) -> String {
        self.category.to_string()
    }
}

// Console organization grouping games.
#[derive(Debug, Clone)]
pub struct Console {
    // Console name
    pub name: String,
    // Category associated
    pub category: Category,
    // Games in this console
    pub games: Vec<CatalogGame>,
}

impl Console {
    // Creates a new console with a given name and category.
    pub fn new(name: String, category: Category) -> Self {
        Console {
            name,
            category,
            games: Vec::new(),
        }
    }

    // Adds a game to the console.
    pub fn add_game(&mut self, game: CatalogGame) {
        self.games.push(game);
    }

    // Gets a game by name.
    pub fn get_game(&self, name: &str) -> Option<&CatalogGame> {
        self.games.iter().find(|g| g.name == name || g.display_name == name)
    }

    // Removes a game by name.
    pub fn remove_game(&mut self, name: &str) -> Option<CatalogGame> {
        let idx = self.games.iter().position(|g| g.name == name || g.display_name == name)?;
        Some(self.games.remove(idx))
    }

    // Number of games in this console.
    pub fn count(&self) -> usize {
        self.games.len()
    }
}

// The main catalog structure organizing games by console.
#[derive(Debug, Clone)]
pub struct Catalog {
    // Consoles with their games
    pub consoles: Vec<Console>,
    // Map from console name to index
    console_map: HashMap<String, usize>,
}

impl Catalog {
    // Creates an empty catalog.
    pub fn new() -> Self {
        Catalog {
            consoles: Vec::new(),
            console_map: HashMap::new(),
        }
    }

    // Adds a console to the catalog.
    pub fn add_console(&mut self, console: Console) {
        let name = console.name.clone();
        self.consoles.push(console);
        self.console_map.insert(name, self.consoles.len() - 1);
    }

    // Gets a console by name.
    pub fn get_console(&self, name: &str) -> Option<&Console> {
        self.console_map.get(name).map(|&idx| &self.consoles[idx])
    }

    // Gets a mutable console by name.
    pub fn get_console_mut(&mut self, name: &str) -> Option<&mut Console> {
        let idx = self.console_map.get(name)?;
        Some(&mut self.consoles[*idx])
    }

    // Removes a console by name.
    pub fn remove_console(&mut self, name: &str) -> Option<Console> {
        let idx = self.console_map.remove(name)?;
        Some(self.consoles.remove(idx))
    }

    // Lists all console names.
    pub fn console_names(&self) -> Vec<String> {
        self.consoles.iter().map(|c| c.name.clone()).collect()
    }

    // Gets all games across all consoles.
    pub fn all_games(&self) -> Vec<&CatalogGame> {
        self.consoles.iter()
            .flat_map(|c| c.games.iter())
            .collect()
    }

    // Searches for games by name.
    pub fn search(&self, query: &str) -> Vec<&CatalogGame> {
        let query = query.to_lowercase();
        self.all_games()
            .into_iter()
            .filter(|g| g.display_name.to_lowercase().contains(&query) || g.name.to_lowercase().contains(&query))
            .collect()
    }

    // Searches for games by category.
    pub fn search_with_category(&self, category: Category) -> Vec<&CatalogGame> {
        self.all_games()
            .into_iter()
            .filter(|g| g.category == category)
            .collect()
    }

    // Saves the catalog to a simple text file format.
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        use std::io::Write;
        let mut content = String::new();
        content.push_str(&format!("{} consoles\n", self.consoles.len()));
        for console in &self.consoles {
            content.push_str(&format!("CONSOLE:{}\n", console.name));
            content.push_str(&format!("CATEGORY:{}\n", console.category));
            content.push_str(&format!("GAMES:{}\n", console.games.len()));
            for game in &console.games {
                let cover_str = game.cover_path.as_deref().unwrap_or("");
                content.push_str(&format!("GAME:{}:{}:{}:{}\n", game.name, game.category, cover_str, game.is_custom_cover));
                for arg in &game.emulator_args {
                    content.push_str(&format!("ARG:{}\n", arg));
                }
            }
        }
        let mut file = std::fs::File::create(path)?;
        file.write_all(content.as_bytes())
    }

    // Loads a catalog from a simple text file format.
    pub fn load(path: &Path) -> std::io::Result<Self> {
        let content = std::fs::read_to_string(path)?;
        let mut catalog = Catalog::new();
        let mut current_console_name: Option<String> = None;
        let mut current_console_category: Option<Category> = None;

        for line in content.lines() {
            if line.starts_with("CONSOLE:") {
                let name = &line[8..];
                // Use the category from the CATEGORY line if available, otherwise default to Pc
                let cat = if let Some(cat) = current_console_category {
                    cat
                } else {
                    Category::Pc
                };
                let console = Console::new(name.to_string(), cat);
                catalog.add_console(console);
                current_console_name = Some(name.to_string());
                // Reset category after creating console - the CATEGORY line will set it
                current_console_category = None;
            }
            else if line.starts_with("CATEGORY:") {
                if current_console_name.is_some() {
                    current_console_category = Some(Category::from(line[9..].trim()));
                    // Update the last console's category since Console doesn't have a setter
                    if let Some(cons_name) = &current_console_name {
                        if let Some(cons) = catalog.get_console_mut(cons_name) {
                            cons.category = current_console_category.as_ref().unwrap().clone();
                        }
                    }
                }
            }
            else if line.starts_with("GAME:") && current_console_name.is_some() {
                let parts: Vec<&str> = line[5..].splitn(4, ':').collect();
                if parts.len() >= 4 {
                    let game_name = parts[0].to_string();
                    let cat = if parts.len() >= 2 {
                        Category::from(parts[1])
                    } else {
                        Category::Other
                    };
                    let cover = if parts.len() >= 3 {
                        Some(parts[2].to_string())
                    } else {
                        None
                    };
                    let is_custom = parts[3] == "true";
                    if let Some(ref console_name) = current_console_name {
                        if let Some(cons) = catalog.get_console_mut(console_name) {
                            let mut game = CatalogGame::from_filename(&game_name, cat);
                            game.cover_path = cover;
                            game.is_custom_cover = is_custom;
                            cons.add_game(game);
                        }
                    }
                }
            }
        }
        Ok(catalog)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_catalog_game_creation() {
        let game = CatalogGame::from_filename("Super Mario World (USA).sfc", Category::Snes);
        assert_eq!(game.name, "Super Mario World (USA).sfc");
        assert_eq!(game.category, Category::Snes);
        assert_eq!(game.category_display(), "SNES");
        assert!(game.cover_path.is_none());
    }

    #[test]
    fn test_catalog_game_set_cover() {
        let mut game = CatalogGame::from_filename("Super Mario World (USA).sfc", Category::Snes);
        game.set_cover("/covers/mario.png".to_string(), true);
        assert_eq!(game.cover_path(), Some("/covers/mario.png"));
        assert!(game.is_custom_cover);
    }

    #[test]
    fn test_catalog_console_operations() {
        let mut console = Console::new("Super Nintendo".to_string(), Category::Snes);
        let game = CatalogGame::from_filename("Donkey Kong Country (USA).sfc", Category::Snes);
        console.add_game(game);
        assert_eq!(console.count(), 1);
    }

    #[test]
    fn test_catalog_console_get_game() {
        let mut console = Console::new("Super Nintendo".to_string(), Category::Snes);
        let game = CatalogGame::from_filename("Donkey Kong Country (USA).sfc", Category::Snes);
        console.add_game(game);

        let found = console.get_game("Donkey Kong Country (USA).sfc");
        assert!(found.is_some());
        assert_eq!(found.unwrap().name, "Donkey Kong Country (USA).sfc");
    }

    #[test]
    fn test_catalog_remove_game() {
        let mut console = Console::new("Super Nintendo".to_string(), Category::Snes);
        let game = CatalogGame::from_filename("Donkey Kong Country (USA).sfc", Category::Snes);
        console.add_game(game);

        let removed = console.remove_game("Donkey Kong Country (USA).sfc");
        assert!(removed.is_some());
        assert_eq!(console.count(), 0);
    }

    #[test]
    fn test_catalog_search() {
        let mut catalog = Catalog::new();

        let mut console1 = Console::new("NES".to_string(), Category::Nes);
        let game1 = CatalogGame::from_filename("Super Mario World (USA).sfc", Category::Snes);
        console1.add_game(game1);
        catalog.add_console(console1);

        let mut console2 = Console::new("SNES".to_string(), Category::Snes);
        let game2 = CatalogGame::from_filename("The Legend of Zelda (USA).smc", Category::Snes);
        console2.add_game(game2);
        catalog.add_console(console2);

        let results = catalog.search("Mario");
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].display_name, "Super Mario World");
    }

    #[test]
    fn test_category_from_str() {
        let cat: Category = "Snes".into();
        assert_eq!(cat, Category::Snes);

        let cat: Category = "Atari".into();
        assert_eq!(cat, Category::Atari);

        let cat: Category = "Unknown".into();
        assert_eq!(cat, Category::Other);
    }

    #[test]
    fn test_catalog_console_names() {
        let mut catalog = Catalog::new();

        let mut console1 = Console::new("NES".to_string(), Category::Nes);
        catalog.add_console(console1);

        let mut console2 = Console::new("SNES".to_string(), Category::Snes);
        catalog.add_console(console2);

        let names = catalog.console_names();
        assert_eq!(names.len(), 2);
        assert!(names.contains(&"NES".to_string()));
        assert!(names.contains(&"SNES".to_string()));
    }

    #[test]
    fn test_catalog_all_games() {
        let mut catalog = Catalog::new();

        let mut console1 = Console::new("NES".to_string(), Category::Nes);
        let game1 = CatalogGame::from_filename("Super Mario World (USA).sfc", Category::Snes);
        console1.add_game(game1);
        catalog.add_console(console1);

        let mut console2 = Console::new("SNES".to_string(), Category::Snes);
        let game2 = CatalogGame::from_filename("The Legend of Zelda (USA).smc", Category::Snes);
        console2.add_game(game2);
        catalog.add_console(console2);

        let all = catalog.all_games();
        assert_eq!(all.len(), 2);
    }

    #[test]
    fn test_catalog_save_load() {
        use std::io::Write;
        let temp_dir = std::env::temp_dir().join("emulai_test_cat");
        let _ = std::fs::remove_dir_all(&temp_dir);
        std::fs::create_dir_all(&temp_dir).unwrap();
        let path = temp_dir.join("test_catalog.txt");

        let mut catalog = Catalog::new();
        let mut console = Console::new("Test Console".to_string(), Category::Snes);
        let mut game = CatalogGame::from_filename("Test Game.sfc", Category::Snes);
        game.set_cover("/covers/test.png".to_string(), true);
        console.add_game(game);
        catalog.add_console(console);

        // Save and load
        catalog.save(&path).unwrap();
        let loaded = Catalog::load(&path).unwrap();

        // Verify
        let loaded_console = loaded.get_console("Test Console").unwrap();
        assert_eq!(loaded_console.count(), 1);
        let loaded_game = loaded_console.get_game("Test Game.sfc").unwrap();
        assert_eq!(loaded_game.cover_path(), Some("/covers/test.png"));
        assert!(loaded_game.is_custom_cover);
    }

    #[test]
    fn test_catalog_console_with_custom_cover() {
        // Test that a console can have games with custom covers and categories
        let mut catalog = Catalog::new();
        let mut console = Console::new("NES".to_string(), Category::Nes);
        let mut game = CatalogGame::from_filename("Super Mario Bros.sfc", Category::Nes);
        game.set_cover("/covers/mario.png".to_string(), true);
        console.add_game(game);
        catalog.add_console(console);

        // Verify cover and category
        let loaded_console = catalog.get_console("NES").unwrap();
        let loaded_game = loaded_console.get_game("Super Mario Bros.sfc").unwrap();
        assert_eq!(loaded_game.category_display(), "NES");
        assert_eq!(loaded_game.cover_path(), Some("/covers/mario.png"));
        assert!(loaded_game.is_custom_cover);
    }

    #[test]
    fn test_catalog_organization_multiple_consoles() {
        // Test organization of games across multiple consoles with different categories
        let mut catalog = Catalog::new();

        // NES console
        let mut nes = Console::new("NES".to_string(), Category::Nes);
        nes.add_game(CatalogGame::from_filename("Super Mario World.sfc", Category::Nes));
        nes.add_game(CatalogGame::from_filename("The Legend of Zelda.smc", Category::Nes));
        catalog.add_console(nes);

        // SNES console
        let mut snes = Console::new("Super Nintendo".to_string(), Category::Snes);
        snes.add_game(CatalogGame::from_filename("Donkey Kong Country.sfc", Category::Snes));
        snes.add_game(CatalogGame::from_filename("Final Fantasy VI.sfc", Category::Snes));
        catalog.add_console(snes);

        // Verify consoles exist and have correct game counts
        assert_eq!(catalog.console_names().len(), 2);
        let nes_console = catalog.get_console("NES").unwrap();
        assert_eq!(nes_console.count(), 2);
        let snes_console = catalog.get_console("Super Nintendo").unwrap();
        assert_eq!(snes_console.count(), 2);

        // Verify search across consoles
        let results = catalog.search("Mario");
        assert_eq!(results.len(), 1);
    }

    #[test]
    fn test_catalog_all_games_with_covers() {
        // Test that all games across consoles can be retrieved with their cover info
        let mut catalog = Catalog::new();

        let mut console = Console::new("Test".to_string(), Category::Other);
        let mut game1 = CatalogGame::from_filename("Game1.sfc", Category::Other);
        game1.set_cover("/covers/g1.png".to_string(), true);
        let mut game2 = CatalogGame::from_filename("Game2.sfc", Category::Other);
        game2.set_cover("/covers/g2.png".to_string(), false);
        console.add_game(game1);
        console.add_game(game2);
        catalog.add_console(console);

        let all = catalog.all_games();
        assert_eq!(all.len(), 2);
        assert_eq!(all[0].cover_path(), Some("/covers/g1.png"));
        assert!(all[0].is_custom_cover);
        assert_eq!(all[1].cover_path(), Some("/covers/g2.png"));
        assert!(!all[1].is_custom_cover);
    }
}
