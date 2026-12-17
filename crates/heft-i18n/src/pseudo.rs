//! The pseudo-locale `qps`: English with accents and ~40% longer words, to
//! find clipped buttons and columns without knowing another language.

fn accent(c: char) -> char {
    match c {
        'a' => 'á', 'c' => 'ç', 'e' => 'é', 'i' => 'î', 'n' => 'ñ', 'o' => 'ö', 'u' => 'ü', 'y' => 'ý', 's' => 'š', 'z' => 'ž',
        'A' => 'Å', 'C' => 'Ç', 'E' => 'É', 'I' => 'Î', 'N' => 'Ñ', 'O' => 'Ö', 'U' => 'Û', 'Y' => 'Ý', 'S' => 'Š', 'Z' => 'Ž',
        other => other,
    }
}

/// Accents every letter and repeats two of every five letters of a word.
pub fn stretch(s: &'static str) -> &'static str {
    let mut out = String::with_capacity(s.len() * 2);
    let mut in_word = 0usize;
    for c in s.chars() {
        if c.is_ascii_alphabetic() {
            let a = accent(c);
            out.push(a);
            if in_word % 5 == 1 || in_word % 5 == 3 {
                out.push(accent(c.to_ascii_lowercase()));
            }
            in_word += 1;
        } else {
            in_word = 0;
            out.push(c);
        }
    }
    Box::leak(out.into_boxed_str())
}
