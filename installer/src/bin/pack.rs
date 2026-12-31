//! Prepara lo que lleva dentro el instalador: `pack <carpeta> <archivo>`.

use std::process::ExitCode;

#[cfg(windows)]
fn main() -> ExitCode {
    use std::path::Path;

    use installer::archive::{collect, join};
    use installer::compression::compress;

    let arguments: Vec<_> = std::env::args_os().skip(1).collect();
    let [folder, output] = arguments.as_slice() else {
        eprintln!("Uso: pack <carpeta> <archivo>");
        return ExitCode::from(2);
    };
    let result = collect(Path::new(folder))
        .map_err(|error| error.to_string())
        .and_then(|files| {
            let packed = compress(&join(&files)).map_err(|error| error.to_string())?;

            std::fs::write(output, &packed).map_err(|error| error.to_string())?;
            Ok((files.len(), packed.len()))
        });

    match result {
        Ok((count, size)) => {
            println!("{count} archivos, {size} bytes.");
            ExitCode::SUCCESS
        }
        Err(problem) => {
            eprintln!("No se pudo empaquetar {}: {problem}", folder.display());
            ExitCode::FAILURE
        }
    }
}

#[cfg(not(windows))]
fn main() -> ExitCode {
    eprintln!("{}", installer::ONLY_WINDOWS);
    ExitCode::FAILURE
}
