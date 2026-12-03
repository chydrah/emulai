/// Language support module for Emulai.
/// Proporciona soporte multilingüe (español e inglés) para la interfaz.

/// Languages available in Emulai.
#[derive(Debug, Clone, PartialEq)]
pub enum Language {
    /// Spanish language
    Spanish,
    /// English language
    English,
}

impl Language {
    /// Returns the display name of the language.
    pub fn name(&self) -> &str {
        match self {
            Language::Spanish => "Español",
            Language::English => "English",
        }
    }

    /// Returns the localized string for a given key.
    pub fn translate(&self, key: &str) -> String {
        match (self, key) {
            (Language::Spanish, "app_title") => "Emulai".to_string(),
            (Language::Spanish, "welcome") => "Bienvenido a Emulai".to_string(),
            (Language::Spanish, "error_unknown_emulator") => "Emulador desconocido".to_string(),
            (Language::Spanish, "config_emulator_path") => "Ruta del emulador:".to_string(),
            (Language::English, "app_title") => "Emulai".to_string(),
            (Language::English, "welcome") => "Welcome to Emuli".to_string(),
            (Language::English, "error_unknown_emulator") => "Unknown emulator".to_string(),
            (Language::English, "config_emulator_path") => "Emulator path:".to_string(),
            _ => key.to_string(),
        }
    }
}

/// Converts a string index to a Language enum.
/// 0 = Spanish, 1 = English
pub fn from_index(index: usize) -> Language {
    match index {
        0 => Language::Spanish,
        _ => Language::English,
    }
}

/// Converts a Language enum to its index.
pub fn to_index(lang: &Language) -> usize {
    match lang {
        Language::Spanish => 0,
        Language::English => 1,
    }
}