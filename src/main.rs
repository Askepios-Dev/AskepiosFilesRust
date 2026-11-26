use std::fs;

fn main() {
   let ruta = "/home/askepios/carpeta_prueba";
   let entradas = fs::read_dir(ruta).expect("No se pudo leer la carpeta...");

    for entrada in entradas {
        let entrada = entrada.expect("Error al leer la entrada...");
        let path = entrada.path();

        if path.is_file() {
            println!("Archivo encontrado: {:?}", path.file_name().unwrap());

            match path.extension() {
                Some(extension) => {
                    let ext = extension.to_str().unwrap_or("");

                    let carpeta_destino = match ext {
                        "jpg" | "jpeg" | "png" | "gif" => "Imagenes",
                        "mp4" | "mkv" | "avi" => "Videos",
                        "mp3" | "flac" | "wav" => "Musica",
                        "pdf" | "docx" | "txt" | "odt" => "Documentos",
                        "zip" | "rar" | "tar" | "gz" => "Comprimidos",
                        _ => "Otros",
                    };

                    println!(" -> Se movera a: {}", carpeta_destino);
                }
                None => {
                    println!(" -> No tiene extencion... ira a: Otros");
                }
            }
        }
    }
}
