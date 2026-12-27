//! Local query editing and suggestion ranking. No platform or catalog dependencies.

/// Translate platform events to these keys; ignore unrelated events.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Ascii(char),
    Digit(u8),
    Space,
    Backspace,
    Ok,
}

pub const MAX_HINTS: usize = 6;
pub const MAX_QUERY: usize = 80;

/// One change to the query.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edit {
    Push(char),
    Backspace,
}

/// The query edit a hardware-keyboard / remote digit key stands for.
pub fn edit_for(key: Key) -> Option<Edit> {
    match key {
        Key::Ascii(ch) if ch.is_ascii_alphanumeric() || "'-:.&,!? ".contains(ch) => {
            Some(Edit::Push(ch))
        }
        Key::Digit(digit) if digit <= 9 => Some(Edit::Push((b'0' + digit) as char)),
        Key::Space => Some(Edit::Push(' ')),
        Key::Backspace => Some(Edit::Backspace),
        _ => None,
    }
}

/// Apply `edit`; true when the query changed.
pub fn apply(query: &mut String, edit: Edit) -> bool {
    match edit {
        Edit::Push(ch) => {
            if query.chars().count() >= MAX_QUERY
                || (ch == ' ' && (query.is_empty() || query.ends_with(' ')))
            {
                return false;
            }
            query.push(ch);
            true
        }
        Edit::Backspace => query.pop().is_some(),
    }
}

/// Lowercase and drop the accents common precomposed Latin letters carry (not full Unicode normalization).
pub fn fold(text: &str) -> String {
    text.chars()
        .flat_map(char::to_lowercase)
        .map(|ch| match ch {
            'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' => 'a',
            'ç' => 'c',
            'è' | 'é' | 'ê' | 'ë' => 'e',
            'ì' | 'í' | 'î' | 'ï' => 'i',
            'ñ' => 'n',
            'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' => 'o',
            'ù' | 'ú' | 'û' | 'ü' => 'u',
            'ý' | 'ÿ' => 'y',
            other => other,
        })
        .collect()
}

/// Every title name worth suggesting, in the order given (most relevant
/// source first), without duplicates. Supply (display name, optional original name).
pub fn pool<'a>(titles: impl IntoIterator<Item = (&'a str, Option<&'a str>)>) -> Vec<String> {
    let mut seen = std::collections::HashSet::new();
    let mut names = Vec::new();
    for (display, original) in titles {
        for name in [Some(display), original].into_iter().flatten() {
            let name = name.trim();
            if !name.is_empty() && seen.insert(fold(name)) {
                names.push(name.to_owned());
            }
        }
    }
    names
}

/// Up to `MAX_HINTS` names for `query`: title prefix, then word prefix, then
/// anywhere. Pool order breaks ties; the query itself is never offered back.
pub fn suggestions(query: &str, pool: &[String]) -> Vec<String> {
    let needle = fold(query.trim());
    if needle.is_empty() {
        return Vec::new();
    }
    let mut ranked: Vec<(u8, usize)> = pool
        .iter()
        .enumerate()
        .filter_map(|(index, name)| {
            let hay = fold(name);
            if hay == needle {
                return None;
            }
            let rank = if hay.starts_with(&needle) {
                0
            } else if hay
                .split(|c: char| !c.is_alphanumeric())
                .any(|word| !word.is_empty() && word.starts_with(&needle))
            {
                1
            } else if hay.contains(&needle) {
                2
            } else {
                return None;
            };
            Some((rank, index))
        })
        .collect();
    ranked.sort();
    ranked
        .into_iter()
        .take(MAX_HINTS)
        .map(|(_, index)| pool[index].clone())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn prefix_beats_word_start_beats_substring_and_pool_order_breaks_ties() {
        let pool = names(&[
            "De Nacht Manager",
            "Nachtwacht",
            "Midnacht",
            "Nacht",
            "Nachtdienst",
        ]);
        assert_eq!(
            suggestions("nacht", &pool),
            ["Nachtwacht", "Nachtdienst", "De Nacht Manager", "Midnacht"]
        );
    }

    #[test]
    fn accents_and_case_do_not_matter() {
        let pool = names(&["Amélie", "Ça commence aujourd'hui"]);
        assert_eq!(suggestions("AMEL", &pool), ["Amélie"]);
        assert_eq!(suggestions("ca c", &pool), ["Ça commence aujourd'hui"]);
    }

    #[test]
    fn empty_query_exact_match_and_no_match_offer_nothing_and_the_list_is_capped() {
        let pool = names(&["Heat", "Heat 2"]);
        assert!(suggestions("  ", &pool).is_empty());
        assert_eq!(suggestions("heat", &pool), ["Heat 2"]);
        assert!(suggestions("zzz", &pool).is_empty());
        let many: Vec<String> = (0..20).map(|n| format!("Film {n}")).collect();
        assert_eq!(suggestions("film", &many).len(), MAX_HINTS);
    }

    #[test]
    fn pool_takes_display_and_original_titles_once_each() {
        let a = ("Het Gebouw", Some("The Building"));
        let b = ("the building", None);
        let blank = ("", None);
        assert_eq!(pool([a, b, blank]), ["Het Gebouw", "The Building"]);
    }

    #[test]
    fn unicode_limit_counts_scalars_and_rejects_invalid_digits() {
        assert_eq!(edit_for(Key::Digit(10)), None);
        let mut query = "é".repeat(MAX_QUERY - 1);
        assert!(apply(&mut query, Edit::Push('界')));
        assert!(!apply(&mut query, Edit::Push('a')));
        assert!(apply(&mut query, Edit::Backspace));
        assert_eq!(query, "é".repeat(MAX_QUERY - 1));
    }

    #[test]
    fn keyboard_keys_edit_the_query() {
        assert_eq!(edit_for(Key::Ascii('a')), Some(Edit::Push('a')));
        assert_eq!(edit_for(Key::Digit(7)), Some(Edit::Push('7')));
        assert_eq!(edit_for(Key::Space), Some(Edit::Push(' ')));
        assert_eq!(edit_for(Key::Backspace), Some(Edit::Backspace));
        assert_eq!(edit_for(Key::Ascii('<')), None);
        assert_eq!(edit_for(Key::Ok), None);
        let mut query = String::new();
        assert!(!apply(&mut query, Edit::Push(' ')), "no leading space");
        assert!(apply(&mut query, Edit::Push('a')));
        assert!(apply(&mut query, Edit::Push(' ')));
        assert!(!apply(&mut query, Edit::Push(' ')), "no double space");
        assert!(apply(&mut query, Edit::Backspace));
        assert_eq!(query, "a");
        assert!(apply(&mut query, Edit::Backspace));
        assert!(!apply(&mut query, Edit::Backspace));
        let mut long = "x".repeat(MAX_QUERY);
        assert!(!apply(&mut long, Edit::Push('y')));
    }
}
