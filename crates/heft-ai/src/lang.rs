//! The interface language for the model: every message sent to the engine
//! starts with a note naming it, so answers and the texts Heft shows (flags,
//! summary, tips, status) come in that language from the first word, and a
//! language switch takes effect at the next message. The note is cut off
//! again wherever the message is shown.

const MARK: &str = "(Heft: interface language ";
const END: &str = ")\n\n";
/// A short reminder after the message: the last words the model reads before its first remark.
const TAIL: &str = "\n\n(Heft: reply in ";

/// `prompt` with the language note for the model, and the scan open in Heft: a conversation goes on
/// when the person opens another folder.
pub fn mark(prompt: &str, root: Option<&std::path::Path>) -> String {
    let l = heft_i18n::lang();
    let name = l.english;
    let scan = root.map_or(String::new(), |r| format!(" The scan open in Heft now, which the tools read, is of {}.", r.to_string_lossy().replace(char::is_control, " ")));
    format!(
        "{MARK}{name}, code {code}. Write your answer and every text shown in Heft (flag title, reason and \
         consequence, summary lines, tips, highlight labels, status) in {name}, from the first word, short \
         remarks before tool calls too, whatever language this message is in. Paths, folder, file and program \
         names stay as they are.{scan}{END}{prompt}{TAIL}{name} ({own}).)",
        code = l.code,
        own = l.name
    )
}

/// A message as the person wrote it.
pub fn strip(text: &str) -> &str {
    match text.strip_prefix(MARK).and_then(|r| r.split_once(END)) {
        Some((_, prompt)) => prompt.rfind(TAIL).map_or(prompt, |i| &prompt[..i]),
        None => text,
    }
}
