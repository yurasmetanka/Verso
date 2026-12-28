//! What the field shows and the types its state is built from. Content:
//! `Shown` (the Dictionary tab's blocks), `headword` and `said` for its
//! title, `say`, `spaced`, `plain`, `styled_blocks` (with `styled` and
//! `span_style`). Queries: `same_query`, `one_line`. Types: `LookupEvent`,
//! `Snapshot`, `Visit`, `WordPress`, `Choosing`.
use super::*;
use crate::dictionary::{Entry, worker::BaseForms};
use std::borrow::Cow;

/// Lines apart, to the size of the type.
const MESSAGE_LINE: f32 = 1.5625;
const READING_LINE: f32 = 1.42;
/// A longer pronunciation stays in the text.
const SAID: usize = 48;
/// Nesting levels that indent; deeper blocks stay at the last level.
const MAX_DEPTH: u8 = 4;

/// The renderer's flags for a dictionary span style.
fn span_style(style: Style) -> SpanStyle {
    [
        (Style::BOLD, SpanStyle::BOLD),
        (Style::ITALIC, SpanStyle::ITALIC),
        (Style::MUTED, SpanStyle::MUTED),
        (Style::PHONETIC, SpanStyle::PHONETIC),
        (Style::LINK, SpanStyle::UNDERLINE),
    ]
    .into_iter()
    .filter(|(from, _)| style.contains(*from))
    .fold(SpanStyle::default(), |all, (_, to)| all.union(to))
}

/// Unstyled text. Status and provenance lines are `inert`: touches never
/// look up their words.
pub(super) fn plain(text: String, base: TextStyle, inert: bool) -> StyledBlock {
    StyledBlock::Paragraph(StyledParagraph {
        text,
        spans: Vec::new(),
        base,
        muted: INK2,
        indent: 0.0,
        inert,
        keep: false,
        bullet: false,
        line: None,
    })
}

/// A text or heading block with its styles and indentation.
fn styled(block: &Block, t: &Theme) -> StyledBlock {
    let spans = block
        .spans
        .iter()
        .map(|span| StyledSpan { bytes: span.start as usize..span.end as usize, style: span_style(span.style) })
        .collect();
    let base =
        if block.kind == BlockKind::Heading { t.dictionary_body.weight(Weight::SemiBold) } else { t.dictionary_body };
    StyledBlock::Paragraph(StyledParagraph {
        text: block.text.clone(),
        spans,
        base,
        muted: INK2,
        indent: (i32::from(block.depth.min(MAX_DEPTH)) * t.dictionary_indent) as f32,
        inert: false,
        keep: false,
        bullet: false,
        line: None,
    })
}

/// Definition blocks for the text renderer: gaps, rules, styled text and
/// Verso's notices.
pub(crate) fn styled_blocks<'a>(
    blocks: &'a [Block],
    t: &'a Theme,
    l10n: L10n,
) -> impl Iterator<Item = StyledBlock> + 'a {
    let gap = t.dictionary_body.line_height() / 2.0;
    blocks.iter().map(move |block| match block.kind {
        BlockKind::Gap => StyledBlock::Gap(gap),
        BlockKind::Rule => StyledBlock::Rule { space: gap, thickness: t.hairline, gray: LINE },
        BlockKind::Text | BlockKind::Heading => styled(block, t),
        BlockKind::Notice(notice) => styled(&Block::plain(notice_text(notice, l10n)), t),
    })
}

fn notice_text(notice: Notice, l10n: L10n) -> Cow<'static, str> {
    l10n.t(match notice {
        Notice::NoText => "lookup-entry-no-text",
        Notice::Omitted => "lookup-entries-omitted",
    })
}

/// A message, or a quieter line under one.
pub(super) fn say(text: String, soft: bool, t: &Theme) -> StyledBlock {
    let style = t.text.author.style.gray(if soft { INK_SOFT } else { INK });
    let StyledBlock::Paragraph(line) = plain(text, style, true) else { unreachable!("plain text is a paragraph") };
    StyledBlock::Paragraph(StyledParagraph { line: Some(style.size * MESSAGE_LINE), ..line })
}

/// Text to read, with more room between its lines than elsewhere: the field
/// is narrow and the type large.
pub(super) fn spaced(block: StyledBlock) -> StyledBlock {
    match block {
        StyledBlock::Paragraph(p) if p.line.is_none() => {
            StyledBlock::Paragraph(StyledParagraph { line: Some(p.base.size * READING_LINE), ..p })
        }
        block => block,
    }
}

/// What the Dictionary tab shows, apart from its title.
pub(super) struct Shown<'a> {
    pub(super) state: &'a State,
    pub(super) pending: bool,
    /// The query is too long to be a word.
    pub(super) long: bool,
    pub(super) warnings: &'a [crate::dictionary::worker::Warning],
    pub(super) forms_hint: bool,
    /// The dictionaries that were asked.
    pub(super) asked: usize,
    /// The headword the title has, which the text then leaves out.
    pub(super) title: Option<&'a str>,
    /// How the word is said stands beside the title, and isn't in the text.
    pub(super) said: bool,
}

impl Shown<'_> {
    /// All of it shares one pagination, including provenance and errors.
    pub(super) fn blocks(&self, t: &Theme, l10n: L10n) -> Vec<StyledBlock> {
        if self.pending {
            return vec![say(l10n.t("lookup-looking-up").into_owned(), false, t)];
        }
        let gap = t.dictionary_body.line_height() / 2.0;
        let line = |key: &str, soft| say(l10n.t(key).into_owned(), soft, t);
        let mut blocks = match self.state {
            State::Definition { entries, base_forms } => {
                return self.definition(entries, base_forms.as_ref(), t, l10n).into_iter().map(spaced).collect();
            }
            State::Missing => vec![line("lookup-msg-none-found", false)],
            State::Disabled => vec![line("lookup-msg-disabled", false)],
            State::NoResult => {
                let hint = if self.long { "lookup-miss-long-hint" } else { "lookup-miss-hint" };
                vec![say(l10n.count("lookup-miss", self.asked), false, t), line(hint, true)]
            }
            State::Error(_) => vec![line("lookup-read-error", false)],
        };
        if !self.warnings.is_empty() {
            blocks.extend([StyledBlock::Gap(gap), line("lookup-incomplete", false)]);
        }
        if self.forms_hint {
            blocks.push(line("lookup-forms-hint", true));
        }
        blocks
    }

    fn definition(&self, entries: &[Entry], forms: Option<&BaseForms>, t: &Theme, l10n: L10n) -> Vec<StyledBlock> {
        let gap = t.dictionary_body.line_height() / 2.0;
        let mut blocks = Vec::new();
        let forms = forms.map(|forms| {
            let text = if forms.parts {
                l10n.fmt("lookup-parts-of", &[("query", forms.query.as_str().into())])
            } else {
                let count = [("count", forms.count.into()), ("query", forms.query.as_str().into())];
                l10n.fmt("lookup-base-forms-of", &count)
            };
            plain(text, t.dictionary_body.gray(INK_SOFT), true)
        });
        // Over the words it explains, or at the end when the title is the one.
        let (over, under) = if self.title.is_some() { (None, forms) } else { (forms, None) };
        blocks.extend(over.into_iter().flat_map(|line| [line, StyledBlock::Gap(gap)]));
        for (i, entry) in entries.iter().enumerate() {
            if i > 0 {
                blocks.push(StyledBlock::Rule { space: gap, thickness: t.hairline, gray: LINE });
            }
            if self.title != Some(entry.headword.trim()) {
                blocks.push(plain(entry.headword.clone(), t.dictionary_headword, false));
            }
            let said = usize::from(i == 0 && self.said);
            blocks.extend(styled_blocks(&entry.blocks[said.min(entry.blocks.len())..], t, l10n));
        }
        blocks.extend(under.into_iter().flat_map(|line| [StyledBlock::Gap(gap), line]));
        blocks
    }
}

/// The headword that can be the title: the first one, unless there are parts
/// or several base forms, which are then listed under the word looked up.
pub(super) fn headword(state: &State) -> Option<&str> {
    let State::Definition { entries, base_forms } = state else { return None };
    let one = base_forms.as_ref().is_none_or(|forms| !forms.parts && forms.count <= 1);
    entries.first().filter(|_| one).map(|entry| entry.headword.trim()).filter(|word| !word.is_empty())
}

/// How the word is said, when the entry begins with a line that has nothing
/// else.
pub(super) fn said(state: &State) -> Option<&str> {
    let State::Definition { entries, .. } = state else { return None };
    let block = entries.first()?.blocks.first().filter(|b| b.kind == BlockKind::Text)?;
    let phonetic = |at: usize| {
        let mut spans = block.spans.iter().filter(|s| s.style.contains(Style::PHONETIC));
        spans.any(|s| (s.start as usize..s.end as usize).contains(&at))
    };
    let mut letters = block.text.char_indices().filter(|(_, c)| c.is_alphanumeric()).peekable();
    let all = letters.peek().is_some() && letters.all(|(at, _)| phonetic(at));
    let text = block.text.trim();
    (all && text.chars().count() <= SAID && !text.contains('\n')).then_some(text)
}

pub enum LookupEvent {
    Close,
    /// The tiles' actions on the book's selection.
    Highlight,
    /// Highlight was long-pressed: open the style picker (`pick_style`).
    PickStyle,
    /// Save the highlight with what was picked.
    HighlightAs(crate::annotations::Mark),
    Note,
    /// Search the book for the submitted query.
    Search(String),
    Extend,
    /// Open dictionary management at this lookup's set, or at the list of
    /// sets while the worker hasn't yet said which set the lookup resolves to.
    Manage(Option<String>),
    Set(String),
    /// Another Wikipedia was chosen, for this book.
    Edition(Edition),
    /// A language to translate into was chosen, for every book.
    Target(&'static str),
    /// Another translation service was chosen, for every book.
    Provider(Provider),
    /// The block was pulled up (true) or down; the next lookup opens so.
    Resized(bool),
    /// Install the word-forms pack, offered under a Russian miss.
    Install(Module),
    /// Open the dictionaries that can be downloaded.
    GetDictionaries,
}

/// A finished reply, kept so Back can show it again without the worker.
pub(super) struct Snapshot {
    pub(super) revision: u64,
    pub(super) matches: Vec<Match>,
    pub(super) state: State,
    pub(super) active_set: String,
    pub(super) set_known: bool,
}

/// An earlier lookup in a chain: Back returns to its word, tab, dictionary
/// and page.
pub(super) struct Visit {
    pub(super) query: String,
    pub(super) tab: Tab,
    /// The page each tab showed.
    pub(super) pages: [usize; 3],
    pub(super) selected: Option<String>,
    pub(super) context: Option<ContextWindow>,
    pub(super) snapshot: Option<Box<Snapshot>>,
    pub(super) online: Replies,
}

/// A touch on the definition, which looks up the word under it on release.
pub(super) struct WordPress {
    pub(super) at: Point,
    /// The word, found by the next draw (which has the text renderer):
    /// `None` until then, `Some(None)` when no word is there.
    pub(super) hit: Option<Option<StyledWordHit>>,
    pub(super) long: bool,
    /// Released before a draw found the word: that draw looks it up.
    pub(super) released: bool,
}

/// Whether two queries are the same words, ignoring case and line breaks.
pub(super) fn same_query(a: &str, b: &str) -> bool {
    one_line(a).to_lowercase() == one_line(b).to_lowercase()
}

/// A passage may have several paragraphs, which the header and the field
/// (which drops line breaks) show as one line.
pub(super) fn one_line(query: &str) -> String {
    query.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// What a row of the list of dictionaries does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Pick {
    /// Shows this match.
    Match(usize),
    /// Asks this set.
    Set(usize),
    Nothing,
}

/// What the open list is for.
pub(super) enum Choosing {
    /// A dictionary with the word, or another set.
    Dictionary(Vec<Pick>),
    /// One of Wikipedia's matches.
    Match,
    /// A Wikipedia, in the rows' order.
    Edition(Vec<Edition>),
    /// A language to translate from (None detects it), in the rows' order.
    Source(Vec<Option<&'static str>>),
    /// A language to translate into, in the rows' order.
    Target(Vec<&'static str>),
    /// A translation service, in `Provider::ALL`'s order.
    Provider,
}
