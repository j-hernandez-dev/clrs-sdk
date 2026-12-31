//! Un programa dentro de un ejecutable.
//!
//! Va al final, detrás de todo lo demás, y el sistema no lo mira: el ejecutable se abre igual. Primero están las imágenes de sus
//! iconos y después su bytecode. Lo último es cuánto ocupa cada cosa y una marca, que es lo primero que se busca al abrirlo.

use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::sync::Arc;

use bytecode::Program;

/// Lo último de un ejecutable que lleva un programa.
const MARK: &[u8; 16] = b"CLRS-PROGRAMA-02";
/// Lo que ocupan las dos longitudes y la marca.
const TAIL: usize = 8 + 8 + MARK.len();

/// Las imágenes que elige un programa como icono, por el archivo que nombra.
pub type Icons = Vec<(String, Arc<[u8]>)>;

/// Lo que lleva dentro un ejecutable.
#[derive(Debug)]
pub struct Package {
    /// Su programa.
    pub program: Program,
    /// Las imágenes que usa como icono.
    pub icons: Icons,
}

/// Añade un programa a un ejecutable.
pub fn attach(executable: &mut Vec<u8>, package: &Package) {
    let icons = write_icons(&package.icons);
    let program = package.program.to_bytes();

    for part in [&icons, &program] {
        executable.extend_from_slice(part);
    }
    for part in [&icons, &program] {
        executable.extend_from_slice(&(part.len() as u64).to_le_bytes());
    }
    executable.extend_from_slice(MARK);
}

/// Lo que lleva este ejecutable. Nada, si no lleva ningún programa.
pub fn own_package() -> Result<Option<Package>, String> {
    let explain =
        |error: io::Error| format!("No se pudo leer el programa de este ejecutable: {error}");
    let Some((icons, program)) = std::env::current_exe()
        .and_then(File::open)
        .and_then(read_attached)
        .map_err(explain)?
    else {
        return Ok(None);
    };

    Ok(Some(Package {
        program: Program::from_bytes(&program).map_err(|error| error.to_string())?,
        icons: read_icons(&icons).ok_or_else(|| explain(io::ErrorKind::InvalidData.into()))?,
    }))
}

/// Cada nombre y cada imagen, con su longitud delante.
fn write_icons(icons: &Icons) -> Vec<u8> {
    let mut bytes = Vec::new();

    for part in icons
        .iter()
        .flat_map(|(name, picture)| [name.as_bytes(), picture])
    {
        bytes.extend_from_slice(&(part.len() as u64).to_le_bytes());
        bytes.extend_from_slice(part);
    }
    bytes
}

fn read_icons(mut bytes: &[u8]) -> Option<Icons> {
    let mut icons = Vec::new();
    let next = |bytes: &mut &[u8]| {
        let (length, rest) = bytes.split_first_chunk()?;
        let (part, rest) =
            rest.split_at_checked(usize::try_from(u64::from_le_bytes(*length)).ok()?)?;

        *bytes = rest;
        Some(part.to_vec())
    };

    while !bytes.is_empty() {
        let name = String::from_utf8(next(&mut bytes)?).ok()?;

        icons.push((name, next(&mut bytes)?.into()));
    }
    Some(icons)
}

/// Las imágenes y el bytecode.
fn read_attached(mut executable: impl Read + Seek) -> io::Result<Option<(Vec<u8>, Vec<u8>)>> {
    let end = executable.seek(SeekFrom::End(0))?;
    let Some(tail_start) = end.checked_sub(TAIL as u64) else {
        return Ok(None);
    };
    let mut lengths = [[0; 8]; 2];
    let mut mark = [0; MARK.len()];

    executable.seek(SeekFrom::Start(tail_start))?;
    for length in &mut lengths {
        executable.read_exact(length)?;
    }
    executable.read_exact(&mut mark)?;
    if &mark != MARK {
        return Ok(None);
    }

    let damaged = || io::Error::from(io::ErrorKind::InvalidData);
    let lengths = lengths.map(u64::from_le_bytes);
    let start = lengths[0]
        .checked_add(lengths[1])
        .and_then(|length| tail_start.checked_sub(length))
        .ok_or_else(damaged)?;

    executable.seek(SeekFrom::Start(start))?;

    let mut read = |length: u64| {
        let mut bytes = vec![0; usize::try_from(length).map_err(|_| damaged())?];

        executable.read_exact(&mut bytes)?;
        Ok::<_, io::Error>(bytes)
    };

    Ok(Some((read(lengths[0])?, read(lengths[1])?)))
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::*;

    #[test]
    fn a_program_is_found_at_the_end() {
        let package = Package {
            program: Program {
                files: vec!["programa.clrs".to_owned()],
                ..Program::default()
            },
            icons: vec![
                ("logo.png".to_owned(), b"imagen"[..].into()),
                ("ícono.ico".to_owned(), b""[..].into()),
            ],
        };
        let mut executable = b"todo lo demas".to_vec();

        assert_eq!(read_attached(Cursor::new(&executable)).unwrap(), None);
        attach(&mut executable, &package);

        let (icons, program) = read_attached(Cursor::new(&executable)).unwrap().unwrap();

        assert_eq!(program, package.program.to_bytes());
        assert_eq!(read_icons(&icons), Some(package.icons));
        // A medio descargar, no está.
        executable.pop();
        assert_eq!(read_attached(Cursor::new(&executable)).unwrap(), None);
        assert_eq!(read_attached(Cursor::new(b"")).unwrap(), None);
    }

    #[test]
    fn icons_that_are_cut_are_not_read() {
        let bytes = write_icons(&vec![("a".to_owned(), b"bc"[..].into())]);

        assert_eq!(read_icons(&[]), Some(Vec::new()));
        for length in 1..bytes.len() {
            assert_eq!(read_icons(&bytes[..length]), None, "{length}");
        }
    }

    #[test]
    fn a_wrong_length_is_an_error() {
        for lengths in [[0, u64::MAX], [u64::MAX, 1], [3, 2]] {
            let mut executable = vec![0; 4];

            for length in lengths {
                executable.extend_from_slice(&length.to_le_bytes());
            }
            executable.extend_from_slice(MARK);
            assert!(read_attached(Cursor::new(&executable)).is_err());
        }
    }
}
