---
name: Adaptadores de emuladores
description: Guía para configurar y lanzar ejecutables de emuladores instalados por el usuario.
---
Modela cada emulador con su ejecutable, plataformas y plantilla de argumentos.
Pasa cada argumento por separado mediante std::process::Command. Comprueba
las rutas y comunica claramente los fallos al iniciar o terminar un proceso.
Prueba primero la construcción de argumentos con rutas ficticias.
