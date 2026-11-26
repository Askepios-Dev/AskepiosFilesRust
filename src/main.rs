use std::fs;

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

            let carpeta_destino = match ext {
                "jpg" | "jpeg" | "png" | "gif" => "Imagenes",
                "mp4" | "mkv" | "avi" => "Videos",
                "mp3" | "wav" | "flac" => "Musica",
                "pdf" | "txt" | "docx" | "odt" => "Documentos",
                "zip" | "rar" | "tar" | "gz" => "Comprimidos",
                _ => "Otros",
            };

            let ruta_base = std::path::Path::new(ruta);
            let ruta_carpeta_destino = ruta_base.join(carpeta_destino);

            fs::create_dir_all(&ruta_carpeta_destino).expect("No se pudo crear la carpeta");

            let nombre_archivo = path.file_name().unwrap();
            let ruta_archivo_final = ruta_carpeta_destino.join(nombre_archivo);

            fs::rename(&path, &ruta_archivo_final).expect("No se pudo mover el archivo");

            println!("Movido: {:?} -> {:?}", nombre_archivo, carpeta_destino);
        }
    }
}
