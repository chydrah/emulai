# Emulai

Aplicación de escritorio para Windows 11 de 64 bits, escrita en Rust.
Gestiona una biblioteca local de ROMs y permite lanzar emuladores configurados por el usuario.

Empieza por un núcleo Rust comprobable sin interfaz gráfica. Mantén separadas
la biblioteca, la configuración, los adaptadores de emuladores y la futura interfaz.
Usa archivos ficticios en las pruebas y trata las ROMs del usuario como archivos
de solo lectura. Mantén el código y los archivos del proyecto dentro de este repositorio.

Antes de entregar, informa en español de qué cambió, qué pruebas ejecutaste
y qué queda por validar en Windows. Las pruebas en Linux validan el núcleo portátil.
