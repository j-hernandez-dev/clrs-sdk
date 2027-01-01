//! Las funciones que usan archivos.

use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind, Read, Write};
use std::path::{self, Component, Path, PathBuf, Prefix, is_separator};
use std::time::SystemTime;

use super::arrays::MAXIMUM_ITEMS;
use super::{Answer, Context, moment, text};
use crate::text::Units;
use crate::value::{Packed, TextRef, Value};

/// Una ruta, como la escribió el programa y donde está.
struct Place {
    written: String,
    path: PathBuf,
}

impl Context<'_, '_> {
    fn place(&mut self, path: TextRef) -> Place {
        let written = self.written(path);
        let path = self
            .outside
            .folder
            .as_ref()
            .map_or_else(|| PathBuf::from(&written), |folder| folder.join(&written));

        Place { written, path }
    }

    /// Lo que se va a guardar, que es el segundo argumento.
    fn content(&mut self, arguments: &[Packed]) -> String {
        let content = self.text_of(arguments[1]);

        self.count_work(self.heap.text_length(content));
        self.written(content)
    }

    /// Lo que hace algo con el archivo que dice el primer argumento.
    fn with_file<T>(
        &mut self,
        arguments: &[Packed],
        run: impl FnOnce(&Path) -> io::Result<T>,
    ) -> Result<T, String> {
        let place = self.place(text(arguments));
        // Una ruta vacía no es la carpeta donde está el programa.
        let result = if place.written.is_empty() {
            Err(ErrorKind::NotFound.into())
        } else {
            run(&place.path)
        };

        result.map_err(|error| place.explain(&error))
    }

    /// Lo mismo con uno que puede no existir. Entonces no se hace nada, y da el valor de empezar.
    fn with_found<T: Default>(
        &mut self,
        arguments: &[Packed],
        run: impl FnOnce(&Path) -> io::Result<T>,
    ) -> Result<T, String> {
        if self.heap.text_length(text(arguments)) == 0 {
            return Ok(T::default());
        }
        self.with_file(arguments, |path| match run(path) {
            Err(error)
                if matches!(
                    error.kind(),
                    ErrorKind::NotFound | ErrorKind::NotADirectory | ErrorKind::InvalidFilename
                ) =>
            {
                Ok(T::default())
            }
            result => result,
        })
    }

    /// El archivo que se mueve o se copia, que tiene que existir, y dónde va a estar.
    fn both_places(&mut self, arguments: &[Packed]) -> Result<(Place, Place), String> {
        let Value::Text(destination) = arguments[1].value() else {
            return Err(self.explain_kind(1, "una cadena", arguments[1]));
        };
        let origin = self.place(text(arguments));

        if origin.written.is_empty() || !origin.path.is_file() {
            return Err(if !origin.written.is_empty() && origin.path.is_dir() {
                origin.explain(&ErrorKind::IsADirectory.into())
            } else {
                format!("No existe el archivo «{}».", origin.written)
            });
        }
        Ok((origin, self.place(destination)))
    }
}

impl Place {
    /// Qué pasó al usarla.
    fn explain(&self, error: &io::Error) -> String {
        // Algunas versiones de Windows dicen que `a.txt/b.txt` no es un nombre, y lo que pasa es que `a.txt` no es una carpeta.
        if matches!(
            error.kind(),
            ErrorKind::InvalidFilename | ErrorKind::InvalidInput
        ) && !self.has_folder()
        {
            return self.explain(&ErrorKind::NotADirectory.into());
        }
        explain(error, &self.written, self.path.is_dir())
    }

    /// Si existe la carpeta donde está. Sin ninguna, es la del proceso.
    fn has_folder(&self) -> bool {
        self.path
            .parent()
            .is_none_or(|folder| folder.as_os_str().is_empty() || folder.is_dir())
    }

    /// Falla si no se puede crear un archivo aquí sin sustituir nada.
    fn check_free(&self) -> Result<(), String> {
        let is_missing =
            self.written.is_empty() || self.written.ends_with(is_separator) || !self.has_folder();

        if !self.written.is_empty() && self.path.is_dir() {
            Err(format!(
                "«{}» es una carpeta. Escribe también el nombre del archivo nuevo.",
                self.written
            ))
        } else if is_missing {
            Err(self.explain(&ErrorKind::NotFound.into()))
        } else if is_device(&self.path) {
            Err(self.explain(&ErrorKind::InvalidFilename.into()))
        } else if self.path.symlink_metadata().is_ok() {
            Err(self.explain(&ErrorKind::AlreadyExists.into()))
        } else {
            Ok(())
        }
    }

    /// Si las dos son el mismo archivo, aunque estén escritas de otra forma. Un enlace es otro, porque se puede quitar.
    fn is_same(&self, other: &Self) -> bool {
        let real = |place: &Self| {
            (!place.path.is_symlink())
                .then(|| place.path.canonicalize().ok())
                .flatten()
        };

        real(self).is_some_and(|path| real(other) == Some(path))
    }

    /// Crea en otro sitio, donde no hay nada, un archivo con lo que tiene éste. Si no puede terminarlo, lo quita.
    fn copy_to(&self, destination: &Self, keeps_time: bool) -> Result<(), String> {
        let fill = |from: &mut File, to: &mut File| {
            let found = from.metadata()?;

            // No todos los discos guardan los permisos o la hora, y lo que importa es lo que contiene. Los permisos van antes:
            // nadie puede leer una copia a medias de lo que no podía leer.
            let _ = to.set_permissions(found.permissions());
            io::copy(from, to)?;
            if keeps_time {
                let _ = found.modified().and_then(|time| to.set_modified(time));
            }
            Ok(())
        };
        let mut from = File::open(&self.path).map_err(|error| self.explain(&error))?;
        let mut to = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&destination.path)
            .map_err(|error| destination.explain(&error))?;
        let result = fill(&mut from, &mut to);

        drop(to);
        result.map_err(|error: io::Error| {
            // Si tampoco se puede, ya se dice por qué falló.
            let _ = fs::remove_file(&destination.path);
            destination.explain(&error)
        })
    }

    /// Lo lleva a otro disco: lo copia, y después quita el de aquí.
    fn carry_to(&self, destination: &Self) -> Result<(), String> {
        self.copy_to(destination, true)?;
        fs::remove_file(&self.path).map_err(|error| {
            // Se queda donde estaba.
            let _ = fs::remove_file(&destination.path);
            self.explain(&error)
        })
    }
}

/// Qué pasó con un archivo.
fn explain(error: &io::Error, path: &str, is_folder: bool) -> String {
    match error.kind() {
        ErrorKind::NotFound | ErrorKind::NotADirectory => {
            format!("No existe la carpeta de «{path}».")
        }
        ErrorKind::IsADirectory => format!("«{path}» es una carpeta, no un archivo."),
        // Windows no distingue una carpeta de un archivo que no se puede abrir.
        ErrorKind::PermissionDenied if is_folder => {
            format!("«{path}» es una carpeta, no un archivo.")
        }
        ErrorKind::PermissionDenied => format!("No hay permiso para usar «{path}»."),
        ErrorKind::AlreadyExists => {
            format!("Ya existe «{path}». Bórralo antes con «EliminarArchivo» o elige otro nombre.")
        }
        ErrorKind::StorageFull => format!("No queda espacio en el disco para «{path}»."),
        ErrorKind::ReadOnlyFilesystem => format!("«{path}» está en un disco de sólo lectura."),
        // Por ejemplo, con el carácter nulo, demasiado largo o, en Windows, con un `?`.
        ErrorKind::InvalidInput | ErrorKind::InvalidFilename => {
            format!("«{path}» no puede ser el nombre de un archivo.")
        }
        _ if is_busy(error) => format!("Otro programa está usando «{path}»."),
        _ => {
            let code = error
                .raw_os_error()
                .map_or_else(|| error.kind().to_string(), |code| format!("error {code}"));

            format!("No se pudo usar el archivo «{path}» ({code}).")
        }
    }
}

/// Si Windows lo toma por un aparato, como `NUL` o `COM1`, y no por un archivo. Lo que se mueve ahí se pierde.
fn is_device(path: &Path) -> bool {
    path::absolute(path).is_ok_and(|path| {
        matches!(
            path.components().next(),
            Some(Component::Prefix(prefix)) if matches!(prefix.kind(), Prefix::DeviceNS(_))
        )
    })
}

/// Si otro programa no deja usar un archivo.
fn is_busy(error: &io::Error) -> bool {
    error.kind() == ErrorKind::ResourceBusy
        || cfg!(windows) && matches!(error.raw_os_error(), Some(32 | 33))
}

pub(super) fn read(context: &mut Context<'_, '_>, arguments: &[Packed]) -> Answer {
    let bytes = context.with_found(arguments, |path| fs::read(path))?;

    context.count_work(bytes.len());
    context.new_text(Units::from(&*String::from_utf8_lossy(&bytes)))
}

/// `LeerBytes(ruta)`
pub(super) fn read_bytes(context: &mut Context<'_, '_>, arguments: &[Packed]) -> Answer {
    let bytes = context.with_found(arguments, |path| {
        let mut bytes = Vec::new();

        // De uno demasiado grande basta con saber que lo es.
        File::open(path)?
            .take(MAXIMUM_ITEMS as u64 + 1)
            .read_to_end(&mut bytes)?;
        Ok(bytes)
    })?;

    context.count_work(bytes.len());
    context.new_byte_array(&bytes)
}

pub(super) fn exists(context: &mut Context<'_, '_>, arguments: &[Packed]) -> Answer {
    let is_file = context.with_file(arguments, |path| Ok(path.is_file()));

    Ok(Value::Boolean(is_file.unwrap_or(false)))
}

pub(super) fn size(context: &mut Context<'_, '_>, arguments: &[Packed]) -> Answer {
    let size = context.with_found(arguments, |path| Ok(fs::metadata(path)?.len()))?;

    #[allow(clippy::cast_precision_loss, reason = "ninguno es tan grande")]
    Ok(Value::Number(size as f64))
}

/// `UltimaModificacion(ruta)`
pub(super) fn modified(context: &mut Context<'_, '_>, arguments: &[Packed]) -> Answer {
    let time = context.with_found(arguments, |path| {
        let found = fs::metadata(path)?;

        if found.is_dir() {
            return Err(ErrorKind::IsADirectory.into());
        }
        found.modified().map(Some)
    })?;
    let Some(time) = time else {
        return Ok(Value::Null);
    };
    let seconds = seconds_of(time);
    let local = seconds + (context.outside.local_offset)(seconds);

    context.new_text(Units::from(moment::describe(local).as_str()))
}

/// Los segundos que pasaron desde que empezó 1970. Antes, son negativos.
fn seconds_of(time: SystemTime) -> i64 {
    let whole = |seconds| i64::try_from(seconds).expect("ningún disco guarda una fecha así");

    match time.duration_since(SystemTime::UNIX_EPOCH) {
        Ok(after) => whole(after.as_secs()),
        Err(error) => {
            let before = error.duration();

            -whole(before.as_secs()) - i64::from(before.subsec_nanos() > 0)
        }
    }
}

/// Un archivo que ya existe se queda vacío.
pub(super) fn create(context: &mut Context<'_, '_>, arguments: &[Packed]) -> Answer {
    context.with_file(arguments, |path| fs::write(path, ""))?;
    Ok(Value::Null)
}

/// Añade al final de lo que ya tiene el archivo.
pub(super) fn append(context: &mut Context<'_, '_>, arguments: &[Packed]) -> Answer {
    let content = context.content(arguments);

    context.with_file(arguments, |path| {
        OpenOptions::new()
            .append(true)
            .create(true)
            .open(path)?
            .write_all(content.as_bytes())
    })?;
    Ok(Value::Null)
}

/// `SobrescribirArchivo(ruta, contenido)`
pub(super) fn overwrite(context: &mut Context<'_, '_>, arguments: &[Packed]) -> Answer {
    let content = context.content(arguments);

    context.with_file(arguments, |path| fs::write(path, content))?;
    Ok(Value::Null)
}

/// `EscribirBytes(ruta, bytes)`. Si algo no es un byte, no toca el archivo.
pub(super) fn write_bytes(context: &mut Context<'_, '_>, arguments: &[Packed]) -> Answer {
    let bytes = context.bytes(arguments, 1)?;

    context.with_file(arguments, |path| fs::write(path, bytes))?;
    Ok(Value::Null)
}

/// `MoverArchivo(origen, destino)`. Uno que ya está ahí sólo cambia las mayúsculas de su nombre.
pub(super) fn relocate(context: &mut Context<'_, '_>, arguments: &[Packed]) -> Answer {
    let (origin, destination) = context.both_places(arguments)?;

    if !origin.is_same(&destination) {
        destination.check_free()?;
    }
    fs::rename(&origin.path, &destination.path).or_else(|error| match error.kind() {
        ErrorKind::CrossesDevices => origin.carry_to(&destination),
        // No se sabe cuál de los dos sitios no lo permite.
        ErrorKind::PermissionDenied => Err(format!(
            "No hay permiso para mover «{}» a «{}».",
            origin.written, destination.written
        )),
        _ if is_busy(&error) => Err(origin.explain(&error)),
        _ => Err(destination.explain(&error)),
    })?;
    Ok(Value::Null)
}

/// `CopiarArchivo(origen, destino)`
pub(super) fn copy(context: &mut Context<'_, '_>, arguments: &[Packed]) -> Answer {
    let (origin, destination) = context.both_places(arguments)?;

    // Aquí no se puede aconsejar borrar el destino: se perdería lo que se quiere copiar.
    if origin.is_same(&destination) {
        return Err(format!(
            "«{}» es el mismo archivo que «{}». Elige otro nombre para la copia.",
            destination.written, origin.written
        ));
    }
    destination.check_free()?;
    origin.copy_to(&destination, false)?;
    Ok(Value::Null)
}

/// Borrar uno que no existe no es un error.
pub(super) fn delete(context: &mut Context<'_, '_>, arguments: &[Packed]) -> Answer {
    context.with_found(arguments, |path| fs::remove_file(path))?;
    Ok(Value::Null)
}

#[cfg(test)]
mod tests {
    use std::fs::{self, File};
    use std::io::ErrorKind;
    use std::path::Path;
    use std::time::{Duration, SystemTime};

    use super::{Place, seconds_of};

    fn place(folder: &Path, name: &str) -> Place {
        Place {
            written: name.to_owned(),
            path: folder.join(name),
        }
    }

    #[test]
    fn a_file_carried_to_another_disk_is_the_same() {
        let folder = std::env::temp_dir().join(format!("clrs-carry-{}", std::process::id()));
        let old = SystemTime::UNIX_EPOCH + Duration::from_secs(951_827_696);
        let (origin, destination) = (place(&folder, "a"), place(&folder, "b"));

        fs::create_dir(&folder).unwrap();
        fs::write(&origin.path, "a").unwrap();
        File::options()
            .write(true)
            .open(&origin.path)
            .unwrap()
            .set_modified(old)
            .unwrap();

        let is_carried = origin.carry_to(&destination);
        let content = fs::read_to_string(&destination.path).unwrap();
        let time = fs::metadata(&destination.path).unwrap().modified().unwrap();
        let is_left = origin.path.exists();

        // Si entre tanto alguien puso algo ahí, se queda.
        let again = destination.carry_to(&destination);
        let content_again = fs::read_to_string(&destination.path).unwrap();

        fs::remove_dir_all(&folder).unwrap();
        assert_eq!(is_carried, Ok(()));
        assert_eq!((content.as_str(), time, is_left), ("a", old, false));
        assert!(again.is_err_and(|problem| problem.starts_with("Ya existe «b».")));
        assert_eq!(content_again, "a");
    }

    /// Cada versión de Windows da un error distinto, y el mensaje es el mismo.
    #[test]
    fn a_missing_folder_is_not_an_invalid_name() {
        let folder = std::env::temp_dir().join(format!("clrs-names-{}", std::process::id()));
        let kinds = [ErrorKind::InvalidFilename, ErrorKind::InvalidInput];

        fs::create_dir(&folder).unwrap();
        fs::write(folder.join("a.txt"), "a").unwrap();

        let messages = kinds.map(|kind| {
            ["a.txt/b.txt", "no/b.txt", "b?.txt"]
                .map(|name| place(&folder, name).explain(&kind.into()))
        });
        let moved =
            ["a.txt/b.txt", "no/b.txt", "b.txt"].map(|name| place(&folder, name).check_free());

        fs::remove_dir_all(&folder).unwrap();
        for messages in messages {
            assert_eq!(
                messages,
                [
                    "No existe la carpeta de «a.txt/b.txt».",
                    "No existe la carpeta de «no/b.txt».",
                    "«b?.txt» no puede ser el nombre de un archivo.",
                ]
            );
        }
        // Al mover y al copiar se sabe sin preguntar al sistema.
        assert_eq!(
            moved,
            [
                Err("No existe la carpeta de «a.txt/b.txt».".to_owned()),
                Err("No existe la carpeta de «no/b.txt».".to_owned()),
                Ok(()),
            ]
        );
        // Uno sin carpeta está en la del proceso.
        assert_eq!(
            place(Path::new(""), "b?.txt").explain(&ErrorKind::InvalidFilename.into()),
            "«b?.txt» no puede ser el nombre de un archivo."
        );
    }

    #[test]
    fn a_moment_before_1970_has_negative_seconds() {
        let start = SystemTime::UNIX_EPOCH;

        assert_eq!(seconds_of(start + Duration::from_millis(1900)), 1);
        assert_eq!(seconds_of(start), 0);
        assert_eq!(seconds_of(start - Duration::from_millis(100)), -1);
        assert_eq!(seconds_of(start - Duration::from_secs(2)), -2);
    }
}
