//! The Kindle store's own books, listed from Amazon's catalog
//! (`/var/local/cc.db`, SQLite) while `Settings::amazon_books` is on. They are
//! protected: Verso never opens a book file, it only checks that the file is
//! there and asks Amazon's reader to show it (`Books::open_amazon`, then the
//! launcher's `visit_book`).
//!
//! In the library they are the device's store books (`platform::storage::
//! store_books`), which are read-only everywhere, in a folder that can't
//! exist ([`FOLDER`]). A book's path there is only a name made from a hash of
//! its store key, so nothing that reads a book by its path can reach the
//! real file; that is in [`AmazonBook`]. `BookFormat::from_path` gives them
//! no format, which keeps them out of sync, pre-layout and indexing.
//!
//! The catalog is read on `verso-library` by the Kindle's own `sqlite3`
//! program, read-only: no SQLite in the binary, and its locks and journal
//! rules are followed by the library that made the file. Cells come back as
//! `hex(…)`, so no title can break the parsing. Amazon can change the tables
//! in any firmware: a missing column or an unexpected file means no Amazon
//! books and a line in the log, never an error on screen. The log gets counts
//! and reasons only, never a title, path or key.
use super::{Book, Cover, Creator, Metadata, format, worker};
use crate::document::Position;
use crate::store::BookState;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::ffi::OsString;
use std::io::Read;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Where the library puts Amazon's books: below a device file, where no
/// folder can be.
pub const FOLDER: &str = "/dev/null/amazon-books";

/// What an Amazon book's library id starts with.
const ID_PREFIX: &str = "amazon-";

/// Smaller thumbnails are Amazon's placeholders.
const MIN_THUMBNAIL: u64 = 4096;
/// The most `sqlite3` may print: some 20 times a very large library.
const OUTPUT_LIMIT: u64 = 32 * 1024 * 1024;

/// What Verso knows about an Amazon book besides its metadata.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AmazonBook {
    /// The book's file, for Amazon's reader to open. Verso never reads it.
    pub location: PathBuf,
    /// How far it has been read, in 1/10000ths; None when never opened.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub progress: Option<u32>,
}

impl AmazonBook {
    /// The reading state the library shows for it. Never saved: Amazon's
    /// catalog has the real one.
    pub fn state(&self) -> BookState {
        let Some(progress) = self.progress else { return BookState::default() };
        BookState { position: Position("amazon".into()), progress, finished: progress >= 10000, ..BookState::default() }
    }
}

/// Whether `path` is an Amazon book's place in the library.
pub fn is_amazon_book(path: &Path) -> bool {
    path.parent() == Some(Path::new(FOLDER))
}

/// `id` for the log, which never names an Amazon book: its id comes from its
/// store key.
pub fn log_id(id: &str) -> &str {
    if id.starts_with(ID_PREFIX) { "an Amazon book" } else { id }
}

/// Whether the device's store books are Amazon's.
pub fn is_store() -> bool {
    crate::platform::storage::store_books().is_some_and(|dir| dir == Path::new(FOLDER))
}

/// `path` as a `file://` address for `appmgrd`. Everything but plain ASCII is
/// percent-encoded, byte by byte, along with what would end the path or part
/// the command the launcher builds from it.
pub fn file_uri(path: &Path) -> String {
    let mut uri = String::from("file://");
    for &byte in path.as_os_str().as_bytes() {
        if byte.is_ascii_alphanumeric() || b"/-._~!$&'()*+,;=:@".contains(&byte) {
            uri.push(byte as char);
        } else {
            uri.push_str(&format!("%{byte:02X}"));
        }
    }
    uri
}

/// Why the catalog gave no books.
#[derive(Debug, PartialEq, Eq)]
pub enum Unread {
    /// Amazon's software was writing to it, it took too long, or Verso is
    /// closing: what the library had stays.
    Busy,
    /// It isn't the catalog this version knows.
    Unusable(String),
}

/// Amazon's catalog and the program that reads it.
#[derive(Clone, Debug)]
pub struct Catalog {
    db: PathBuf,
    sqlite: OsString,
    timeout: Duration,
    /// Between tries while the catalog is busy.
    pause: Duration,
}

impl Catalog {
    fn new(db: PathBuf, sqlite: OsString) -> Self {
        Self { db, sqlite, timeout: Duration::from_secs(10), pause: Duration::from_secs(1) }
    }

    /// This device's catalog. On desktop builds `$VERSO_AMAZON_CATALOG` names
    /// a made-up one and `$VERSO_SQLITE3` the program.
    pub fn device() -> Self {
        #[cfg(test)]
        if let Some(catalog) = tests::INSTALLED.with(|slot| slot.borrow().clone()) {
            return catalog;
        }
        #[cfg(feature = "desktop")]
        let (db, sqlite) = (std::env::var_os("VERSO_AMAZON_CATALOG"), std::env::var_os("VERSO_SQLITE3"));
        #[cfg(not(feature = "desktop"))]
        let (db, sqlite) = (None::<OsString>, None::<OsString>);
        Self::new(
            db.map_or_else(|| "/var/local/cc.db".into(), PathBuf::from),
            sqlite.unwrap_or_else(|| "sqlite3".into()),
        )
    }

    /// The downloaded, protected books, in a stable order. `previous` are the
    /// books known before, whose covers are kept. Waits a little for a busy
    /// catalog, but not once a query has run into the timeout; `stopped` ends
    /// that, and a running query, early.
    pub fn read(&self, previous: &[Book], stopped: &impl Fn() -> bool) -> Result<Vec<Book>, Unread> {
        let started = Instant::now();
        for attempt in 0..3 {
            if attempt > 0 {
                let until = Instant::now() + self.pause;
                while Instant::now() < until && !stopped() {
                    std::thread::sleep(self.pause.min(Duration::from_millis(50)));
                }
            }
            if stopped() || started.elapsed() >= self.timeout {
                break;
            }
            match self.try_read(previous, stopped) {
                Err(Unread::Busy) => {}
                result => return result,
            }
        }
        Err(Unread::Busy)
    }

    fn try_read(&self, previous: &[Book], stopped: &impl Fn() -> bool) -> Result<Vec<Book>, Unread> {
        self.check_file()?;
        // Rows are `cid|name|type|…`. The tables' column names start with
        // different letters, so one list holds both.
        let schema = self.query("PRAGMA table_info(Entries); PRAGMA table_info(Series);", stopped)?;
        let columns: HashSet<&str> = schema.lines().filter_map(|line| line.split('|').nth(1)).collect();
        let missing: Vec<_> =
            ["p_type", "p_cdeType", "p_cdeKey", "p_location", "p_isDRMProtected", "p_isArchived", "p_titles_0_nominal"]
                .into_iter()
                .filter(|name| !columns.contains(name))
                .collect();
        if !missing.is_empty() {
            return Err(Unread::Unusable(format!("no {} in it", missing.join(", "))));
        }
        let optional = |name: &str| if columns.contains(name) { format!("hex({name})") } else { "''".to_owned() };
        // EBOK leaves out personal documents (PDOC) and samples (EBSP). No
        // ORDER BY: some indexes need Amazon's own ICU collation.
        let books = self.query(
            &format!(
                "SELECT hex(p_cdeKey), hex(p_location), hex(p_titles_0_nominal), {}, {}, {} FROM Entries \
                 WHERE p_type = 'Entry:Item' AND p_cdeType = 'EBOK' AND p_isDRMProtected = 1 \
                 AND ifnull(p_isArchived, 0) = 0 AND length(p_location) > 0;",
                optional("j_credits"),
                optional("p_thumbnail"),
                optional("p_percentFinished"),
            ),
            stopped,
        )?;
        let series = if ["d_seriesId", "d_itemCdeKey", "d_itemPositionLabel"].iter().all(|c| columns.contains(c)) {
            match self.query(
                "SELECT 'n', hex(p_cdeKey), hex(p_titles_0_nominal), '' FROM Entries \
                 WHERE p_type = 'Entry:Item:Series'; \
                 SELECT 'b', hex(d_itemCdeKey), hex(d_seriesId), hex(d_itemPositionLabel) FROM Series;",
                stopped,
            ) {
                Ok(rows) => series(&rows),
                Err(Unread::Busy) => return Err(Unread::Busy),
                Err(Unread::Unusable(why)) => {
                    log::info!("Amazon books: listed without their series: {why}");
                    HashMap::new()
                }
            }
        } else {
            HashMap::new()
        };
        Ok(self.books(&books, &series, previous))
    }

    /// The rows of the main query whose files are there, as library books.
    fn books(&self, rows: &str, series: &HashMap<Vec<u8>, (String, String)>, previous: &[Book]) -> Vec<Book> {
        let covers: HashMap<&str, &Cover> = previous.iter().map(|b| (b.id.as_str(), &b.cover)).collect();
        let (mut unread, mut gone) = (0, 0);
        let mut books: Vec<Book> = Vec::new();
        for row in rows.lines() {
            let cells: Option<Vec<Vec<u8>>> = row.split('|').map(unhex).collect();
            let Some([key, location, title, credits, thumbnail, percent]) =
                cells.and_then(|cells| <[Vec<u8>; 6]>::try_from(cells).ok())
            else {
                unread += 1;
                continue;
            };
            let location = file_path(location);
            if key.is_empty() || !location.is_absolute() || location.as_os_str().as_bytes().contains(&b'\n') {
                unread += 1;
                continue;
            }
            // A look at the folder entry only; the file is never opened.
            let Some(stamp) = std::fs::metadata(&location).ok().and_then(|m| worker::stamp(&m).ok()) else {
                gone += 1;
                continue;
            };
            let id = format!("{ID_PREFIX}{}", &format!("{:x}", Sha256::digest(&key))[..32]);
            let creators = authors(&credits);
            let names: Vec<_> = creators.iter().map(|c| c.name.as_str()).collect();
            let (series, series_index) = series.get(&key).cloned().unwrap_or_default();
            let mut title = super::squash(&text(&title));
            if title.is_empty() {
                let name = location.file_name().unwrap_or_default().to_string_lossy();
                title = format::split_name(&name).0.to_owned();
            }
            books.push(Book {
                path: Path::new(FOLDER).join(&id),
                annotation_id: id.clone(),
                legacy_id: id.clone(),
                fingerprint: String::new(),
                // Never hashed: that would read the file.
                fingerprint_attempted: true,
                stamp,
                metadata: Metadata {
                    title,
                    authors: names.join(", "),
                    author_sort: creators.first().map(|c| c.sort.clone()).unwrap_or_default(),
                    creators,
                    cover: thumbnail_path(thumbnail),
                    synopsis: Some(false),
                    series,
                    series_index,
                    amazon: Some(Box::new(AmazonBook { location, progress: progress(&percent) })),
                    version: Metadata::VERSION,
                    ..Metadata::default()
                },
                error: None,
                cover: covers.get(id.as_str()).map(|&cover| cover.clone()).unwrap_or_default(),
                available: true,
                metadata_pending: false,
                drm_protected: false,
                id,
            });
        }
        books.sort_by(|a, b| a.path.cmp(&b.path));
        books.dedup_by(|a, b| a.path == b.path);
        log::info!("Amazon books: {} listed, {gone} without a file, {unread} rows not understood", books.len());
        books
    }

    /// Refuses what isn't a SQLite file, and one in WAL mode: reading that
    /// makes files beside it, and Verso writes nothing in `/var/local`.
    fn check_file(&self) -> Result<(), Unread> {
        let mut header = [0; 20];
        std::fs::File::open(&self.db)
            .and_then(|mut file| file.read_exact(&mut header))
            .map_err(|e| Unread::Unusable(format!("can't read it: {}", e.kind())))?;
        if !header.starts_with(b"SQLite format 3\0") {
            return Err(Unread::Unusable("not a SQLite file".into()));
        }
        if header[18] != 1 || header[19] != 1 {
            return Err(Unread::Unusable("it uses a write-ahead log".into()));
        }
        Ok(())
    }

    /// What `sqlite3` prints for `sql`, one row a line, cells apart by `|`.
    fn query(&self, sql: &str, stopped: &impl Fn() -> bool) -> Result<String, Unread> {
        let failed = |what: &str, e: std::io::Error| Unread::Unusable(format!("{what} sqlite3: {}", e.kind()));
        let mut child = Command::new(&self.sqlite)
            .args(["-readonly", "-separator", "|"])
            .arg(&self.db)
            .arg(sql)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| failed("can't start", e))?;
        let started = Instant::now();
        // Read beside the wait, or a full pipe would hold the program up.
        let out = drain(child.stdout.take().expect("piped"), OUTPUT_LIMIT);
        let err = drain(child.stderr.take().expect("piped"), 4096);
        let status = loop {
            match child.try_wait() {
                Ok(Some(status)) => break Ok(status),
                Ok(None) if stopped() || started.elapsed() >= self.timeout => break Err(Unread::Busy),
                Ok(None) => std::thread::sleep(Duration::from_millis(10)),
                Err(e) => break Err(failed("can't wait for", e)),
            }
        };
        if status.is_err() {
            let _ = child.kill();
            let _ = child.wait();
        }
        let (out, err) = (out.join().unwrap_or_default(), err.join().unwrap_or_default());
        let status = status?;
        if !status.success() {
            let err = String::from_utf8_lossy(&err).to_lowercase();
            // "readonly": it was left mid-write, which only a writer mends.
            if ["locked", "busy", "readonly"].iter().any(|word| err.contains(word)) {
                return Err(Unread::Busy);
            }
            // Its message can quote the file; the kind is enough.
            let kind = ["no such column", "no such table", "malformed", "not a database", "unknown option"]
                .into_iter()
                .find(|kind| err.contains(kind))
                .unwrap_or("another error");
            return Err(Unread::Unusable(format!("sqlite3 failed ({status}): {kind}")));
        }
        if out.len() as u64 >= OUTPUT_LIMIT {
            return Err(Unread::Unusable("it lists too much".into()));
        }
        String::from_utf8(out).map_err(|_| Unread::Unusable("sqlite3 printed what isn't text".into()))
    }
}

/// Reads up to `limit` bytes of `pipe` on a thread, then drops the rest.
fn drain(mut pipe: impl Read + Send + 'static, limit: u64) -> std::thread::JoinHandle<Vec<u8>> {
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        let _ = pipe.by_ref().take(limit).read_to_end(&mut bytes);
        let _ = std::io::copy(&mut pipe, &mut std::io::sink());
        bytes
    })
}

fn unhex(cell: &str) -> Option<Vec<u8>> {
    let cell = cell.as_bytes();
    if !cell.len().is_multiple_of(2) {
        return None;
    }
    let digit = |b: u8| (b as char).to_digit(16);
    cell.chunks(2).map(|pair| Some((digit(pair[0])? * 16 + digit(pair[1])?) as u8)).collect()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// A path cell, which some firmware writes as a `file://` address.
fn file_path(mut cell: Vec<u8>) -> PathBuf {
    if cell.starts_with(b"file://") {
        cell.drain(..7);
    }
    PathBuf::from(OsString::from_vec(cell))
}

/// The thumbnail to draw as the cover, when it is there and isn't one of
/// Amazon's placeholders.
fn thumbnail_path(cell: Vec<u8>) -> Option<String> {
    let path = file_path(cell);
    let real =
        path.is_absolute() && std::fs::metadata(&path).is_ok_and(|meta| meta.is_file() && meta.len() >= MIN_THUMBNAIL);
    real.then(|| path.to_str().map(str::to_owned)).flatten()
}

/// `p_percentFinished` (0 to 100, with a fraction) in 1/10000ths. Zero and
/// less mean never opened.
fn progress(cell: &[u8]) -> Option<u32> {
    let percent: f64 = std::str::from_utf8(cell).ok()?.trim().parse().ok()?;
    (percent > 0.0).then(|| (percent.min(100.0) * 100.0).round() as u32)
}

/// `j_credits`, a JSON list of people: the authors, or everyone when no one
/// is marked as one.
fn authors(cell: &[u8]) -> Vec<Creator> {
    let people = match serde_json::from_slice(cell) {
        Ok(serde_json::Value::Array(people)) => people,
        _ => return Vec::new(),
    };
    let found = |authors: bool| -> Vec<Creator> {
        people
            .iter()
            .filter(|p| !authors || p["kind"].as_str().is_none_or(|kind| kind.eq_ignore_ascii_case("author")))
            .filter_map(|p| {
                let name = super::squash(p["name"]["display"].as_str()?);
                let sort = super::squash(p["name"]["collation"].as_str().unwrap_or_default());
                (!name.is_empty()).then_some(Creator { name, sort })
            })
            .collect()
    };
    let authors = found(true);
    if authors.is_empty() { found(false) } else { authors }
}

/// Each book key's series name and its number in it, from the series query.
fn series(rows: &str) -> HashMap<Vec<u8>, (String, String)> {
    let (mut names, mut books) = (HashMap::new(), Vec::new());
    for row in rows.lines() {
        let mut cells = row.split('|');
        let kind = cells.next();
        let (Some(a), Some(b), Some(c)) =
            (cells.next().and_then(unhex), cells.next().and_then(unhex), cells.next().and_then(unhex))
        else {
            continue;
        };
        match kind {
            Some("n") => {
                names.insert(a, super::squash(&text(&b)));
            }
            Some("b") => books.push((a, b, super::squash(&text(&c)))),
            _ => {}
        }
    }
    books
        .into_iter()
        .filter_map(|(book, id, number)| {
            let name = names.get(&id).filter(|name| !name.is_empty())?;
            Some((book, (name.clone(), number)))
        })
        .collect()
}

#[cfg(test)]
pub(super) mod tests;
