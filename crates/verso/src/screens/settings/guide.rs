//! General → Help → User guide: a list of its chapters. One that is divided
//! lists its parts, and one that isn't, or a part, is text in pages. Only what
//! is opened is laid out (`crate::guide`). A link in the text opens what it
//! names one step deeper, so Back returns to the page with the link.
use std::borrow::Cow;
use std::ops::Range;

use crate::geom::{Point, Rect};
use crate::gfx::{StyledBlock, TextRenderer};
use crate::guide::{Device, Guide, Section as Chapter};
use crate::i18n::L10n;
use crate::platform::RefreshMode;
use crate::screens::paged_text::PagedText;
use crate::screens::release_notes::NotesLook;
use crate::screens::{Action, EventCx};
use crate::ui::gesture::Gesture;
use crate::ui::theme::Theme;
use crate::ui::widget::DrawCx;

use super::model::{Fill, Next, Page, Row, RowEvent, RowId, Section, row_for, row_key};
use super::{Env, PageId, SettingsScreen};

/// Over the first line.
const TOP_MM: f32 = 1.2;
/// How far beside its words a link still takes a touch.
const SLOP_MM: f32 = 2.0;
/// Around the words of a pressed link.
const PRESS_PAD_MM: f32 = 0.5;

const ROW: &str = "guide";

pub(super) struct GuidePage {
    /// The heading it was opened at; None for the list of chapters.
    at: Option<String>,
    title: String,
    /// The chapter that lists it.
    chapter: Option<String>,
    shows: Shows,
    next: Option<Next>,
}

enum Shows {
    /// Chapters, or the parts of one: what a link to it says, and its name.
    List(Vec<(String, String)>),
    Text(Box<Text>),
    /// The guide can't be read, or has no such part.
    Nothing(String),
}

impl GuidePage {
    /// The list of chapters. Search only builds its rows: there are none for
    /// it, as the guide isn't a setting.
    pub(super) fn chapters(env: &Env, opened: bool) -> Self {
        let l10n = env.store.l10n();
        let shows = if !opened {
            Shows::List(Vec::new())
        } else {
            match Guide::read(Device::of(&env.store)) {
                Ok(guide) => list(&guide.chapters),
                Err(e) => unread(&e, l10n),
            }
        };
        let title = PageId::UserGuide.title(l10n).into_owned();
        Self { at: None, title, chapter: None, shows, next: None }
    }

    /// The chapter, or the part, with heading `at`.
    pub(super) fn at(at: &str, env: &Env, t: &Theme) -> Self {
        let l10n = env.store.l10n();
        let mut page = Self {
            at: Some(at.to_owned()),
            title: PageId::UserGuide.title(l10n).into_owned(),
            chapter: None,
            shows: Shows::List(Vec::new()),
            next: None,
        };
        let found = Guide::read(Device::of(&env.store)).and_then(|guide| {
            let (section, chapter) = guide.find(at).ok_or_else(|| anyhow::anyhow!("it has no part {at:?}"))?;
            page.title.clone_from(&section.title);
            page.chapter = chapter.map(|chapter| chapter.slug.clone());
            Ok(match section.parts.as_slice() {
                [] => Shows::Text(Box::new(Text::new(section, &guide, t))),
                parts => list(parts),
            })
        });
        page.shows = found.unwrap_or_else(|e| unread(&e, l10n));
        page
    }
}

fn list(sections: &[Chapter]) -> Shows {
    Shows::List(sections.iter().map(|section| (section.slug.clone(), section.title.clone())).collect())
}

fn unread(e: &anyhow::Error, l10n: L10n) -> Shows {
    log::error!("user guide: {e:#}");
    Shows::Nothing(l10n.t("help-guide-unread").into_owned())
}

impl Page for GuidePage {
    fn id(&self) -> PageId {
        PageId::UserGuide
    }

    fn screen_name(&self) -> &'static str {
        match self.at {
            Some(_) => "User guide chapter",
            None => PageId::UserGuide.log_name(),
        }
    }

    fn relayout_screen(&self) -> SettingsScreen {
        self.at.clone().map_or(PageId::UserGuide.into(), SettingsScreen::Guide)
    }

    fn up(&self) -> Option<SettingsScreen> {
        Some(match (&self.at, &self.chapter) {
            (None, _) => PageId::Help.into(),
            (Some(_), None) => PageId::UserGuide.into(),
            (Some(_), Some(chapter)) => SettingsScreen::Guide(chapter.clone()),
        })
    }

    fn heading(&self, _l10n: L10n) -> Cow<'static, str> {
        self.title.clone().into()
    }

    fn sections(&self) -> Vec<Section> {
        let rows = match &self.shows {
            Shows::List(rows) => {
                rows.iter().map(|(slug, title)| Row::link(row_for(ROW, slug), title).search("")).collect()
            }
            Shows::Text(_) => return Vec::new(),
            Shows::Nothing(why) => vec![Row::text("unread", why)],
        };
        vec![Section::new(rows)]
    }

    fn on_row(&mut self, id: RowId, event: RowEvent, _cx: &mut EventCx) -> Action {
        if let (Some(slug), RowEvent::Tap) = (row_key(id, ROW), event) {
            self.next = Some(Next::To(SettingsScreen::Guide(slug.to_owned()), None));
        }
        Action::None
    }

    fn next(&mut self) -> Option<Next> {
        self.next.take()
    }

    fn fill(&self) -> Option<Fill> {
        matches!(self.shows, Shows::Text(_)).then_some(Fill::BelowTitle)
    }

    fn place_fill(&mut self, _screen: Rect, area: Rect, t: &Theme) {
        let Shows::Text(text) = &mut self.shows else { return };
        let top = t.mm(TOP_MM);
        text.pages.place(Rect { y: area.y + top, h: area.h - top, ..area }.inset_xy(t.sizes.margin_page, 0), t);
    }

    fn lay_out_fill(&mut self, text: &mut TextRenderer) {
        if let Shows::Text(shown) = &mut self.shows {
            shown.lay_out(text);
        }
    }

    fn parts(&self) -> (usize, usize) {
        match &self.shows {
            Shows::Text(text) => (text.pages.pager.page, text.pages.pager.pages),
            _ => (0, 1),
        }
    }

    fn show_part(&mut self, part: usize, _cx: &mut EventCx) {
        if let Shows::Text(text) = &mut self.shows {
            text.pages.pager.set(part, text.pages.pager.pages);
        }
    }

    fn draw_fill(&mut self, cx: &mut DrawCx) {
        if let Shows::Text(text) = &mut self.shows {
            text.draw(cx);
        }
    }

    fn fill_gesture(&mut self, g: &Gesture, cx: &mut EventCx) -> Action {
        let Shows::Text(text) = &mut self.shows else { return Action::None };
        let before = text.pressed;
        let opened = text.on_gesture(g, cx.theme);
        if text.pressed != before {
            cx.redraw();
        }
        if let Some(slug) = opened {
            self.next = Some(Next::To(SettingsScreen::Guide(slug), None));
        }
        Action::None
    }
}

/// A chapter's or a part's text.
struct Text {
    pages: PagedText,
    links: Vec<Link>,
    /// The page last laid out, and the links on it.
    shown: Option<(usize, Vec<Shown>)>,
    /// The link under the finger, of `links`.
    pressed: Option<usize>,
}

/// A link on the page shown, of `Text::links`, and where it is, line by line.
type Shown = (usize, Vec<Rect>);

/// Words that lead elsewhere in the guide.
struct Link {
    block: usize,
    bytes: Range<usize>,
    slug: String,
}

impl Text {
    fn new(section: &Chapter, guide: &Guide, t: &Theme) -> Self {
        let look = NotesLook::page(t);
        let (mut blocks, mut links) = (Vec::new(), Vec::new());
        let mut before = None;
        for item in section.items(&|slug| guide.find(slug).is_some()) {
            if let Some(before) = before.replace(item.kind) {
                blocks.push(look.gap(before, item.kind));
            }
            let block = blocks.len();
            links.extend(item.links.into_iter().map(|(bytes, slug)| Link { block, bytes, slug }));
            let mut paragraph = look.styled(item.kind, item.depth, item.text);
            paragraph.spans = item.spans;
            blocks.push(StyledBlock::Paragraph(paragraph));
        }
        let pages = PagedText::new(blocks, "user guide").with_pager_elsewhere();
        Self { pages, links, shown: None, pressed: None }
    }

    fn lay_out(&mut self, text: &mut TextRenderer) {
        if !self.pages.laid_out() {
            self.shown = None;
        }
        self.pages.lay_out(text);
        let page = self.pages.pager.page;
        if self.shown.as_ref().is_none_or(|(shown, _)| *shown != page) {
            let places = self.links.iter().enumerate().filter_map(|(i, link)| {
                let rects = self.pages.rects(text, link.block, link.bytes.clone());
                (!rects.is_empty()).then_some((i, rects))
            });
            self.shown = Some((page, places.collect()));
            self.pressed = None;
        }
    }

    /// The link nearest to `p`, of those that are close enough.
    fn link_at(&self, p: Point, t: &Theme) -> Option<usize> {
        let slop = t.mm(SLOP_MM);
        let away = |r: &Rect| {
            let (dx, dy) = ((r.x - p.x).max(p.x - r.right()).max(0), (r.y - p.y).max(p.y - r.bottom()).max(0));
            (dx <= slop && dy <= slop).then_some(dx * dx + dy * dy)
        };
        let (_, links) = self.shown.as_ref()?;
        let near = links.iter().filter_map(|(i, rects)| Some((rects.iter().filter_map(away).min()?, *i)));
        near.min().map(|(_, i)| i)
    }

    /// Where the link that was tapped leads.
    fn on_gesture(&mut self, g: &Gesture, t: &Theme) -> Option<String> {
        match g {
            Gesture::Down(p) => {
                self.pressed = self.link_at(*p, t);
                None
            }
            Gesture::LongPress(_) => None,
            Gesture::Tap(_) | Gesture::End(_) => self.pressed.take().map(|i| self.links[i].slug.clone()),
            Gesture::Move(_) | Gesture::Swipe { .. } | Gesture::Cancel(_) => {
                self.pressed = None;
                None
            }
        }
    }

    fn draw(&mut self, cx: &mut DrawCx) {
        self.pages.draw(cx);
        let Some((_, links)) = &self.shown else { return };
        let pad = cx.theme.mm(PRESS_PAD_MM);
        for (_, rects) in links.iter().filter(|(i, _)| Some(*i) == self.pressed) {
            for rect in rects {
                let rect = rect.inset_xy(-pad, 0);
                cx.canvas.invert_rect(rect);
                cx.hint(rect, RefreshMode::Fast);
            }
        }
    }
}

#[cfg(test)]
impl GuidePage {
    /// The links on the page shown: where each leads, and its first line's place.
    pub(super) fn links(&self) -> Vec<(String, Rect)> {
        let Shows::Text(text) = &self.shows else { return Vec::new() };
        let shown = text.shown.iter().flat_map(|(_, links)| links);
        shown.map(|(i, rects)| (text.links[*i].slug.clone(), rects[0])).collect()
    }
}
