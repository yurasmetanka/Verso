//! The way to the catalogues: it follows the "a catalogue exists" flag
//! (including one saved while Books sits under Settings), and opens the one
//! there is, or the page that lists several.

use super::*;

fn catalogue(id: &str, name: &str) -> crate::store::Catalog {
    crate::store::Catalog {
        id: id.into(),
        name: name.into(),
        url: format!("http://127.0.0.1/opds/{id}"),
        username: String::new(),
        password: String::new(),
        preset: "other".into(),
    }
}

#[test]
fn a_catalogue_saved_or_removed_under_settings_is_taken_in() -> anyhow::Result<()> {
    let (store, root) = collection_fixture("catalogs-icon")?;
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let mut books = browsing_books(&t, screen, Rc::new(Worker::stub()), store.clone());
    assert!(!books.has_catalogs);
    // Coming back applies it, although no settings save happened.
    store.update_catalogs(|catalogs| catalogs.push(catalogue("one", "One")))?;
    with_cx(&t, screen, |cx| books.on_return(cx));
    assert!(books.has_catalogs);
    store.update_catalogs(|catalogs| catalogs.clear())?;
    with_cx(&t, screen, |cx| books.on_return(cx));
    assert!(!books.has_catalogs);
    // So does the next background pass (`apply_settings_changes`).
    store.update_catalogs(|catalogs| catalogs.push(catalogue("two", "Two")))?;
    with_cx(&t, screen, |cx| books.apply_folder_changes(cx));
    assert!(books.has_catalogs);
    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn one_catalog_opens_at_once_and_several_open_their_list() -> anyhow::Result<()> {
    let (store, root) = collection_fixture("catalogs-open")?;
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let mut books = browsing_books(&t, screen, Rc::new(Worker::stub()), store.clone());
    // One without an address isn't there yet.
    let empty = crate::store::Catalog { url: String::new(), ..catalogue("none", "") };
    store.update_catalogs(|catalogs| catalogs.push(empty))?;
    with_cx(&t, screen, |cx| books.on_return(cx));
    assert!(!books.has_catalogs);
    for (id, opens) in [("one", "Catalogue"), ("two", "Catalogs")] {
        store.update_catalogs(|catalogs| catalogs.push(catalogue(id, id)))?;
        with_cx(&t, screen, |cx| books.on_return(cx));
        let mut name = "";
        with_cx(&t, screen, |cx| {
            if let Action::Push(page) = books.choose(BrowseChoice::Catalogs, cx) {
                name = page.name();
            }
        });
        assert_eq!(name, opens, "after {id}");
    }
    // Without any there is no tile.
    store.update_catalogs(|catalogs| catalogs.clear())?;
    with_cx(&t, screen, |cx| books.on_return(cx));
    assert!(!books.has_catalogs);
    books.open_browse_panel(books.hand(), &t);
    assert!(books.browse_panel().unwrap().tile(BrowseChoice::Catalogs).is_none());
    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}
