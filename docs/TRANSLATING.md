# Translating Heft

All text of the interface lives in `crates/heft-i18n/locales/<code>.ftl`, one file per language.
`en.ftl` is the source: every key, with comments on what it is (button, tooltip, column), how much room it has
and what goes into each placeholder. `ru.ftl` is a finished translation to compare with.
Files are built into the program; a missing file or key shows English.

## Adding a language

1. Find your code in `crates/heft-i18n/src/langs.rs` (`de`, `pt-BR`, `zh-Hans`…). The list there is fixed;
   its own name and number punctuation (decimal and thousands separators) are already set.
2. Copy `en.ftl` to `<code>.ftl` and translate the values. Keep every key, keep the order, drop the English
   comments or keep them, as you like.
3. Check: `powershell -File tools\check-locales.ps1 <code>` (macOS: `cargo run -q -p heft-i18n --bin check-locales -- <code>`).
   It must print `OK`. It reports missing and extra keys, placeholders that differ from English,
   missing plural forms, empty values and syntax errors, with the line.
4. Look at it: build (`cargo build -p heft` with `CARGO_TARGET_DIR=target\pt`), then
   `powershell -File tools\shots-lang.ps1 <code>`. Six pictures land in `target\pt\lang\<code>\`:
   main window with the findings panel, chat, assistant settings, About and updates, the removal
   dialog, the start screen. Look for cut words, overlaps and English left over.
5. Run Heft in your language without changing the system: `HEFT_LANG=<code>`. People pick it in
   About and updates → Language (the list shows every language that has a file).

## Format (Fluent)

```ftl
# A comment for the translator.
key = Text of the message
```

- **Placeholders**: `{ $name }`. Keep the name, move it where your grammar needs it, never translate it.
  `free-of = { $free } free of { $total }` → `free-of = { $free } frei von { $total }`.
- **Plurals**: a select on the number, with the CLDR forms of your language
  ([table](https://www.unicode.org/cldr/charts/latest/supplemental/language_plural_rules.html)).
  The checker names the forms it expects. One form is the default, marked `*`:
  ```ftl
  ago-days = { $n ->
      [one] { $n } dzień temu
      [few] { $n } dni temu
     *[many] { $n } dni temu
  }
  ```
  English has `one`/`other`, Polish `one`/`few`/`many` (as above; the checker may also ask for `other`), Arabic six forms, Chinese and Japanese only `other`
  (then write it without a select: `map-items = { $n } 个项目`). Exact numbers work too: `[0] nothing`.
- **Special characters**: `{" "}` (or the character itself inside the quotes, as in `en.ftl`) is a non-breaking space (keeps a number with its unit), `{"{"}` a brace.
  A value cannot start with a space, `[`, `*` or `.`.
- **Long text**: continue on the next line, indented.
- Not supported (the checker says so): terms (`-brand`), message references, functions, attributes.

## Numbers, sizes, dates

Separators come from the language list, not from the file. The file sets the order and the words:
`size` ("50.5 GB": value, then unit), `unit-*` (KB, MB…: use the usual local abbreviations: Ko/Mo in French), `percent` (Turkish writes `%{ $value }`), `date` (`$d`, `$m`, `$y` in your usual numeric order),
`seconds`, the `ago-*` lines.

## Tone

- Address the reader politely and plainly, as a helpful person would: in languages with a polite "you"
  (Sie, vous, usted), use it. No officialese, no literal word-for-word translation from English:
  write what a native speaker would say in that place.
- Short. Buttons say the action (`Move to Trash`, `Update`), tooltips one sentence.
- Room: toolbar segments, table columns (about 12 characters), status labels and chips are narrow.
  The comments say where. Check the pictures.
- Sentence case, as in English: only the first word capitalised (unless your language says otherwise).

## Glossary

| English | Meaning in Heft | German, for reference |
|---|---|---|
| scan, to scan | reading a disk or folder to measure what is in it | Scan, scannen |
| treemap, map | the picture of nested rectangles, area = size | Treemap |
| snapshot | the saved result of the last scan, shown at once and refreshed in the background | Schnappschuss |
| on disk (allocated) | space files really take, in clusters; differs from size | Belegt |
| finding / flag | something the assistant marked with a recommendation | Fund / markieren |
| verdict: safe | regenerated or junk, nothing is lost | Sicher |
| verdict: probably safe | small cost: download again, slower first start | Wahrscheinlich sicher |
| verdict: check first (review) | may hold something wanted; the person decides | Erst prüfen |
| verdict: keep | shown only to explain; do not remove | Behalten |
| trash / Recycle Bin | the system's bin (Windows: Recycle Bin, macOS: Trash): use each system's own word; keys ending in `-mac` are the macOS texts | Papierkorb |
| assistant | the AI helper in the panel; not "bot", not "AI agent" | Assistent |
| chat (conversation) | one dialogue with the assistant | Unterhaltung |
| key | the DeepSeek API key | Schlüssel |

## Do not translate

Heft, The9Pro, DeepSeek, GitHub, Explorer/Finder only if your OS calls them otherwise (Windows uses
"Explorador de archivos", "Explorateur de fichiers"…), file and folder names (`node_modules`, `target`, `AppData`,
`Downloads` as a folder), commands (`npm install`, `cargo build`, `powercfg /h off`), file extensions,
addresses (`platform.deepseek.com`), keyboard keys (Enter, Shift, Esc, Ctrl).

## What the assistant writes

The texts in the `detect-*` and `demo-*` groups are what the assistant shows as findings, so they read like
its own words. Its answers, flag titles and summaries are written by the model itself in the interface
language; nothing to translate there.

## Right-to-left languages

Arabic (`ar`), Persian (`fa`), Hebrew (`he`) and Urdu (`ur`) are written right to left. What to know:

- **Direction comes from the first letter.** Heft lays out every text by its first strong letter
  (digits, spaces and punctuation do not count): a value that starts with an Arabic or Hebrew word runs
  from the right, one that starts with a Latin word runs from the left. So begin each value with a word
  of your language. `{ $name } فارغ` starts with a folder name, which is often Latin, and the whole line
  would run left to right; write `المجلد { $name } فارغ` instead. A number first is fine:
  `{ $n } ملفات` runs from the right.
- **No direction marks.** Do not type LRM/RLM (U+200E, U+200F), ALM (U+061C) or embeddings and isolates
  (U+202A–U+202E, U+2066–U+2069). The checker rejects them.
- **Latin, paths and numbers inside your text** keep their own left-to-right order inside the line:
  `C:\Users\…`, `node_modules`, `cargo build`, `50.5`. Punctuation between such a part and your words
  follows your sentence, and brackets are mirrored for you. A percent sign after a number may come out on
  its left (`%50`), as usual in right-to-left text. Check the pictures rather than the file.
- **Numbers** come with Western digits (0–9) and the separators set in `langs.rs`; the order of a number
  and its unit is yours (`size`, `percent`).
- **Plurals:** Arabic has six forms (`zero`, `one`, `two`, `few`, `many`, `other`), Hebrew three (`one`,
  `two`, `other`), Persian and Urdu two (`one`, `other`).
- **Layout.** The window itself stays left to right: toolbar, table, tree and map are not mirrored. Long
  text (the assistant's answers, the descriptions on finding cards, your own messages) is aligned to the
  right. Short labels sit where they are.
- **Pictures with a long answer:** `tools\shots-lang.ps1 ar -Steps "wait:2;view:chat;say:<question>|<answer>;wait:1;shot:chat;quit"`
  shows a made-up exchange in the chat (`\n` for a new line in the answer).

Known limits: in a text box (search, chat) right-to-left text shows right, but the caret and the selection
are placed as if it ran left to right.
