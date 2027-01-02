# Translating Verso

Thank you for helping translate Verso. This guide explains how to add a new
language or update an existing one. You don't need to know Rust, change any
code or install anything: a translation is one text file, and you can send it
from your browser.

## Where the text lives

Verso's interface text lives in [`crates/verso/locales/`](crates/verso/locales),
one file per language, in the [Fluent](https://projectfluent.org/) format.
`en.ftl` is English, `uk.ftl` is Ukrainian, `de.ftl` is German, `pl.ftl` is
Polish, `ca.ftl` is Catalan, `pt-BR.ftl` is Brazilian Portuguese, `pt-PT.ftl` is
European Portuguese, `bg.ftl` is Bulgarian, `es.ftl` is Spanish, `fr.ftl` is
French and `tr.ftl` is Turkish. English is the source: every other file
translates the messages in `en.ftl`.

Each line such as `action-save = Save` is one message. The part before the `=`
is the message ID, which Verso uses to find the text. The part after it is the
text you translate. Lines starting with `#` are comments. Some explain where
a message appears or what it means; you don't need to translate them.
Messages whose ID starts with `web-` are the Wi-Fi transfer web page, which
opens in a browser rather than on the Kindle.

Any text editor works, as long as it saves the file as UTF-8. GitHub's own
editor works too, in your browser. For a large translation, we recommend
[VS Code](https://code.visualstudio.com). Optionally install
[Fluent extension](https://marketplace.visualstudio.com/items?itemName=macabeus.vscode-fluent)
(`macabeus.vscode-fluent`). It colors the syntax and marks mistakes as you
type.

## Adding a language

1. Copy `en.ftl` to `<code>.ftl` in the same folder. `<code>` is the
   language's code, such as `it.ftl` for Italian or `pt-BR.ftl` for Brazilian
   Portuguese. Verso picks up the new file when it is built.
2. Set `locale-name` to the language's name in that language, such as
   `Italiano`. This is the name shown in the language setting.
3. Set `decimal-separator` to the character between the whole and the
   fractional part of a number. It is `,` in Italian, so 6.1 MB shows as
   6,1 MB.
4. Translate the text after each `=`. Keep the message IDs exactly as they
   are. The rules below say what to do with everything between `{` and `}`.

You don't have to translate everything at once. Any message missing from your
file shows in English, so a partial translation is fine to send.

## Rules for a good translation

- **Read the comment above a message.** It says where the text stands, whether
  it is a command or a name, and how much room there is. A comment with "here
  and below" or "here and to `some-id`" is about the messages after it too. A
  comment in quotes shows what a finished text looks like.
- **Write a sentence of your own.** Say it the way your language says it, in the
  order it needs. You can move `{ $title }` and other variables anywhere in the
  sentence, but keep each one exactly as it is.
- **The app's name is never typed.** Where a text needs it, write
  `{ -app-name }`. The name is set in one place for every language, and it will
  change. Leave it out wherever the sentence works without it, as the English
  text does. A check fails if the name is written in a text. Names of files and
  folders, such as `verso/sleep`, stay as they are.
- **What a variable holds is never bent to fit.** A language's name, a time or
  "3 books" arrives in its plain form. That is why many texts have it after a
  colon: `Last checked: { $checked }.` Keep the colon, unless your sentence is
  right with every value in its plain form.
- **`{ $device }` is "Kindle" or "Kobo".** Don't add an ending to it. If your
  language needs one, put a word such as "device" in front of it.
- **Use the plural forms of your language** for text that depends on a number.
  Write the whole text once for each category your language has (`one`, `few`,
  `many`, `other`, …), even where English has the same text twice. Keep the `*`
  in front of the default category:

  ```
  browse-count-books =
      { $count ->
          [one] { $count } libro
         *[other] { $count } libri
      }
  ```

  The [Fluent syntax guide](https://projectfluent.org/fluent/guide/) explains
  selectors and the rest of the format.
- **One English word can be several messages.** "Off", "Finished" and "Never"
  each have a message for every place they stand in, because your language may
  need another word or ending there. The comment says what the word describes.
- **Lists are joined for you.** Their parts are messages of their own, joined by
  `list-comma` and `library-list-and`. Start the parts with a small letter if
  English does: the first letter of the whole list is made large.
- **Messages with `-kw-` in their ID** are words that Settings can be searched
  with, separated by commas. Write the words people in your language would type.
  They don't have to match the English ones, and there can be more or fewer.
- **Mind the room.** Kindle screens are small, and buttons, tiles, menu rows and
  titles have little to spare. Up to a third longer than English usually fits.
  If a text doesn't, find a shorter way to say it instead of an abbreviation.

## Updating a translation

English text changes as Verso grows, so translations fall behind over time.
When updating a file, compare it with the current `en.ftl`:

- **New messages** are in `en.ftl` but not in your file. Add and translate them.
- **Changed messages** get a new ID when their meaning changes. The old ID
  disappears from `en.ftl`, and the new one shows up as a new message.
- **Removed messages** are gone from `en.ftl`. Delete them from your file too,
  because the pull request checks fail on IDs that English no longer has.

## Sending it

Open a pull request on [GitHub](https://github.com/yurasmetanka/Verso)
with your `.ftl` file. You can do it all on the GitHub website. To add a
language, open `crates/verso/locales/` and use **Add file**. To update one,
open its file and click the pencil icon. GitHub then copies the repository to
your account and opens the pull request for you.

When you open the pull request, automatic checks test your file. They check
that it is valid Fluent and that it uses only the message IDs and variables
that English has. They also lay out every screen (the Welcome screen, settings
rows, buttons, prompts) in your language, on every supported Kindle screen
size. If a translation is too long to fit, the checks name it. Shorten that
text, but don't abbreviate it so much that readers can't recognize it. If you
contribute for the first time, the checks start after a maintainer approves
them.

If you're not sure about a phrase, say so in the pull request.

Before merging, a maintainer reviews the file. The review adds the messages
that English gained since your copy, fixes plural forms and terms, and
shortens text that doesn't fit. Corrections after that are welcome as an
issue or a pull request.

## Writing the English text

These rules are for changes to `en.ftl`. They keep the text easy to translate.

- Every sentence is one whole message. Never put one together from pieces in the
  code, and never insert a word that would need another ending. If a text says
  "this" or "that" depending on something, it is two messages.
- A time, a counted thing, a list or a language's name goes after a colon.
- A text with a number has plural forms, also where English doesn't need them.
  Pass the number to the message as a number, not as text.
- One message for each place. Don't reuse a short word somewhere else because
  the English is the same.
- A label is complete by itself. It doesn't go on in the control beside it, and
  a number stands with its unit.
- Leave the app's name out if the sentence works without it. Otherwise it is
  `{ -app-name }`; code uses `i18n::APP_NAME`.
- A comment says where a short or unclear text stands, whether it is a command
  or a name, and how much room it has.
- A message that means something else, or takes other variables, gets a new ID.
  Delete the old one from every language's file.
