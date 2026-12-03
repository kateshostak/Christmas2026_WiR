//! Day 1: Dear Santa
//!
//! The letters are a mess. Help Pip tidy them up!
//!
//! Each function below has a `todo!()` in it. That's a placeholder that
//! compiles fine but panics ("not yet implemented") when it runs. Replace
//! each `todo!()` with your own code, then run:
//!
//! ```text
//! cargo test -p day-01
//! ```

/// Write a tidy record for the new system: `"name: {name}, town: {town}"`.
pub fn make_record(name: &str, town: &str) -> String {
    return format!("name: {name}, town: {town}");
}

/// Find the town in a sign-off like `"Love, Ada from Tromsø"`.
///
/// - The town is whatever comes after the *last* `" from "`, with spaces trimmed.
/// - If there's no `" from "` at all, return `"Unknown"`.
pub fn extract_town(sign_off: &str) -> String {
    if let Some((_pref, suff)) = sign_off.rsplit_once("from") {
        suff.trim().to_string()
    } else {
        "Unknown".to_string()
    }
}

/// Capitalise one word: first letter uppercase, the rest lowercase.
///
/// `"zOË"` becomes `"Zoë"`. An empty word stays empty.
pub fn capitalise(word: &str) -> String {
    let mut tmp = word.chars();
    match tmp.next() {
        None => String::new(),
        Some(res) => res.to_uppercase().collect::<String>() + &tmp.as_str().to_lowercase(),
    }
}

/// Tidy up a child's name.
///
/// - Remove spaces from the start and end.
/// - Squash runs of spaces between words down to one space.
/// - Use `capitalise` on each word.
///
/// `"  zOË   mAY "` becomes `"Zoë May"`.
///
/// Notice the types: we *borrow* the messy text (`&str`) and hand back a
/// brand new, *owned* `String` that we built ourselves.
pub fn clean_name(raw: &str) -> String {
    let mut res = String::new();
    for word in raw.split_whitespace() {
        res = format!("{res} {}", capitalise(word));
    }
    return res.trim().to_string();
}

/// Find the child's name in a sign-off like `"Love, zoë may from Tromsø"`.
///
/// - Ignore spaces at the start and end of the sign-off.
/// - If it starts with `"Love,"`, skip that part.
/// - The name is everything before the *last* `" from "`, or all of it if
///   there's no `" from "`.
/// - Tidy the name with `clean_name`.
/// - If there's no name left, return `"Unknown"`.
///
/// `"Love, zoë may from Tromsø"` gives `"Zoë May"`.
pub fn extract_name(sign_off: &str) -> String {
    let mut tmp = sign_off.trim();
    tmp = match tmp.strip_prefix("Love,") {
        None => tmp,
        Some(suff) => suff,
    };

    tmp = match tmp.rsplit_once("from") {
        None => tmp,
        Some((suff, _)) => suff,
    };

    let res = clean_name(tmp);
    if res.is_empty() {
        return "Unknown".to_string();
    };

    return res;
}
/// Read a whole letter and pull out who it's from.
///
/// The sign-off is the last line of the letter that isn't blank.
/// Use `extract_name` and `extract_town` on it, then `make_record`.
///
/// A letter ending `"Love, zoë may from Tromsø"` gives
/// `"name: Zoë May, town: Tromsø"`.
pub fn read_letter(letter: &str) -> String {
    match letter.trim().split("\n").last() {
        None => "".to_string(),
        Some(tmp) => make_record(&extract_name(tmp), &extract_town(tmp)),
    }
}
