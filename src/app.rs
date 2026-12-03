/// Core application structure for Emulai.
/// Estructura principal de la aplicación Emulai.
/// Maneja el ciclo de vida de la aplicación y el cambio de idioma.

use std::fmt;

// Version of the Emulai application.
pub const VERSION: &str = "0.1.0-alpha.1";

// Application languages static array.
const EMULAI_LANGUAGES: &[&str] = &["Español", "English"];

// Error type for the application.
#[derive(Debug)]
pub struct AppError {
    pub message: String,
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for AppError {}

/// Main application structure.
pub struct EmulaiApp {
    /// Current language index (0 = Spanish, 1 = English)
    language: usize,
    /// Application configuration
    config: AppConfig,
}

/// Application configuration.
#[derive(Clone)]
pub struct AppConfig {
    /// Selected language index
    pub language: usize,
    /// Emulator path configuration
    pub emulator_path: Option<String>,
    /// Library root directory
    pub library_root: Option<String>,
}

impl EmulaiApp {
    /// Creates a new application instance.
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        Ok(EmulaiApp {
            language: 0, // 0 = Spanish, 1 = English
            config: AppConfig {
                language: 0,
                emulator_path: None,
                library_root: None,
            },
        })
    }

    /// Returns the current version of the application.
    pub fn version(&self) -> String {
        VERSION.to_string()
    }

    /// Gets the current display language.
    pub fn language(&self) -> &str {
        &EMULAI_LANGUAGES[self.language]
    }

    /// Returns the index of the current language.
    pub fn language_index(&self) -> usize {
        self.language
    }

    /// Switches the application language.
    pub fn set_language(&mut self, lang_index: usize) {
        if lang_index < EMULAI_LANGUAGES.len() {
            self.language = lang_index;
        }
    }

    /// Returns available languages as slices.
    pub fn languages() -> &'static [&'static str] {
        EMULAI_LANGUAGES
    }

    /// Translates a key to the current language.
    pub fn translate(&self, key: &str) -> String {
        match key {
            "app_title" => self.app_title(),
            "welcome" => self.welcome_message(),
            "error_unknown_emulator" => self.error_unknown_emulator(),
            "config_emulator_path" => self.config_emulator_path(),
            _ => key.to_string(),
        }
    }

    /// Returns the application title in the current language.
    pub fn app_title(&self) -> String {
        "Emulai".to_string()
    }

    /// Returns the welcome message in the current language.
    pub fn welcome_message(&self) -> String {
        match self.language {
            0 => "Bienvenido a Emulai".to_string(),
            1 => "Welcome to Emulai".to_string(),
            _ => "Welcome to Emuli".to_string(),
        }
    }

    /// Returns the error message for unknown emulator in the current language.
    pub fn error_unknown_emulator(&self) -> String {
        match self.language {
            0 => "Emulador desconocido".to_string(),
            1 => "Unknown emulator".to_string(),
            _ => "Unknown emulator".to_string(),
        }
    }

    /// Returns the emulator path config label in the current language.
    pub fn config_emulator_path(&self) -> String {
        match self.language {
            0 => "Ruta del emulador:".to_string(),
            1 => "Emulator path:".to_string(),
            _ => "Emulator path:".to_string(),
        }
    }

    /// Runs the application event loop.
    pub fn run(&mut self) {
        println!("{}", self.translate("app_title"));
        println!("{}", self.translate("welcome"));
        println!("Idioma actual: {}", self.language());
        println!("Presione 'l' para cambiar de idioma o 'q' para salir.");

        // Simple text-based interface for demonstration
        let mut input = String::new();
        std::io::stdin().read_line(&mut input).unwrap();

        match input.trim() {
            "l" => {
                self.set_language((self.language + 1) % EMULAI_LANGUAGES.len());
                println!("Idioma cambiado a: {}", self.language());
                self.run();
            }
            "q" => {
                println!("Saliendo de Emulai...");
            }
            _ => {
                println!("Opción no reconocida");
            }
        }
    }
}

impl Default for EmulaiApp {
    fn default() -> Self {
        EmulaiApp::new().unwrap_or_else(|_| EmulaiApp {
            language: 0,
            config: AppConfig {
                language: 0,
                emulator_path: None,
                library_root: None,
            },
        })
    }
}
