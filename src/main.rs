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
                    println!(" -> Extension: {:?}", extension);
                }
                None => {
                    println!(" -> No tiene extencion...")
                }
            }

        }
    }
}
