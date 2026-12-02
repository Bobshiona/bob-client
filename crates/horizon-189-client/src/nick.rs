//! Nick Hider: your own username, wherever this client shows it in text
//! (chat, the tab list, the sidebar), reads as another name. Only what is
//! drawn changes; what is sent and received stays as it was.

/// What Nick Hider shows in place of your name.
pub const ALIAS: &str = "You";

/// Whether `c` can be part of a Minecraft username.
fn name_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// `text` with every whole-word `own` replaced by `alias`, and `tags` (one
/// per character; empty for untagged text) kept in step: the alias takes
/// the tag of the name's first character. A `§` code just before the name
/// counts as a word boundary, so coloured names are found too.
pub fn hide(text: &str, tags: &[u16], own: &str, alias: &str) -> (String, Vec<u16>) {
    let chars: Vec<char> = text.chars().collect();
    let name: Vec<char> = own.chars().collect();
    let tagged = tags.len() == chars.len() && !tags.is_empty();
    let (mut out, mut kept) = (String::with_capacity(text.len()), Vec::new());
    if name.is_empty() {
        return (text.to_owned(), tags.to_vec());
    }
    let mut i = 0;
    while i < chars.len() {
        let end = i + name.len();
        let before_ok = i == 0 || !name_char(chars[i - 1]) || (i >= 2 && chars[i - 2] == '\u{a7}');
        let matches = end <= chars.len()
            && chars[i..end] == name[..]
            && before_ok
            && chars.get(end).is_none_or(|&c| !name_char(c));
        if matches {
            out.push_str(alias);
            if tagged {
                kept.extend(std::iter::repeat_n(tags[i], alias.chars().count()));
            }
            i = end;
        } else {
            out.push(chars[i]);
            if tagged {
                kept.push(tags[i]);
            }
            i += 1;
        }
    }
    (out, kept)
}

/// `text` without tags, for the tab list and the sidebar.
pub fn hide_plain(text: &str, own: &str, alias: &str) -> String {
    hide(text, &[], own, alias).0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whole_names_are_hidden_with_tags_kept_in_step() {
        assert_eq!(
            hide_plain("<Bob> Bobby, Bob_2 and Bob!", "Bob", "You"),
            "<You> Bobby, Bob_2 and You!"
        );
        // A colour code right before the name is a boundary.
        assert_eq!(
            hide_plain("\u{a7}aBob\u{a7}r joined", "Bob", "You"),
            "\u{a7}aYou\u{a7}r joined"
        );
        let (text, tags) = hide("hi Bob x", &[0, 0, 0, 2, 2, 2, 0, 0], "Bob", "Me");
        assert_eq!(text, "hi Me x");
        assert_eq!(tags, [0, 0, 0, 2, 2, 0, 0]);
        assert_eq!(hide_plain("nobody here", "", "You"), "nobody here");
    }
}
