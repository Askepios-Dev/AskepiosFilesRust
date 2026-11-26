use std::fs;

fn obtener_carpeta_destino(extension: &str) -> &str {
    match extension {
        "jpg" | "jpeg" | "png" | "gif" => "Imagenes",
        "mp4" | "mkv" | "avi" => "Videos",
        "mp3" | "wav" | "flac" => "Musica",
        "pdf" | "txt" | "docx" | "odt" | "md" => "Documentos",
        "zip" | "rar" | "tar" | "gz" => "Comprimidos",
        _ => "Otros",
    }
}

fn main() {
    let ruta = "/home/askepios/carpeta_prueba";
    let entradas = fs::read_dir(ruta).expect("No se pudo leer la carpeta...");

    for entrada in entradas {
        let entrada = entrada.expect("Error al leer entrada");
        let path = entrada.path();

        if path.is_file() {
            let ext = match path.extension() {
                Some(e) => e.to_str().unwrap_or(""),
                None => "",
            };

            let carpeta_destino = obtener_carpeta_destino(ext);

            let ruta_base = std::path::Path::new(ruta);
            let ruta_carpeta_destino = ruta_base.join(carpeta_destino);

            fs::create_dir_all(&ruta_carpeta_destino).expect("No se pudo crear la carpeta");

            let nombre_archivo = path.file_name().unwrap();

            let mut ruta_archivo_final = ruta_carpeta_destino.join(nombre_archivo);
            let mut contador = 1;

            while ruta_archivo_final.exists() {
                let stem = path.file_stem().unwrap().to_str().unwrap();
                let ext_str = path.extension().unwrap_or_default().to_str().unwrap();

                let nuevo_nombre = if ext_str.is_empty() {
                    format!("{}_{}", stem, contador)
                } else {
                    format!("{}_{}.{}", stem, contador, ext_str)
                };

                ruta_archivo_final = ruta_carpeta_destino.join(nuevo_nombre);
                contador += 1;
            }

            fs::rename(&path, &ruta_archivo_final).expect("No se pudo mover el archivo");
            println!("Movido: {:?} -> {:?}", nombre_archivo, ruta_archivo_final);
        }
    }
}
