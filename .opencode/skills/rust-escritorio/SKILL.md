---
name: Rust de escritorio
description: Guía para arquitectura Rust, calidad del código y validación de Emulai en Windows 11 x64.
---
Mantén la lógica de negocio separada de la interfaz y de las API de Windows.
Usa Path y PathBuf para rutas. Devuelve errores con contexto y añade pruebas al núcleo.
Ejecuta cargo fmt --check, cargo clippy y cargo test cuando exista un proyecto Cargo.
Indica aparte las comprobaciones que requieran Windows 11 y el objetivo x86_64-pc-windows-msvc.
