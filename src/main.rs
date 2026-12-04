/// Main entry point for the Emulai application.
/// Punto de entrada principal para la aplicación Emulai.

// Core modules declarations
mod app;
mod adapter;
mod lang;
mod catalog;
mod test;

use app::EmulaiApp;
use test::print_test_games;
use std::error::Error;

// Horizontal logo for Emulai project presentation
const EMULAI_LOGO: &str = r#"   ▄▄▄▄▄▄▄▄▄▄▄  
  ▄█████████▄ ▄▄▄ 
 ███░░░░░░░░░███ ███
 ███▄▄▄▄▄▄▄▄▄███ ████
 ███░░░░░░░░░███ ███░░ 
 ███▄▄▄▄▄▄▄▄▄███ ░░░░ 
  █████████████▄ ████▄  
   ░░░░░░░░░░░░░░░░░░░░"#;

fn main() -> Result<(), Box<dyn Error>> {
    // Check for --version flag first
    if std::env::args().any(|arg| arg == "--version") {
        println!("emulai 0.1.0-alpha.2");
        return Ok(());
    }

    // Display the logo at startup
    println!("{}", EMULAI_LOGO);
    println!("emulai 0.1.0-alpha.2");
    println!();

    // Initialize the application
    let mut app = EmulaiApp::new()?;

    // Print fictional test games (for testing the core library)
    print_test_games();

    // Run the application event loop
    app.run();

    Ok(())
}
