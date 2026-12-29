//! The small app-wide questions: exit (or SSH still on at exit), and USB
//! connected. They come over whatever is open and take its panel's place
//! (`DrawCx::bare`), so no touches reach the screen below.
use crate::gfx::Icon;
use crate::i18n::L10n;
use crate::screens::question::{Question, Reply, Title, WIDTHS_MM};
use crate::screens::{Action, EventCx, Screen};
use crate::ui::gesture::Gesture;
use crate::ui::widget::DrawCx;
use crate::ui::widgets::side_panel::Side;

/// The room of the USB question's text: 106 px at 300 dpi.
const USB_ROOM_MM: f32 = 9.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExitChoice {
    Stay,
    /// Exit, leaving SSH on if it is.
    Exit,
    StopSsh,
}

/// Asks before Verso exits. With SSH on it offers to turn it off first.
pub(crate) struct ExitPrompt {
    question: Question<()>,
    l10n: L10n,
    pub(crate) ssh: bool,
}

impl ExitPrompt {
    /// `side` is that of the panel Exit was tapped in, if it was in one.
    pub fn new(ssh: bool, side: Option<Side>, l10n: L10n) -> Self {
        let stay = (Icon::ArrowLeft, "exit-stay");
        let question = |title, text, answers: &[(Icon, &str)]| {
            let answers = answers.iter().map(|&(icon, key)| (icon, l10n.t(key).into_owned())).collect();
            Question::new((), Title::plain(l10n.t(title)), text, answers)
        };
        let mut question = if ssh {
            let answers = [(Icon::Power, "exit-ssh-off-and-exit"), (Icon::Exit, "exit-ssh-leave-on"), stay];
            question("exit-ssh-on-title", Self::ssh_message(l10n), &answers).sized(&WIDTHS_MM[1..], 0.0)
        } else {
            let device = crate::platform::device_name();
            let text = l10n.fmt("exit-home-opens", &[("device", device.into())]);
            question("exit-title", text, &[(Icon::Exit, "exit-button"), stay])
        };
        if let Some(side) = side {
            question = question.on_side(side);
        }
        Self { question, l10n, ssh }
    }

    fn ssh_message(l10n: L10n) -> String {
        l10n.t("exit-ssh-on-message").into_owned()
    }

    #[cfg(test)]
    pub fn answers(&self) -> &[crate::ui::widgets::tile::Tile] {
        self.question.answers()
    }

    pub fn set_stopping(&mut self, stopping: bool) {
        if stopping {
            self.question.start_working(self.l10n.t("exit-ssh-turning-off"));
        } else {
            self.question.stop_working(Self::ssh_message(self.l10n));
        }
    }

    pub fn draw(&mut self, cx: &mut DrawCx) {
        self.question.draw(cx);
    }

    pub fn on_gesture(&mut self, g: &Gesture) -> Option<ExitChoice> {
        Some(match (self.question.on_gesture(g)?, self.ssh) {
            (Reply::Answer(0), true) => ExitChoice::StopSsh,
            (Reply::Answer(0), false) | (Reply::Answer(1), true) => ExitChoice::Exit,
            (Reply::Answer(_) | Reply::Outside, _) => ExitChoice::Stay,
        })
    }
}

/// It comes by itself, when the cable does, also over a book.
pub(crate) struct UsbPrompt(Question<()>);

impl UsbPrompt {
    pub fn new(l10n: L10n) -> Self {
        Self::on(crate::platform::device_name(), l10n)
    }

    fn on(device: &str, l10n: L10n) -> Self {
        let text = l10n.fmt("usb-connected-message", &[("device", device.into())]);
        let answers = [(Icon::Exit, "exit-button"), (Icon::BookOpen, "usb-keep-reading")];
        let answers = answers.map(|(icon, key)| (icon, l10n.t(key).into_owned()));
        let title = Title::plain(l10n.t("usb-connected-title"));
        Self(Question::new((), title, text, answers.into()).sized(&WIDTHS_MM[2..], USB_ROOM_MM))
    }

    #[cfg(test)]
    pub fn answers(&self) -> &[crate::ui::widgets::tile::Tile] {
        self.0.answers()
    }
}

impl Screen for UsbPrompt {
    fn draw(&mut self, cx: &mut DrawCx) {
        self.0.draw(cx);
    }

    fn on_gesture(&mut self, g: Gesture, cx: &mut EventCx) -> Action {
        let before = self.0.pressed();
        let reply = self.0.on_gesture(&g);
        if reply.is_some() || self.0.pressed() != before {
            cx.redraw();
        }
        match reply {
            Some(reply) if reply.accepts() => Action::Exit,
            Some(_) => Action::Pop,
            None => Action::None,
        }
    }
}

/// The questions as a screen on its side has them, for `screens/fit_tests.rs`.
#[cfg(test)]
pub(super) fn wide_fills(
    t: &crate::ui::theme::Theme,
    screen: crate::geom::Rect,
    hand: crate::store::Hand,
) -> Vec<crate::ui::fit::Fills> {
    let (l10n, side) = (L10n::english(), Side::of_hand(hand));
    let exit = |ssh| ExitPrompt::new(ssh, Some(side), l10n).question;
    let mut asked = [exit(false), exit(true), UsbPrompt::new(l10n).0.on_side(side)];
    asked.iter_mut().map(|question| crate::ui::fit::drawn("Question", t, screen, |cx| question.draw(cx))).collect()
}

/// The exit and USB questions, for `screens/fit_tests.rs`.
#[cfg(test)]
pub(super) fn fit_samples(
    t: &crate::ui::theme::Theme,
    screen: crate::geom::Rect,
    side: Side,
    text: &mut crate::gfx::TextRenderer,
    l10n: L10n,
) -> Vec<crate::ui::fit::Parts> {
    let mut questions = vec![
        ("ExitPrompt", ExitPrompt::new(false, None, l10n).question),
        ("ExitPrompt SSH", ExitPrompt::new(true, None, l10n).question),
    ];
    let devices = [("UsbPrompt", "Kindle"), ("UsbPrompt Tolino", "Tolino")];
    questions.extend(devices.map(|(name, device)| (name, UsbPrompt::on(device, l10n).0)));
    questions.into_iter().flat_map(|(name, q)| q.fit_parts(name, t, screen, side, text, l10n)).collect()
}
