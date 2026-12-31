//! Los ejecutables de Windows, que en su formato se llaman *Portable Executable*: si abren una consola y qué icono tienen.
//!
//! Se cambian sus bytes, sin pedírselo a Windows. Los números y los lugares son los de su documentación, *PE Format*.

/// Las clases de recurso que forman un icono: cada dibujo, y la lista que los reúne.
const ICON: u32 = 3;
const ICON_GROUP: u32 = 14;

/// La cabecera de un ejecutable.
struct Header {
    /// Dónde empieza.
    start: usize,
    /// Dónde empieza la lista de secciones.
    sections: usize,
    /// Cuántas son.
    count: usize,
}

/// Lo que ocupa cada sección en su lista.
const SECTION: usize = 40;
/// Dónde está cada dato, desde el comienzo de la cabecera.
const COUNT: usize = 6;
const OPTIONAL: usize = 24;
const DATA_SIZE: usize = OPTIONAL + 8;
const SECTION_ALIGNMENT: usize = OPTIONAL + 32;
const FILE_ALIGNMENT: usize = OPTIONAL + 36;
const IMAGE_SIZE: usize = OPTIONAL + 56;
const HEADERS_SIZE: usize = OPTIONAL + 60;
const CHECKSUM: usize = OPTIONAL + 64;
const SUBSYSTEM: usize = OPTIONAL + 68;
const RESOURCES: usize = OPTIONAL + 112 + 8 * 2;

fn short(bytes: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(*bytes.get(at..)?.first_chunk()?))
}

fn long(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(*bytes.get(at..)?.first_chunk()?))
}

/// Lo mismo, si es un lugar o un tamaño.
fn place(bytes: &[u8], at: usize) -> Option<usize> {
    long(bytes, at).map(|number| number as usize)
}

fn set(bytes: &mut [u8], at: usize, number: u32) {
    bytes[at..at + 4].copy_from_slice(&number.to_le_bytes());
}

impl Header {
    /// La de un ejecutable de 64 bits. Nada, si no lo es.
    fn read(executable: &[u8]) -> Option<Self> {
        /// Dónde dice el archivo en qué lugar está su cabecera.
        const PLACE: usize = 0x3C;
        const SIXTY_FOUR: u16 = 0x20B;

        let start = place(executable, PLACE)?;

        if executable.get(start..start.checked_add(4)?)? != b"PE\0\0"
            || short(executable, start + OPTIONAL)? != SIXTY_FOUR
        {
            return None;
        }

        let sections = start + OPTIONAL + usize::from(short(executable, start + 20)?);
        let count = usize::from(short(executable, start + COUNT)?);

        executable.get(sections..sections + SECTION * count)?;
        Some(Self {
            start,
            sections,
            count,
        })
    }

    /// En qué lugar del archivo está una dirección.
    fn place_of(&self, executable: &[u8], address: usize) -> Option<usize> {
        (0..self.count)
            .map(|index| self.sections + SECTION * index)
            .find_map(|section| {
                let start = place(executable, section + 12)?;
                let size = place(executable, section + 16)?;

                (start..start + size)
                    .contains(&address)
                    .then_some(address - start + place(executable, section + 20)?)
            })
    }
}

/// Hace que Windows abra una consola con un ejecutable que normalmente no la tiene. Dice si era uno de ésos.
///
/// Hace falta si el programa pide datos: sin consola no habría dónde escribirlos.
pub fn show_console(executable: &mut [u8]) -> bool {
    const WINDOWS: u16 = 2;
    const CONSOLE: u16 = 3;

    let Some(at) = Header::read(executable)
        .map(|header| header.start + SUBSYSTEM)
        .filter(|&at| short(executable, at) == Some(WINDOWS))
    else {
        return false;
    };

    executable[at..at + 2].copy_from_slice(&CONSOLE.to_le_bytes());
    true
}

/// Un recurso de un ejecutable.
struct Resource {
    kind: u32,
    name: u32,
    language: u32,
    content: Vec<u8>,
}

/// Cambia el icono de un ejecutable por el de un archivo `.ico`. Si no es de Windows, o no se entiende, lo deja como estaba y
/// lo dice.
///
/// Todos los recursos pasan a otra sección, al final: así nada de lo demás cambia de lugar. Los que no son del icono también:
/// Windows no abre un ejecutable si su manifiesto no está con los otros.
pub fn set_icon(executable: &mut Vec<u8>, icon: &[u8]) -> bool {
    change_icon(executable, icon).is_some()
}

fn change_icon(executable: &mut Vec<u8>, icon: &[u8]) -> Option<()> {
    /// Datos que sólo se leen.
    const READ_ONLY_DATA: u32 = 0x4000_0040;

    let header = Header::read(executable)?;
    let start = header.start;
    let mut resources = read_resources(executable, &header)?;

    resources.retain(|resource| !matches!(resource.kind, ICON | ICON_GROUP));
    resources.extend(read_icon(icon)?);

    let entry = header.sections + SECTION * header.count;

    // La lista de secciones tiene que poder crecer.
    if entry + SECTION > place(executable, start + HEADERS_SIZE)?
        || executable.get(entry..entry + SECTION)? != [0; SECTION]
    {
        return None;
    }

    let in_memory = place(executable, start + SECTION_ALIGNMENT)?;
    let in_file = place(executable, start + FILE_ALIGNMENT)?;
    let address = place(executable, start + IMAGE_SIZE)?.checked_next_multiple_of(in_memory)?;
    let mut section = write_resources(&resources, u32::try_from(address).ok()?)?;
    let size = section.len();

    section.resize(size.checked_next_multiple_of(in_file)?, 0);

    let at = executable.len().checked_next_multiple_of(in_file)?;
    let numbers = [
        size,
        address,
        section.len(),
        at,
        (address + size).checked_next_multiple_of(in_memory)?,
        place(executable, start + DATA_SIZE)?.checked_add(section.len())?,
    ];
    let [size, address, stored, at_file, image_size, data_size] =
        numbers.map(|number| u32::try_from(number).ok());
    let count = u16::try_from(header.count + 1).ok()?;
    let (size, address, stored, at_file) = (size?, address?, stored?, at_file?);
    let (image_size, data_size) = (image_size?, data_size?);

    // Desde aquí ya no puede fallar.
    executable[entry..entry + 8].copy_from_slice(b".icon\0\0\0");
    for (index, number) in [size, address, stored, at_file].into_iter().enumerate() {
        set(executable, entry + 8 + 4 * index, number);
    }
    set(executable, entry + 36, READ_ONLY_DATA);
    executable[start + COUNT..start + COUNT + 2].copy_from_slice(&count.to_le_bytes());
    set(executable, start + IMAGE_SIZE, image_size);
    set(executable, start + DATA_SIZE, data_size);
    set(executable, start + RESOURCES, address);
    set(executable, start + RESOURCES + 4, size);
    // Sólo se comprueba en los controladores, y cero es que no se calculó.
    set(executable, start + CHECKSUM, 0);
    executable.resize(at, 0);
    executable.extend_from_slice(&section);
    Some(())
}

/// Lo que ocupan la cabecera de una carpeta de recursos y cada cosa que contiene.
const FOLDER: usize = 16;
const ENTRY: usize = 8;
/// Marca que lo que contiene es otra carpeta.
const IS_FOLDER: u32 = 1 << 31;

/// Los recursos de un ejecutable: por clases, por nombres y por idiomas. Nada, si alguno se nombra con un texto.
fn read_resources(executable: &[u8], header: &Header) -> Option<Vec<Resource>> {
    let root = header.place_of(executable, place(executable, header.start + RESOURCES)?)?;
    let open = |folder: u32| -> Option<Vec<(u32, u32)>> {
        let at = root.checked_add((folder & !IS_FOLDER) as usize)?;
        let count = usize::from(short(executable, at + 14)?);

        if short(executable, at + 12)? != 0 {
            return None;
        }
        (0..count)
            .map(|index| {
                let entry = at + FOLDER + ENTRY * index;

                Some((long(executable, entry)?, long(executable, entry + 4)?))
            })
            .collect()
    };
    let mut resources = Vec::new();

    for (kind, names) in open(0)? {
        for (name, languages) in open(names)? {
            for (language, data) in open(languages)? {
                let data = root.checked_add(data as usize)?;
                let start = header.place_of(executable, place(executable, data)?)?;
                let end = start.checked_add(place(executable, data + 4)?)?;

                resources.push(Resource {
                    kind,
                    name,
                    language,
                    content: executable.get(start..end)?.to_vec(),
                });
            }
        }
    }
    Some(resources)
}

/// Los dibujos de un archivo `.ico`, y la lista que los reúne.
fn read_icon(icon: &[u8]) -> Option<Vec<Resource>> {
    /// Lo que ocupan su cabecera y cada dibujo en su lista. En un ejecutable, en lugar de dónde está va su nombre.
    const HEAD: usize = 6;
    const ENTRY: usize = 16;

    let mut group = icon.get(..HEAD)?.to_vec();
    let mut resources = Vec::new();
    let resource = |kind, name, content| Resource {
        kind,
        name,
        language: 0,
        content,
    };

    for index in 0..short(icon, 4)? {
        let entry = HEAD + ENTRY * usize::from(index);
        let (size, start) = (place(icon, entry + 8)?, place(icon, entry + 12)?);

        group.extend_from_slice(icon.get(entry..entry + 12)?);
        group.extend_from_slice(&(index + 1).to_le_bytes());
        resources.push(resource(
            ICON,
            u32::from(index) + 1,
            icon.get(start..start.checked_add(size)?)?.to_vec(),
        ));
    }
    resources.push(resource(ICON_GROUP, 1, group));
    Some(resources)
}

/// La sección con unos recursos, si va a estar en esa dirección. Primero las carpetas, después dónde está cada recurso y, al final,
/// lo que tienen.
fn write_resources(resources: &[Resource], address: u32) -> Option<Vec<u8>> {
    const DATA: usize = 16;

    let mut resources: Vec<_> = resources.iter().collect();

    // Windows los busca por orden.
    resources.sort_by_key(|resource| (resource.kind, resource.name, resource.language));

    let kinds: Vec<_> = resources
        .chunk_by(|left, right| left.kind == right.kind)
        .map(|own| {
            own.chunk_by(|left, right| left.name == right.name)
                .collect::<Vec<_>>()
        })
        .collect();
    let names = kinds.iter().map(Vec::len).sum::<usize>();
    let folders =
        FOLDER * (1 + kinds.len() + names) + ENTRY * (kinds.len() + names + resources.len());
    let mut section = Vec::new();
    let mut contents = Vec::new();
    let open = |section: &mut Vec<u8>, count: usize| {
        section.extend_from_slice(&[0; FOLDER - 2]);
        section.extend_from_slice(&u16::try_from(count).ok()?.to_le_bytes());
        Some(())
    };
    let add = |section: &mut Vec<u8>, id: u32, at: usize, mark: u32| {
        section.extend_from_slice(&id.to_le_bytes());
        section.extend_from_slice(&(u32::try_from(at).ok()? | mark).to_le_bytes());
        Some(())
    };

    open(&mut section, kinds.len())?;

    let mut next = FOLDER + ENTRY * kinds.len();

    for names in &kinds {
        add(&mut section, names[0][0].kind, next, IS_FOLDER)?;
        next += FOLDER + ENTRY * names.len();
    }
    for names in &kinds {
        open(&mut section, names.len())?;
        for languages in names {
            add(&mut section, languages[0].name, next, IS_FOLDER)?;
            next += FOLDER + ENTRY * languages.len();
        }
    }
    next = folders;
    for languages in kinds.iter().flatten() {
        open(&mut section, languages.len())?;
        for resource in *languages {
            add(&mut section, resource.language, next, 0)?;
            next += DATA;
        }
    }
    for resource in &resources {
        let at = address.checked_add(u32::try_from(next + contents.len()).ok()?)?;
        let size = u32::try_from(resource.content.len()).ok()?;

        contents.extend_from_slice(&resource.content);
        contents.resize(contents.len().next_multiple_of(8), 0);
        for number in [at, size, 0, 0] {
            section.extend_from_slice(&number.to_le_bytes());
        }
    }
    section.extend_from_slice(&contents);
    Some(section)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un ejecutable con una sola sección, la de sus recursos, y sitio para otra en la cabecera.
    fn executable(resources: &[Resource]) -> Vec<u8> {
        const START: usize = 0x40;
        const OPTIONAL_SIZE: u16 = 240;

        let mut bytes = vec![0; 0x200];
        let mut section = write_resources(resources, 0x1000).unwrap();
        let size = u32::try_from(section.len()).unwrap();

        section.resize(section.len().next_multiple_of(0x200), 0);
        set(&mut bytes, 0x3C, 0x40);
        bytes[START..START + 4].copy_from_slice(b"PE\0\0");
        bytes[START + COUNT] = 1;
        bytes[START + 20..START + 22].copy_from_slice(&OPTIONAL_SIZE.to_le_bytes());
        bytes[START + OPTIONAL..START + OPTIONAL + 2].copy_from_slice(&[0x0B, 0x02]);
        for (at, number) in [
            (SECTION_ALIGNMENT, 0x1000),
            (FILE_ALIGNMENT, 0x200),
            (IMAGE_SIZE, 0x2000),
            (HEADERS_SIZE, 0x200),
            (CHECKSUM, 7),
            (RESOURCES, 0x1000),
            (RESOURCES + 4, size),
        ] {
            set(&mut bytes, START + at, number);
        }
        bytes[START + SUBSYSTEM] = 2;
        for (index, number) in [size, 0x1000, u32::try_from(section.len()).unwrap(), 0x200]
            .into_iter()
            .enumerate()
        {
            set(&mut bytes, START + OPTIONAL + 240 + 8 + 4 * index, number);
        }
        bytes.extend(section);
        bytes
    }

    fn resource(kind: u32, name: u32, content: &[u8]) -> Resource {
        Resource {
            kind,
            name,
            language: 0,
            content: content.to_vec(),
        }
    }

    /// Los recursos que encontraría Windows: su clase, su nombre y lo que tienen.
    fn found(executable: &[u8]) -> Vec<(u32, u32, Vec<u8>)> {
        read_resources(executable, &Header::read(executable).unwrap())
            .unwrap()
            .into_iter()
            .map(|resource| (resource.kind, resource.name, resource.content))
            .collect()
    }

    /// Un archivo `.ico` con esos dibujos.
    fn icon(pictures: &[&[u8]]) -> Vec<u8> {
        let mut bytes = vec![0, 0, 1, 0, u8::try_from(pictures.len()).unwrap(), 0];
        let mut start = 6 + 16 * pictures.len();

        for picture in pictures {
            bytes.extend_from_slice(&[16, 16, 0, 0, 1, 0, 32, 0]);
            bytes.extend_from_slice(&u32::try_from(picture.len()).unwrap().to_le_bytes());
            bytes.extend_from_slice(&u32::try_from(start).unwrap().to_le_bytes());
            start += picture.len();
        }
        bytes.extend(pictures.concat());
        bytes
    }

    #[test]
    fn an_icon_replaces_the_one_it_had_and_nothing_else() {
        let mut program = executable(&[
            resource(24, 1, b"manifiesto"),
            resource(ICON, 1, b"viejo"),
            resource(ICON, 2, b"viejo grande"),
            resource(ICON_GROUP, 1, b"lista vieja"),
        ]);
        let before = program.len();

        assert_eq!(found(&program).len(), 4);
        assert!(set_icon(&mut program, &icon(&[b"uno", b"dos!"])));

        let resources = found(&program);
        let names: Vec<_> = resources
            .iter()
            .map(|(kind, name, _)| (*kind, *name))
            .collect();

        assert_eq!(names, [(3, 1), (3, 2), (14, 1), (24, 1)]);
        assert_eq!(resources[0].2, b"uno");
        assert_eq!(resources[1].2, b"dos!");
        assert_eq!(resources[3].2, b"manifiesto");
        // La lista nombra cada dibujo en lugar de decir dónde está.
        assert_eq!(resources[2].2.len(), 6 + 14 * 2);
        assert_eq!(resources[2].2.last_chunk(), Some(&[2, 0]));

        let header = Header::read(&program).unwrap();
        let (start, size) = (
            long(&program, header.start + RESOURCES).unwrap(),
            long(&program, header.start + RESOURCES + 4).unwrap(),
        );

        // También el manifiesto está en la sección nueva.
        assert!(size > 0 && start == 0x2000);
        assert_eq!(header.count, 2);
        assert_eq!(program.len() % 0x200, 0);
        assert!(program.len() > before);
        assert_eq!(long(&program, header.start + IMAGE_SIZE), Some(0x3000));
        assert_eq!(long(&program, header.start + CHECKSUM), Some(0));
    }

    #[test]
    fn what_is_not_understood_stays_as_it_was() {
        let good = executable(&[resource(ICON, 1, b"viejo")]);
        let mut full = good.clone();

        // No queda sitio para otra sección.
        full[0x40 + OPTIONAL + 240 + SECTION] = 1;
        for (program, icon) in [
            (b"\x7fELF".repeat(100), icon(&[b"uno"])),
            (Vec::new(), icon(&[b"uno"])),
            (full, icon(&[b"uno"])),
            (good.clone(), b"no es un icono".to_vec()),
            (good, icon(&[b"uno"])[..20].to_vec()),
        ] {
            let mut changed = program.clone();

            assert!(!set_icon(&mut changed, &icon));
            assert_eq!(changed, program);
        }
    }

    #[test]
    fn only_a_windows_program_changes_its_kind() {
        let mut program = executable(&[]);

        assert!(show_console(&mut program));
        assert_eq!(program[0x40 + SUBSYSTEM], 3);
        // Ya la tiene.
        assert!(!show_console(&mut program));
        assert!(!show_console(&mut b"\x7fELF".repeat(40)));
        assert!(!show_console(&mut []));
    }
}
