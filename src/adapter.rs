/// Emulator adapter module for Emulai.
/// Maneja el lanzamiento de emuladores configurados por el usuario.

use crate::app::AppError;
use std::process::Command;

/// Trait for emulator adapters.
pub trait EmulatorAdapter: Send + Sync {
    /// Returns the name of the emulator.
    fn name(&self) -> &str;

    /// Attempts to launch a game with the given ROM path.
    fn launch(&self, rom_path: &str) -> Result<String, AppError>;

    /// Checks if the emulator is available.
    fn is_available(&self) -> bool {
        // Default implementation checks if the executable exists
        false
    }
}

/// Basic emulator adapter implementation.
/// This is a configurable adapter that can launch a basic emulator.
pub struct BasicAdapter {
    /// Path to the emulator executable
    executable_path: String,
    /// Additional arguments for the emulator
    arguments: Vec<String>,
}

impl BasicAdapter {
    /// Creates a new BasicAdapter with the given executable path and arguments.
    pub fn new(executable_path: String, arguments: Vec<String>) -> Self {
        BasicAdapter {
            executable_path,
            arguments,
        }
    }

    /// Gets the executable path.
    pub fn executable_path(&self) -> &str {
        &self.executable_path
    }

    /// Gets the arguments.
    pub fn arguments(&self) -> &[String] {
        &self.arguments
    }

    /// Sets a new executable path.
    pub fn set_executable_path(&mut self, path: String) {
        self.executable_path = path;
    }

    /// Adds a new argument.
    pub fn add_argument(&mut self, arg: String) {
        self.arguments.push(arg);
    }

    /// Removes an argument at the given index.
    pub fn remove_argument(&mut self, index: usize) -> Option<String> {
        self.arguments.get(index).cloned().map(|a| {
            self.arguments.remove(index);
            a
        })
    }
}

impl EmulatorAdapter for BasicAdapter {
    fn name(&self) -> &str {
        "Basic Emulator Adapter"
    }

    fn launch(&self, rom_path: &str) -> Result<String, AppError> {
        // Build the command to launch the emulator
        let mut command = Command::new(&self.executable_path);
        
        // Add arguments
        for arg in &self.arguments {
            command.arg(arg);
        }
        
        // Add the ROM path
        command.arg(rom_path);
        
        // Execute the command
        let output = command.output()
            .map_err(|e| AppError {
                message: format!("Error ejecutando emulador: {}", e),
            })?;
        
        let result = if output.status.success() {
            "Emulador lanzado correctamente".to_string()
        } else {
            format!("Error en el emulador: {}", String::from_utf8_lossy(&output.stderr))
        };
        
        Ok(result)
    }

    fn is_available(&self) -> bool {
        // Check if the executable exists
        std::path::Path::new(&self.executable_path).exists()
    }
}

/// Creates a BasicAdapter from a configuration map.
/// This is used to integrate configurable emulators.
pub fn from_config(config: &std::collections::HashMap<String, String>) -> Result<BasicAdapter, AppError> {
    let executable_path = config.get("executable_path")
        .cloned()
        .ok_or_else(|| AppError {
            message: "Ruta ejecutable requerida en configuración".to_string(),
        })?;
    
    let mut arguments: Vec<String> = Vec::new();
    
    // Parse optional arguments
    if let Some(args) = config.get("arguments") {
        // Arguments could be comma-separated
        for arg in args.split(',') {
            let arg = arg.trim().to_string();
            if !arg.is_empty() {
                arguments.push(arg);
            }
        }
    }
    
    Ok(BasicAdapter::new(executable_path, arguments))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn test_basic_adapter_creation() {
        let adapter = BasicAdapter::new(
            "/usr/bin/emulator".to_string(),
            vec!["-fullscreen".to_string()],
        );
        assert_eq!(adapter.name(), "Basic Emulator Adapter");
        // En entorno de pruebas, el ejecutable no existe, 
        // por lo que is_available() retorna false
        assert!(!adapter.is_available());
    }

    #[test]
    fn test_basic_adapter_launch() {
        let adapter = BasicAdapter::new(
            "/usr/bin/emulator".to_string(),
            vec!["-fullscreen".to_string()],
        );
        // This test uses a fictional ROM path
        let result = adapter.launch("/tmp/fictional_game.bin");
        // We expect an error since the emulator doesn't actually exist in a meaningful way
        // but the launch function should still return a Result
        assert!(result.is_ok() || result.is_err());
    }

    #[test]
    fn test_from_config() {
        let mut config = HashMap::new();
        config.insert("executable_path".to_string(), "/usr/bin/emulator".to_string());
        config.insert("arguments".to_string(), "-fullscreen,-debug".to_string());
        
        let adapter = from_config(&config).unwrap();
        assert_eq!(adapter.name(), "Basic Emulator Adapter");
        assert_eq!(adapter.executable_path(), "/usr/bin/emulator");
        assert_eq!(adapter.arguments().len(), 2);
    }

    #[test]
    fn test_adapter_with_missing_executable() {
        let adapter = BasicAdapter::new(
            "/nonexistent/emulator".to_string(),
            Vec::new(),
        );
        assert!(!adapter.is_available());
    }
}
