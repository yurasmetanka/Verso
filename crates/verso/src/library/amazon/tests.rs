//! Reading a made-up catalog, through `tests/fixtures/fake-sqlite3.py` in place of
//! the Kindle's `sqlite3`.
use super::*;
use crate::library::groups::ReadingStatus;

const COLUMNS: &str = "p_type, p_cdeType, p_cdeKey, p_location, p_isDRMProtected, p_isArchived, \
                       p_titles_0_nominal, j_credits, p_thumbnail, p_percentFinished";

fn program() -> OsString {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/fake-sqlite3.py").into()
}

thread_local! {
    /// The catalog [`Catalog::device`] gives on this thread.
    pub static INSTALLED: std::cell::RefCell<Option<Catalog>> = const { std::cell::RefCell::new(None) };
}

/// A catalog in a folder of its own, which also has its books' files.
pub struct Fake {
    dir: tempfile::TempDir,
}

impl Drop for Fake {
    fn drop(&mut self) {
        INSTALLED.with(|slot| slot.take());
    }
}

impl Fake {
    /// The device's catalog on this thread, with one book "Title key" for
    /// each of `keys`.
    pub fn installed(keys: &[&str]) -> Self {
        let fake = Self::new(COLUMNS);
        for key in keys {
            fake.book(key, "");
        }
        INSTALLED.with(|slot| slot.replace(Some(fake.catalog())));
        fake
    }

    /// Where its books' files are.
    pub fn folder(&self) -> &Path {
        self.dir.path()
    }

    /// The next `runs` queries find it busy.
    pub fn busy(&self, runs: u32) {
        std::fs::write(self.dir.path().join("cc.db.busy"), runs.to_string()).unwrap();
    }

    /// How many of those are left.
    pub fn busy_left(&self) -> u32 {
        std::fs::read_to_string(self.dir.path().join("cc.db.busy")).unwrap().parse().unwrap()
    }

    /// With `columns` in `Entries`, and no `Series` table.
    fn new(columns: &str) -> Self {
        let fake = Self { dir: tempfile::tempdir().unwrap() };
        fake.sql(&format!("CREATE TABLE Entries ({columns})"));
        fake
    }

    fn db(&self) -> PathBuf {
        self.dir.path().join("cc.db")
    }

    pub fn sql(&self, sql: &str) {
        assert!(Command::new(program()).arg(self.db()).arg(sql).status().expect("python3").success(), "{sql}");
    }

    fn file(&self, name: &str, len: usize) -> String {
        let path = self.dir.path().join(name);
        std::fs::write(&path, vec![b'x'; len]).unwrap();
        path.to_str().unwrap().to_owned()
    }

    /// A downloaded store book, with `more` columns set after the insert.
    fn book(&self, key: &str, more: &str) {
        let location = self.file(&format!("{key}.kfx"), 10);
        self.sql(&format!(
            "INSERT INTO Entries (p_type, p_cdeType, p_cdeKey, p_location, p_isDRMProtected, p_isArchived, \
             p_titles_0_nominal) VALUES ('Entry:Item', 'EBOK', '{key}', '{location}', 1, 0, 'Title {key}')"
        ));
        if !more.is_empty() {
            self.sql(&format!("UPDATE Entries SET {more} WHERE p_cdeKey = '{key}'"));
        }
    }

    fn catalog(&self) -> Catalog {
        Catalog { pause: Duration::from_millis(1), ..Catalog::new(self.db(), program()) }
    }

    fn read(&self) -> Result<Vec<Book>, Unread> {
        self.catalog().read(&[], &|| false)
    }

    /// The titles listed, sorted.
    fn titles(&self) -> Vec<String> {
        let mut titles: Vec<_> = self.read().unwrap().into_iter().map(|b| b.metadata.title).collect();
        titles.sort();
        titles
    }
}

#[test]
fn a_book_has_its_title_people_series_progress_and_cover() {
    let fake = Fake::new(COLUMNS);
    fake.sql("CREATE TABLE Series (d_seriesId, d_itemCdeKey, d_itemPositionLabel)");
    let (cover, placeholder) = (fake.file("cover.jpg", 5000), fake.file("placeholder.jpg", 900));
    fake.book(
        "B1",
        &format!(
            "p_titles_0_nominal = 'Пік | \"one\"\n two', p_percentFinished = 42.5, p_thumbnail = '{cover}', \
             j_credits = '[{{\"kind\":\"Author\",\"name\":{{\"display\":\"Ann Bell\",\"collation\":\"Bell, Ann\"}}}},\
             {{\"kind\":\"Translator\",\"name\":{{\"display\":\"Cy Dee\"}}}}]'"
        ),
    );
    fake.book("B2", &format!("p_percentFinished = 100, p_thumbnail = '{placeholder}', j_credits = 'not json'"));
    fake.book("B3", "p_percentFinished = 0");
    fake.sql(
        "INSERT INTO Entries (p_type, p_cdeKey, p_titles_0_nominal) VALUES ('Entry:Item:Series', 'S1', 'The Set'); \
         INSERT INTO Series VALUES ('S1', 'B1', '2')",
    );
    let books = fake.read().unwrap();
    assert_eq!(books.len(), 3);
    let book = |key: &str| {
        let file = fake.dir.path().join(format!("{key}.kfx"));
        books.iter().find(|b| b.metadata.amazon.as_ref().unwrap().location == file).unwrap()
    };
    let status = |key: &str| ReadingStatus::of(&book(key).metadata.amazon.as_ref().unwrap().state());
    let first = book("B1");
    let meta = &first.metadata;
    assert_eq!((meta.title.as_str(), meta.authors.as_str()), ("Пік | \"one\" two", "Ann Bell"));
    assert_eq!((meta.series.as_str(), meta.series_index.as_str()), ("The Set", "2"));
    assert_eq!((meta.author_sort.as_str(), meta.cover.as_deref()), ("Bell, Ann", Some(cover.as_str())));
    assert_eq!(meta.amazon.as_ref().unwrap().progress, Some(4250));
    assert_eq!(status("B1"), ReadingStatus::Reading);
    assert_eq!((status("B2"), status("B3")), (ReadingStatus::Finished, ReadingStatus::Unread));
    assert_eq!((book("B2").metadata.cover.as_deref(), book("B2").metadata.authors.as_str()), (None, ""));
    // Nothing that works on a book by its path can reach the file, and the
    // place it has says nothing about the book.
    assert!(is_amazon_book(&first.path) && !first.path.exists());
    assert!(!first.path.to_str().unwrap().contains("B1"));
    assert_eq!(crate::library::format::BookFormat::from_path(&first.path), None);
}

#[test]
fn only_downloaded_protected_store_books_are_listed() {
    let fake = Fake::new(COLUMNS);
    fake.book("kept", "");
    fake.book("sample", "p_cdeType = 'EBSP'");
    fake.book("document", "p_cdeType = 'PDOC'");
    fake.book("cloud", "p_isArchived = 1, p_location = NULL");
    fake.book("archived", "p_isArchived = 1");
    fake.book("unprotected", "p_isDRMProtected = 0");
    fake.book("gone", "p_location = '/nonexistent/gone.kfx'");
    assert_eq!(fake.titles(), ["Title kept"]);
}

#[test]
fn missing_columns_cost_a_detail_or_the_whole_list() {
    let needed = COLUMNS.split(", j_credits").next().unwrap();
    let fake = Fake::new(needed);
    fake.book("B1", "");
    assert_eq!(fake.titles(), ["Title B1"], "without credits, covers, progress and series");
    let fake = Fake::new(&COLUMNS.replace("p_isDRMProtected, ", ""));
    assert_eq!(fake.read(), Err(Unread::Unusable("no p_isDRMProtected in it".into())));
}

#[test]
fn a_busy_catalog_is_tried_again_then_left() {
    let fake = Fake::new(COLUMNS);
    fake.book("B1", "");
    fake.busy(2);
    assert_eq!(fake.titles(), ["Title B1"]);
    fake.busy(99);
    assert_eq!(fake.read(), Err(Unread::Busy));
    fake.busy(0);
    assert_eq!(fake.catalog().read(&[], &|| true), Err(Unread::Busy), "Verso is closing");
}

#[test]
fn a_file_that_is_no_usable_catalog_gives_a_reason() {
    let fake = Fake::new(COLUMNS);
    let unusable = |fake: &Catalog| match fake.read(&[], &|| false) {
        Err(Unread::Unusable(why)) => why,
        other => panic!("{other:?}"),
    };
    let no_program = Catalog::new(fake.db(), "/nonexistent/sqlite3".into());
    assert!(unusable(&no_program).contains("can't start sqlite3"));
    // Reading one with a write-ahead log would make files beside it.
    let mut bytes = std::fs::read(fake.db()).unwrap();
    bytes[18..20].fill(2);
    std::fs::write(fake.db(), &bytes).unwrap();
    assert!(unusable(&fake.catalog()).contains("write-ahead"));
    bytes[18..20].fill(1);
    bytes[100..].fill(0xff);
    std::fs::write(fake.db(), &bytes).unwrap();
    assert!(unusable(&fake.catalog()).contains("malformed"));
    std::fs::write(fake.db(), b"no database, but longer than a header").unwrap();
    assert!(unusable(&fake.catalog()).contains("not a SQLite file"));
    std::fs::remove_file(fake.db()).unwrap();
    assert!(unusable(&fake.catalog()).contains("can't read it"));
}

#[test]
fn addresses_encode_all_but_plain_ascii() {
    for (path, uri) in [
        ("/mnt/us/documents/A-b_c.kfx", "file:///mnt/us/documents/A-b_c.kfx"),
        ("/d/It's (1), $2 & more!;=:@+*~.kfx", "file:///d/It's%20(1),%20$2%20&%20more!;=:@+*~.kfx"),
        ("/d/100% \"#<>?[\\]^`{|}", "file:///d/100%25%20%22%23%3C%3E%3F%5B%5C%5D%5E%60%7B%7C%7D"),
        ("/d/Пік é\n\u{7f}", "file:///d/%D0%9F%D1%96%D0%BA%20%C3%A9%0A%7F"),
    ] {
        assert_eq!(file_uri(Path::new(path)), uri);
    }
    assert_eq!(file_uri(Path::new(std::ffi::OsStr::from_bytes(b"/d/\xff"))), "file:///d/%FF");
}
