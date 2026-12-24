//! The files a KFX book is made of: the `.kfx` itself and the containers
//! Kindles keep beside it in its `.sdr` folder. Reads each one's index,
//! refuses protected files, and gives every local name one number, since each
//! container may count its own from the end of Amazon's shared table.
use super::{COMPRESSED_MESSAGE, DAMAGED_MESSAGE, KIND_MESSAGE, ion, sym};
use crate::library::epub;
use anyhow::{Context, Result, bail, ensure};
use boko::kfx::container::{EntityLoc, get_field, parse_container_header, parse_index_table};
use boko::kfx::ion::IonValue;
use boko::kfx::symbols::{KFX_SYMBOL_TABLE, KFX_SYMBOL_TABLE_SIZE, KfxSymbol};
use std::collections::HashMap;
use std::fs::File;
use std::os::unix::fs::FileExt;
use std::path::{Path, PathBuf};

const MAGIC: &[u8; 4] = b"CONT";
/// How Amazon's DRM starts a file.
const DRM_MAGIC: &[u8] = b"\xEADRMION\xEE";
/// How many of a file's first bytes [`is_kfx`] needs.
pub const MAGIC_LENGTH: usize = DRM_MAGIC.len();
/// Whether a file starting with `head` is a KFX, protected or not.
pub fn is_kfx(head: &[u8]) -> bool {
    head.starts_with(MAGIC) || head.starts_with(DRM_MAGIC)
}
/// The files in a book's `.sdr` folder that can hold parts of it.
const PART_EXTENSIONS: [&str; 7] = ["azw", "azw8", "azw9", "kfx", "md", "res", "yj"];
const PART_DEPTH: usize = 4;
const MAX_PARTS: usize = 512;
/// The most read at once of an index or of one piece of Ion data.
const HEAD_LIMIT: u64 = 16 * 1024 * 1024;
const ION_LIMIT: u64 = 32 * 1024 * 1024;
/// A file up to this size is identified by all of it, a bigger one by this
/// much of its start, where its index is, and of its end.
const WHOLE_LIMIT: u64 = 4 * 1024 * 1024;
const END_LENGTH: u64 = 256 * 1024;
const ENTITY_MAGIC: &[u8; 4] = b"ENTY";
/// boko looks this name up from the start for every element, so it's first.
const SEMANTIC_TYPE: &str = "yj.semantics.type";
const FIRST_LOCAL: u64 = KFX_SYMBOL_TABLE_SIZE as u64;

/// A named piece of the book: a style, a run of text, a picture.
#[derive(Clone, Copy, Debug)]
pub struct Entity {
    part: usize,
    /// Its name, as a symbol of [`Kfx::symbols`].
    pub name: u64,
    pub kind: u64,
    offset: u64,
    length: u64,
}

struct Part {
    file: File,
    size: u64,
    /// The container's own first local symbol, and what each is in
    /// [`Kfx::symbols`].
    first_local: u64,
    locals: Vec<u64>,
}

/// An open book.
pub struct Kfx {
    parts: Vec<Part>,
    entities: Vec<Entity>,
    /// Every local name, numbered from the end of the shared table.
    pub symbols: Vec<String>,
    ids: HashMap<String, u64>,
    /// Entities by kind and name; the first of a name wins.
    index: HashMap<(u64, u64), usize>,
}

impl Kfx {
    pub fn open(path: &Path) -> Result<Self> {
        let mut book = Self {
            parts: Vec::new(),
            entities: Vec::new(),
            symbols: Vec::new(),
            ids: KFX_SYMBOL_TABLE.iter().enumerate().skip(1).map(|(i, name)| ((*name).to_owned(), i as u64)).collect(),
            index: HashMap::new(),
        };
        book.intern(SEMANTIC_TYPE);
        ensure!(book.add(path)?, KIND_MESSAGE);
        for part in side_parts(path) {
            if !book.add(&part)? {
                log::debug!("not a KFX container: {}", part.display());
            }
        }
        for (i, e) in book.entities.iter().enumerate() {
            book.index.entry((e.kind, e.name)).or_insert(i);
        }
        Ok(book)
    }

    /// Adds the container at `path`; false when the file isn't one.
    fn add(&mut self, path: &Path) -> Result<bool> {
        let file = File::open(path)?;
        let size = file.metadata()?.len();
        let head = read_at(&file, 0, size.min(18))?;
        ensure!(!head.starts_with(DRM_MAGIC), epub::DRM_MESSAGE);
        if !head.starts_with(MAGIC) {
            return Ok(false);
        }
        let header = parse_container_header(&head).ok().context(DAMAGED_MESSAGE)?;
        // Everything the header names lies before the entities.
        let head_length = header.header_len as u64;
        ensure!(head_length >= 18 && head_length <= size.min(HEAD_LIMIT), DAMAGED_MESSAGE);
        let head = read_at(&file, 0, head_length)?;
        let slice = |at: usize, length: usize| head.get(at..at.checked_add(length)?);
        let info = slice(header.container_info_offset, header.container_info_length)
            .and_then(|bytes| ion(bytes).ok())
            .context(DAMAGED_MESSAGE)?;
        let number = |kind: KfxSymbol| info.get(sym(kind)).and_then(IonValue::as_int);
        check_stored(&info)?;
        let range = |at: KfxSymbol, length: KfxSymbol| -> Result<&[u8]> {
            let (Some(at), Some(length)) = (number(at), number(length)) else { return Ok(&[]) };
            slice(usize::try_from(at)?, usize::try_from(length)?).context(DAMAGED_MESSAGE)
        };

        let (first_local, locals) =
            match local_symbols(range(KfxSymbol::Bcdocsymboloffset, KfxSymbol::Bcdocsymbollength)?)? {
                Some((first_local, names)) => (first_local, names.iter().map(|name| self.intern(name)).collect()),
                // No table of its own: the numbers are the main file's.
                None => self.parts.first().map_or((FIRST_LOCAL, Vec::new()), |p| (p.first_local, p.locals.clone())),
            };
        let part = self.parts.len();
        self.parts.push(Part { file, size, first_local, locals });
        let index = range(KfxSymbol::Bcindextaboffset, KfxSymbol::Bcindextablength)?;
        for EntityLoc { id, type_id, offset, length } in parse_index_table(index, header.header_len) {
            let (offset, length) = (offset as u64, length as u64);
            // Past the end: a download cut short.
            ensure!(offset.checked_add(length).is_some_and(|end| end <= size), DAMAGED_MESSAGE);
            let name = self.symbol(part, id.into());
            self.entities.push(Entity { part, name, kind: type_id.into(), offset, length });
        }
        Ok(true)
    }

    /// The number of `name` in [`Self::symbols`] or the shared table.
    fn intern(&mut self, name: &str) -> u64 {
        if let Some(&id) = self.ids.get(name) {
            return id;
        }
        let id = FIRST_LOCAL + self.symbols.len() as u64;
        self.symbols.push(name.to_owned());
        self.ids.insert(name.to_owned(), id);
        id
    }
    pub fn id(&self, name: &str) -> Option<u64> {
        self.ids.get(name).copied()
    }
    pub fn name(&self, id: u64) -> &str {
        boko::kfx::container::resolve_symbol(id, &self.symbols).unwrap_or_default()
    }

    /// A container's symbol as one of the book's. One the shared table has
    /// only in a newer version, or that no table has, gets a name of its own.
    fn symbol(&mut self, part: usize, id: u64) -> u64 {
        let part = &self.parts[part];
        match id.checked_sub(part.first_local) {
            Some(local) => match usize::try_from(local).ok().and_then(|i| part.locals.get(i)) {
                Some(&id) => id,
                None => self.intern(&format!("${id}?")),
            },
            None if id < FIRST_LOCAL => id,
            None => self.intern(&format!("${id}")),
        }
    }
    fn translate(&mut self, part: usize, value: IonValue) -> IonValue {
        match value {
            IonValue::Symbol(id) => IonValue::Symbol(self.symbol(part, id)),
            IonValue::List(items) => IonValue::List(items.into_iter().map(|item| self.translate(part, item)).collect()),
            IonValue::Struct(fields) => IonValue::Struct(
                fields.into_iter().map(|(key, value)| (self.symbol(part, key), self.translate(part, value))).collect(),
            ),
            IonValue::Annotated(names, value) => IonValue::Annotated(
                names.into_iter().map(|id| self.symbol(part, id)).collect(),
                Box::new(self.translate(part, *value)),
            ),
            other => other,
        }
    }

    pub fn of_kind(&self, kind: KfxSymbol) -> Vec<Entity> {
        self.entities.iter().filter(|e| e.kind == sym(kind)).copied().collect()
    }
    pub fn find(&self, kind: KfxSymbol, name: u64) -> Option<Entity> {
        self.index.get(&(sym(kind), name)).map(|&i| self.entities[i])
    }

    #[cfg(test)]
    pub fn pieces(&self) -> usize {
        self.entities.len()
    }
    /// Which entry of the index names this piece.
    #[cfg(test)]
    pub fn place(&self, kind: KfxSymbol, name: &str) -> usize {
        self.index[&(sym(kind), self.id(name).unwrap())]
    }

    /// Where an entity's own data is, after its header.
    pub fn payload(&self, entity: &Entity) -> Result<Payload> {
        let file = &self.parts[entity.part].file;
        let start = read_at(file, entity.offset, entity.length.min(10))?;
        ensure!(start.len() == 10 && start.starts_with(ENTITY_MAGIC), DAMAGED_MESSAGE);
        let header = u64::from(u32::from_le_bytes([start[6], start[7], start[8], start[9]]));
        ensure!((10..=entity.length.min(HEAD_LIMIT)).contains(&header), DAMAGED_MESSAGE);
        if header > 10 {
            check_stored(&ion(&read_at(file, entity.offset + 10, header - 10)?).context(DAMAGED_MESSAGE)?)?;
        }
        Ok(Payload { part: entity.part, offset: entity.offset + header, length: entity.length - header })
    }
    pub fn bytes(&self, payload: &Payload) -> Result<Vec<u8>> {
        read_at(&self.parts[payload.part].file, payload.offset, payload.length)
    }
    /// Reads part of `payload` from `at` on; the caller stays inside it.
    pub fn read(&self, payload: &Payload, at: u64, out: &mut [u8]) -> std::io::Result<()> {
        self.parts[payload.part].file.read_exact_at(out, payload.offset + at)
    }

    /// An entity's Ion data, with the book's symbols.
    pub fn value(&mut self, entity: &Entity) -> Result<IonValue> {
        let payload = self.payload(entity)?;
        ensure!(payload.length <= ION_LIMIT, DAMAGED_MESSAGE);
        let value = ion(&self.bytes(&payload)?).context(DAMAGED_MESSAGE)?;
        Ok(self.translate(entity.part, value))
    }
    pub fn load(&mut self, kind: KfxSymbol, name: u64) -> Result<Option<IonValue>> {
        self.find(kind, name).map(|e| self.value(&e)).transpose()
    }
    /// The first entity of a kind a book has one of.
    pub fn only(&mut self, kind: KfxSymbol) -> Result<Option<IonValue>> {
        self.entities.iter().find(|e| e.kind == sym(kind)).copied().map(|e| self.value(&e)).transpose()
    }

    /// The files' total size and a CRC-32 that name the saved layout. A big
    /// file counts by its size and ends, not its pictures: reading it whole on
    /// every open is slow on the Kindle. `versoFileCrc` in crengine-sys's
    /// `build.rs` is the same rule for the books crengine opens itself.
    pub fn fingerprint(&self, seed: &[u8]) -> Result<(u64, u32)> {
        let mut crc = flate2::Crc::new();
        crc.update(seed);
        let mut buffer = vec![0; END_LENGTH as usize];
        for Part { file, size, .. } in &self.parts {
            let mut add = |range: std::ops::Range<u64>| -> Result<()> {
                for at in range.clone().step_by(buffer.len()) {
                    let piece = &mut buffer[..END_LENGTH.min(range.end - at) as usize];
                    file.read_exact_at(piece, at)?;
                    crc.update(piece);
                }
                Ok(())
            };
            if *size <= WHOLE_LIMIT {
                add(0..*size)?;
            } else {
                add(0..END_LENGTH)?;
                add(size - END_LENGTH..*size)?;
                crc.update(&size.to_le_bytes());
            }
        }
        Ok((self.parts.iter().map(|p| p.size).sum(), crc.sum()))
    }
}

/// The bytes of one entity in one of the book's files.
#[derive(Clone, Copy, Debug)]
pub struct Payload {
    part: usize,
    offset: u64,
    pub length: u64,
}

fn read_at(file: &File, at: u64, length: u64) -> Result<Vec<u8>> {
    let mut out = vec![0; usize::try_from(length)?];
    file.read_exact_at(&mut out, at).context(DAMAGED_MESSAGE)?;
    Ok(out)
}

/// Refuses protected data, and compression no KFX tool is known to write.
fn check_stored(info: &IonValue) -> Result<()> {
    let set = |kind| info.get(sym(kind)).and_then(IonValue::as_int).is_some_and(|n| n != 0);
    ensure!(!set(KfxSymbol::Bcdrmscheme), epub::DRM_MESSAGE);
    ensure!(!set(KfxSymbol::Bccomprtype), COMPRESSED_MESSAGE);
    Ok(())
}

/// A container's own names and the number of the first. Unlike plain Ion, the
/// shared table's length here counts Ion's nine system symbols.
fn local_symbols(bytes: &[u8]) -> Result<Option<(u64, Vec<String>)>> {
    const IMPORTS: u64 = 6;
    const SYMBOLS: u64 = 7;
    const MAX_ID: u64 = 8;
    if bytes.is_empty() {
        return Ok(None);
    }
    let table = ion(bytes).context(DAMAGED_MESSAGE)?;
    let Some(fields) = table.unwrap_annotated().as_struct() else { bail!(DAMAGED_MESSAGE) };
    let imported = get_field(fields, IMPORTS)
        .and_then(IonValue::as_list)
        .and_then(|imports| imports.last()?.get(MAX_ID)?.as_int())
        .and_then(|n| u64::try_from(n).ok());
    let names = get_field(fields, SYMBOLS).and_then(IonValue::as_list).unwrap_or_default();
    let names = names.iter().map(|name| name.as_string().unwrap_or_default().to_owned()).collect();
    Ok(Some((imported.map_or(FIRST_LOCAL, |n| n.saturating_add(1)), names)))
}

/// The files that may hold more of the book at `path`, in a fixed order.
fn side_parts(path: &Path) -> Vec<PathBuf> {
    let mut parts = Vec::new();
    collect(&crate::library::files::sidecar(path), PART_DEPTH, &mut parts);
    parts.sort();
    if parts.len() > MAX_PARTS {
        log::warn!("{} files beside a KFX book; reading {MAX_PARTS}", parts.len());
        parts.truncate(MAX_PARTS);
    }
    parts
}

/// Whether a file in the `.sdr` folder may be part of the book, by its name.
pub fn is_part(name: &str) -> bool {
    name.rsplit_once('.').is_some_and(|(_, ext)| PART_EXTENSIONS.iter().any(|e| ext.eq_ignore_ascii_case(e)))
}

fn collect(dir: &Path, depth: usize, parts: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let (path, name) = (entry.path(), entry.file_name());
        let name = name.to_string_lossy();
        if name.starts_with('.') {
            continue;
        }
        if entry.file_type().is_ok_and(|t| t.is_dir()) {
            if depth > 1 {
                collect(&path, depth - 1, parts);
            }
        } else if is_part(&name) {
            parts.push(path);
        }
    }
}
