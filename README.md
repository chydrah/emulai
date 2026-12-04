# Emulai

![Emulai](assets/marca/emulai-logo.png)

Emulai es un proyecto de aplicación de escritorio en Rust para Windows 11 de 64 bits. Su objetivo es organizar una biblioteca local de ROMs y abrir cada juego con un emulador instalado y configurado por el usuario.

**Estado actual:** última versión publicada, **0.1.0-alpha.2**.

## Métricas del proyecto

| Métrica | Valor |
|---|---:|
| Líneas de código Rust de la aplicación | 1.080 |
| Tokens de IA registrados en total | 53.071.668 |

| Modelo | Tokens registrados |
|---|---:|
| Nemotron 3.5 Lightning · OpenRouter | 53.015.161 |
| Qwen3 1.7B · Ollama | 56.137 |
| Nemotron 3.5 Embed 1B · OpenRouter | 360 |
| Gemma 4 26B A4B · OpenRouter | 10 |
| **Total** | **53.071.668** |

Código medido en el commit **6426b5d6666d**. Corte de telemetría: **04/12/2026 13:35:02, hora de Madrid**. La cobertura de la medición puede ser parcial.

## Planteamiento

![Arquitectura prevista de Emulai: interfaz, núcleo Rust, biblioteca local, configuración y adaptadores de emuladores](docs/diagramas/planteamiento.jpg)

- **Biblioteca local.** Catalogar las carpetas elegidas por el usuario según sus extensiones configuradas. El escáner conservará los archivos originales y tratará los nombres Unicode, espacios y diferencias de mayúsculas.
- **Configuración y adaptadores.** Asociar plataformas con los emuladores configurados por el usuario, comprobar las rutas y construir los argumentos de lanzamiento por separado. Los errores de inicio se comunicarán desde la aplicación.
- **Interfaz de escritorio.** Consultar el catálogo y lanzar juegos desde Windows. El núcleo Rust concentrará la lógica que se puede probar con archivos ficticios y directorios temporales.

## Desarrollo de una versión

![Flujo de una versión de Emulai: planificación, revisión independiente, pruebas Windows x64, preproducción, producción y publicación](docs/diagramas/desarrollo.jpg)

1. **Planificar y validar el plan.** Definir el alcance, los criterios de aceptación y las pruebas. Un revisor independiente examina el plan. La implementación empieza por encargo explícito.
2. **Ejecutar y validar Test.** Ejecutar las pruebas Rust en Windows x64. La revisión técnica queda vinculada al commit y al intento que superó Test.
3. **Preparar y validar el candidato.** Compilar el ejecutable, verificar que arranca con `--version` y comprobar su huella SHA‑256. El dictamen identifica el artefacto exacto y lo emite un revisor distinto de sus autores.
4. **Promover y publicar.** Promover el candidato validado y verificar la versión publicada. Las alphas y betas requieren las validaciones técnicas. Las releases estables requieren además la autorización del propietario para ese candidato.

La IA apoya la planificación, la programación por encargo, la revisión, el análisis de estado y la preparación de borradores. El registro del proyecto conserva la evidencia técnica que sostiene cada avance.
