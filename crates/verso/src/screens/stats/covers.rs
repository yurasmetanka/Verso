//! Reading Stats' covers, and the next book's at the end of a book. A page asks for the ones it shows while it draws;
//! those not decoded yet come from a thread of their own, so a page is up
//! before its covers are, and wake the UI when they are all here (or every
//! `WAKE_EVERY` while many are on their way, so a slow batch still shows).
//!
//! Each cover is decoded once per size and kept until the screen closes, up
//! to `KEEP` of them. A page left before its covers came drops the rest: the
//! thread always works on what the last drawing asked for.
//!
//! A piece of a bar can be far taller than its cover, so it shows the middle
//! of it. It is cut from the stored thumbnail (288 × 432) and enlarged by at
//! most 1.7: a little soft, and not worth a third stored size.

use std::collections::{HashMap, VecDeque};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use crate::geom::Rect;
use crate::gfx::dither_picture;
use crate::library::covers::{self, CoverImage};
use crate::lock::MutexExt;
use crate::platform::Waker;
use crate::store::Store;

/// Decoded covers kept: two full months, or about 20 weeks.
const KEEP: usize = 120;
/// Stored covers the thread keeps decoded: a week's bars show the same few
/// books at different heights.
const SOURCES: usize = 6;
const WAKE_EVERY: Duration = Duration::from_millis(400);

/// A cover at a size.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Want {
    key: String,
    w: i32,
    h: i32,
}

/// What `Covers::get` has to show now.
pub enum Picture<'a> {
    Ready(&'a CoverImage),
    /// On its way.
    Coming,
    /// It can't be read: the drawn cover stands in.
    Missing,
}

#[derive(Default)]
struct Queue {
    wants: VecDeque<Want>,
    /// The one being decoded.
    busy: Option<Want>,
    closed: bool,
}

#[derive(Default)]
struct Shared {
    queue: Mutex<Queue>,
    more: Condvar,
}

struct Held {
    image: Option<CoverImage>,
    /// The last drawing that showed it.
    seen: u64,
}

type Done = (Want, Option<CoverImage>);

pub struct Covers {
    store: Store,
    waker: Waker,
    /// The thread's side; None until a page asks for a cover, or with no
    /// thread to be had.
    shared: Option<Arc<Shared>>,
    done: Option<Receiver<Done>>,
    failed: bool,
    have: HashMap<Want, Held>,
    /// What this drawing asked for and didn't get.
    missing: Vec<Want>,
    frame: u64,
}

impl Covers {
    pub fn new(store: &Store, waker: Waker) -> Self {
        Self {
            store: store.file_context(),
            waker,
            shared: None,
            done: None,
            failed: false,
            have: HashMap::new(),
            missing: Vec::new(),
            frame: 0,
        }
    }

    /// Before a drawing.
    pub fn begin(&mut self) {
        self.arrived();
        self.frame += 1;
        self.missing.clear();
    }

    /// Takes in what the thread has finished. Whether anything came.
    pub fn arrived(&mut self) -> bool {
        let Some(done) = &self.done else { return false };
        let before = self.have.len();
        self.have.extend(done.try_iter().map(|(want, image)| (want, Held { image, seen: self.frame })));
        self.have.len() != before
    }

    /// The cover `key` filling `w` × `h`.
    pub fn get(&mut self, key: &str, w: i32, h: i32) -> Picture<'_> {
        let want = Want { key: key.to_owned(), w, h };
        if self.failed || w <= 0 || h <= 0 {
            return Picture::Missing;
        }
        if !self.have.contains_key(&want) {
            self.missing.push(want);
            return Picture::Coming;
        }
        let frame = self.frame;
        match self.have.get_mut(&want) {
            Some(held) => {
                held.seen = frame;
                held.image.as_ref().map_or(Picture::Missing, Picture::Ready)
            }
            None => Picture::Coming,
        }
    }

    /// After a drawing: hands the thread what is missing, in the order it was
    /// asked for, and lets go of what hasn't been shown lately.
    pub fn finish(&mut self) {
        let missing = std::mem::take(&mut self.missing);
        if !missing.is_empty() && self.shared.is_none() {
            self.start();
        }
        if let Some(shared) = &self.shared {
            let mut queue = shared.queue.lock_unpoisoned();
            queue.wants.clear();
            for want in missing {
                if queue.busy.as_ref() != Some(&want) && !queue.wants.contains(&want) {
                    queue.wants.push_back(want);
                }
            }
            shared.more.notify_one();
        }
        if self.have.len() > KEEP {
            let mut seen: Vec<u64> = self.have.values().map(|h| h.seen).collect();
            seen.sort_unstable();
            let oldest = seen[self.have.len() - KEEP].min(self.frame);
            self.have.retain(|_, held| held.seen >= oldest);
        }
    }

    /// Covers on their way.
    pub fn busy(&self) -> bool {
        self.shared.as_ref().is_some_and(|shared| {
            let queue = shared.queue.lock_unpoisoned();
            queue.busy.is_some() || !queue.wants.is_empty()
        })
    }

    fn start(&mut self) {
        let shared = Arc::new(Shared::default());
        let (tx, rx) = mpsc::channel();
        let (store, waker, side) = (self.store.clone(), self.waker.clone(), Arc::clone(&shared));
        let spawned = std::thread::Builder::new()
            .name("verso-stats-covers".into())
            .spawn(move || run(&store, &waker, &side, &tx));
        match spawned {
            Ok(_) => (self.shared, self.done) = (Some(shared), Some(rx)),
            Err(e) => {
                log::error!("reading stats covers: {e}");
                self.failed = true;
            }
        }
    }
}

impl Drop for Covers {
    fn drop(&mut self) {
        if let Some(shared) = &self.shared {
            shared.queue.lock_unpoisoned().closed = true;
            shared.more.notify_one();
        }
    }
}

fn run(store: &Store, waker: &Waker, shared: &Shared, tx: &Sender<Done>) {
    let mut sources: VecDeque<(String, bool, CoverImage)> = VecDeque::new();
    let (mut woke, mut unseen) = (Instant::now(), false);
    loop {
        let mut queue = shared.queue.lock_unpoisoned();
        queue.busy = None;
        if unseen && (queue.wants.is_empty() || woke.elapsed() >= WAKE_EVERY) {
            waker.wake();
            (woke, unseen) = (Instant::now(), false);
        }
        while queue.wants.is_empty() && !queue.closed {
            queue = shared.more.wait(queue).unwrap_or_else(|e| e.into_inner());
        }
        if queue.closed {
            return;
        }
        if !unseen {
            woke = Instant::now();
        }
        let Some(want) = queue.wants.pop_front() else { continue };
        queue.busy = Some(want.clone());
        drop(queue);
        let image = cut(store, &mut sources, &want).inspect_err(|e| log::warn!("reading stats cover: {e:#}")).ok();
        if tx.send((want, image)).is_err() {
            return;
        }
        unseen = true;
    }
}

/// The middle of a stored cover, filling the size wanted, dithered for the
/// panel.
fn cut(store: &Store, sources: &mut VecDeque<(String, bool, CoverImage)>, want: &Want) -> anyhow::Result<CoverImage> {
    let (w, h) = (want.w as u32, want.h as u32);
    let small = w <= covers::SMALL_WIDTH && h <= covers::SMALL_HEIGHT;
    let held = sources.iter().position(|(key, s, _)| *key == want.key && *s == small);
    if let Some(source) = held.and_then(|i| sources.remove(i)) {
        sources.push_back(source);
    } else {
        let image = match small {
            true => covers::load_small(store, &want.key)?,
            false => covers::load(&store.cover_path(&want.key), store.color_mode())?,
        };
        sources.push_back((want.key.clone(), small, image));
        if sources.len() > SOURCES {
            sources.pop_front();
        }
    }
    let Some((.., image)) = sources.back() else { anyhow::bail!("no cover") };
    let (iw, ih) = image.dimensions();
    let (pw, ph) = covers::fill_crop(iw, ih, w, h);
    let part = Rect::new((iw - pw) as i32 / 2, (ih - ph) as i32 / 2, pw as i32, ph as i32);
    let mut cut = covers::resize_part(image, part, w, h);
    if let CoverImage::Gray(gray) = &mut cut {
        dither_picture(gray, w as usize, 0, 0, store.settings().deep_blacks);
    }
    Ok(cut)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn wait(covers: &mut Covers) {
        let start = Instant::now();
        while covers.busy() {
            assert!(start.elapsed() < Duration::from_secs(10), "the covers never came");
            std::thread::sleep(Duration::from_millis(2));
        }
    }

    /// A stored cover, black over its top third and white below.
    fn store_cover(store: &Store, key: &str) {
        let image = image::GrayImage::from_fn(covers::WIDTH, covers::HEIGHT, |_, y| {
            image::Luma([if y < covers::HEIGHT / 3 { 0 } else { 255 }])
        });
        let path = store.cover_path(key);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        image.save_with_format(&path, image::ImageFormat::Png).unwrap();
    }

    #[test]
    fn a_cover_comes_after_the_page_and_is_decoded_once() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::at(dir.path().to_path_buf());
        store_cover(&store, "aa11");
        let wakes = Arc::new(AtomicUsize::new(0));
        let count = Arc::clone(&wakes);
        let mut c = Covers::new(
            &store,
            Waker::new(move || {
                count.fetch_add(1, Ordering::SeqCst);
            }),
        );
        c.begin();
        assert!(matches!(c.get("aa11", 144, 144), Picture::Coming));
        assert!(matches!(c.get("aa11", 144, 144), Picture::Coming));
        assert!(matches!(c.get("gone", 144, 144), Picture::Coming));
        c.finish();
        wait(&mut c);
        c.begin();
        assert_eq!(wakes.load(Ordering::SeqCst), 1, "one wake for the batch");
        let Picture::Ready(image) = c.get("aa11", 144, 144) else { panic!("the cover is here") };
        assert_eq!(image.dimensions(), (144, 144));
        // The middle 144 of 216 rows: the black third ends at row 36 of them.
        let CoverImage::Gray(gray) = image else { panic!("gray") };
        assert!(gray.get_pixel(70, 20)[0] < 0x40 && gray.get_pixel(70, 60)[0] > 0xf0, "cut from the middle");
        assert!(matches!(c.get("gone", 144, 144), Picture::Missing), "the drawn cover, and no second try");
        c.finish();
        assert!(!c.busy());
    }
}
