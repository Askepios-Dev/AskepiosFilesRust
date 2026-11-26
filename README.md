# Organizador de Archivos en Rust 🦀

Un pequeño script escrito en Rust para organizar automáticamente los archivos de una carpeta (como `~/Descargas`) en subcarpetas según su extensión.

## Características actuales
* [x] Leer el contenido de un directorio.
* [x] Diferenciar entre archivos y carpetas.
* [x] Detectar la extensión de los archivos.
* [x] Clasificar el destino según la extensión (Imágenes, Videos, Música, Documentos, Comprimidos).

## Requisitos
* Rust (instalado vía `rustup` o `pacman`).

## Cómo ejecutarlo
1. Clona el repositorio.
2. Modifica la ruta en el archivo `src/main.rs` si es necesario.
3. Ejecuta el proyecto:
   ```bash
   cargo run
