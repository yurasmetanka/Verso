//! Release notes as styled text (`NotesLook`), for the Updates page and the
//! pages of what's new (`settings/notes.rs`), and the look the user guide has too
//! (`settings/guide.rs`). The format
//! (`dist/release-notes/<version>.txt`) is plain text that reads as it is:
//! a line `## Heading` is a section heading, `- ` starts a bullet (its
//! wrapped lines hang under its text), and a blank line separates
//! paragraphs. Other lines continue the paragraph or bullet above them.
use crate::{
    gfx::{StyledBlock, StyledParagraph, TextStyle, Weight},
    i18n::L10n,
    ui::theme::{INK2, LineStyle, Theme},
};
use verso_update::Version;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Heading,
    Paragraph,
    Bullet,
    /// An item of a list that counts, its number in the text.
    Step,
}

/// The notes' paragraphs, headings and bullets, each with its kind.
fn items(notes: &str) -> Vec<(Kind, String)> {
    let mut items: Vec<(Kind, String)> = Vec::new();
    // The last item takes the lines that follow it until a blank line.
    let mut open = false;
    for line in notes.lines().map(str::trim) {
        if line.is_empty() {
            open = false;
        } else if let Some(heading) = line.strip_prefix("## ") {
            items.push((Kind::Heading, heading.trim().into()));
            open = false;
        } else if let Some(bullet) = line.strip_prefix("- ") {
            items.push((Kind::Bullet, bullet.trim().into()));
            open = true;
        } else if let Some((_, text)) = items.last_mut().filter(|_| open) {
            text.push(' ');
            text.push_str(line);
        } else {
            items.push((Kind::Paragraph, line.into()));
            open = true;
        }
    }
    items
}

/// What the notes list, without the headings: their bullets, or their
/// paragraphs where they have none.
pub fn points(notes: &str) -> Vec<String> {
    let items = items(notes);
    let kind = if items.iter().any(|(kind, _)| *kind == Kind::Bullet) { Kind::Bullet } else { Kind::Paragraph };
    items.into_iter().filter(|(k, _)| *k == kind).map(|(_, text)| text).collect()
}

/// How notes and the user guide are set.
pub struct NotesLook {
    heading: TextStyle,
    body: TextStyle,
    /// A version's name over its notes.
    title: LineStyle,
    /// From line to line of the body, where it isn't the style's own.
    line: Option<f32>,
    /// Of a bullet's text.
    indent: f32,
    /// Above a heading, a bullet or what follows a heading, and a paragraph.
    gaps: [f32; 3],
    /// Above a version that follows another.
    version_gap: f32,
}

impl NotesLook {
    /// On a page of their own: as what is new shows on the Updates page.
    pub fn page(t: &Theme) -> Self {
        let mm = |mm: f32| t.mm(mm) as f32;
        let title = t.text.bar_title;
        Self {
            heading: t.text.author.style.weight(Weight::SemiBold),
            body: title.style.weight(Weight::Regular),
            title,
            line: Some(mm(4.23)),
            indent: mm(3.3),
            gaps: [mm(2.4), mm(1.2), mm(1.2)],
            version_gap: mm(4.74),
        }
    }

    fn paragraph(&self, kind: Kind, text: String) -> StyledBlock {
        StyledBlock::Paragraph(self.styled(kind, usize::from(kind == Kind::Bullet), text))
    }

    /// One in `depth` lists.
    pub fn styled(&self, kind: Kind, depth: usize, text: String) -> StyledParagraph {
        let heading = kind == Kind::Heading;
        let indent = self.indent * depth as f32;
        StyledParagraph {
            text,
            spans: Vec::new(),
            base: if heading { self.heading } else { self.body },
            muted: INK2,
            indent,
            inert: true,
            keep: heading,
            bullet: (kind == Kind::Bullet).then_some(indent - self.indent),
            line: self.line,
        }
    }

    /// Between one and the next.
    pub fn gap(&self, before: Kind, after: Kind) -> StyledBlock {
        let [above_heading, small, above_paragraph] = self.gaps;
        let is_item = |kind| matches!(kind, Kind::Bullet | Kind::Step);
        StyledBlock::Gap(match (before, after) {
            (_, Kind::Heading) => above_heading,
            (Kind::Heading, _) => small,
            _ if is_item(before) && is_item(after) => small,
            _ => above_paragraph,
        })
    }

    /// The notes as paragraphs, headings and bullets, with gaps between them.
    fn blocks(&self, notes: &str) -> Vec<StyledBlock> {
        let mut blocks = Vec::new();
        let mut previous = None;
        for (kind, text) in items(notes) {
            if let Some(previous) = previous {
                blocks.push(self.gap(previous, kind));
            }
            previous = Some(kind);
            blocks.push(self.paragraph(kind, text));
        }
        blocks
    }

    /// The notes, or a line saying there are none.
    fn blocks_or_none(&self, notes: &str, l10n: L10n) -> Vec<StyledBlock> {
        let blocks = self.blocks(notes);
        if blocks.is_empty() { self.blocks(&l10n.t("update-no-notes")) } else { blocks }
    }

    /// One version's notes under its name; another's may stand above it.
    pub fn version(&self, version: &Version, notes: &str, l10n: L10n) -> Vec<StyledBlock> {
        let name = StyledBlock::Paragraph(StyledParagraph {
            text: format!("{} {version}", crate::i18n::APP_NAME),
            spans: Vec::new(),
            base: self.title.style,
            muted: INK2,
            indent: 0.0,
            inert: true,
            keep: true,
            bullet: None,
            line: Some(self.title.line as f32),
        });
        let mut blocks = vec![StyledBlock::Gap(self.version_gap), name, StyledBlock::Gap(self.gaps[1])];
        blocks.extend(self.blocks_or_none(notes, l10n));
        blocks
    }

    /// Lines as they are, a paragraph each.
    pub fn lines(&self, lines: &[String]) -> Vec<StyledBlock> {
        let line = |line: &String| [self.paragraph(Kind::Paragraph, line.clone()), StyledBlock::Gap(self.gaps[1])];
        lines.iter().filter(|line| !line.trim().is_empty()).flat_map(line).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// (text, heading, bullet) of each paragraph, and the gaps as "gap".
    fn parts(notes: &str) -> Vec<(String, bool, bool)> {
        NotesLook::page(&Theme::for_dpi(300))
            .blocks(notes)
            .into_iter()
            .map(|b| match b {
                StyledBlock::Paragraph(p) => {
                    assert_eq!(p.indent > 0.0, p.bullet.is_some(), "bullets, and only bullets, are indented");
                    (p.text, p.keep, p.bullet.is_some())
                }
                _ => ("gap".into(), false, false),
            })
            .collect()
    }

    #[test]
    fn notes_read_as_headings_bullets_and_paragraphs() {
        let notes = "Tenth beta.\nStill one paragraph.\n\n## Reading\n- Faster pages,\n  on every Kindle.\n- Fewer flashes.\n\nThanks!\n";
        let p = |s: &str| (s.to_owned(), false, false);
        assert_eq!(
            parts(notes),
            [
                p("Tenth beta. Still one paragraph."),
                p("gap"),
                ("Reading".into(), true, false),
                p("gap"),
                ("Faster pages, on every Kindle.".into(), false, true),
                p("gap"),
                ("Fewer flashes.".into(), false, true),
                p("gap"),
                p("Thanks!"),
            ]
        );
        assert_eq!(points(notes), ["Faster pages, on every Kindle.", "Fewer flashes."]);
        assert_eq!(points("Small fixes.\n\nThanks!"), ["Small fixes.", "Thanks!"]);
        assert!(parts("").is_empty() && parts("\n  \n").is_empty());
        let none = NotesLook::page(&Theme::for_dpi(300)).blocks_or_none("  ", L10n::english());
        assert!(matches!(&none[..], [StyledBlock::Paragraph(p)] if p.text == "No notes for this release."));
    }
}
