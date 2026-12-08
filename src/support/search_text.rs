//! Text reduced to what people type when searching: "Đorđe Petrović", "Djordje Petrovic" and "Ђорђе Петровић" all
//! become "dorde petrovic", and "065/123-456" becomes "065123456". The stored text and the search term go through the
//! same steps, so they match whichever script and spelling either was typed in.

/// The parts joined with spaces, skipping empty ones. As PHP's `array_filter` did, a part that's just "0" counts as
/// empty too.
pub fn normalize<'a>(parts: impl IntoIterator<Item = Option<&'a str>>) -> String {
    let joined = parts
        .into_iter()
        .flatten()
        .filter(|part| !part.is_empty() && *part != "0")
        .collect::<Vec<_>>()
        .join(" ");

    let mut latin = String::with_capacity(joined.len());
    for char in joined.to_lowercase().chars() {
        match serbian(char) {
            Some(letters) => latin.push_str(letters),
            // symbols, which PHP's Str::ascii mostly dropped where deunicode spells them out ("™" as "tm")
            None if !char.is_ascii() && !char.is_alphanumeric() && !char.is_whitespace() => {}
            None => latin.push(char),
        }
    }
    // "dj" is how đ is typed without diacritics
    let ascii = deunicode::deunicode_with_tofu(&latin, "").replace("dj", "d");
    let kept: String = ascii
        .chars()
        .filter(|&char| char.is_ascii_lowercase() || char.is_ascii_digit() || is_space(char))
        .collect();

    kept.split(is_space)
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Normalized without spaces, for codes people type in different ways: "1.2.3.4567", "1 2 3 4567" and "1234567" are
/// the same part number.
pub fn compact(value: Option<&str>) -> String {
    normalize([value]).replace(' ', "")
}

pub fn words(term: Option<&str>) -> Vec<String> {
    let normalized = normalize([term]);

    if normalized.is_empty() {
        return Vec::new();
    }

    normalized.split(' ').map(str::to_owned).collect()
}

/// Whitespace as PHP's `Str::ascii` left it: it dropped the other control characters.
fn is_space(char: char) -> bool {
    matches!(char, ' ' | '\t' | '\n' | '\r')
}

fn serbian(char: char) -> Option<&'static str> {
    Some(match char {
        'а' => "a",
        'б' => "b",
        'в' => "v",
        'г' => "g",
        'д' | 'ђ' | 'đ' => "d",
        'е' => "e",
        'ж' | 'з' | 'ž' => "z",
        'и' => "i",
        'ј' => "j",
        'к' => "k",
        'л' => "l",
        'љ' => "lj",
        'м' => "m",
        'н' => "n",
        'њ' => "nj",
        'о' => "o",
        'п' => "p",
        'р' => "r",
        'с' | 'ш' | 'š' => "s",
        'т' => "t",
        'ћ' | 'ц' | 'ч' | 'č' | 'ć' => "c",
        'у' => "u",
        'ф' => "f",
        'х' => "h",
        'џ' => "dz",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn makes_names_match_whatever_script_and_spelling_they_were_typed_in() {
        for typed in [
            "Ђорђе Петровић",
            "Đorđe Petrović",
            "Djordje Petrovic",
            "DJORDJE  PETROVIĆ",
            "Dorde Petrovic",
        ] {
            assert_eq!(normalize([Some(typed)]), "dorde petrovic", "{typed}");
        }
    }

    #[test]
    fn keeps_the_serbian_digraphs() {
        assert_eq!(normalize([Some("Љубиша Њего Џаковић")]), "ljubisa njego dzakovic");
        assert_eq!(normalize([Some("Ljubiša Njego Džaković")]), "ljubisa njego dzakovic");
    }

    #[test]
    fn drops_punctuation_so_phone_numbers_match_however_they_were_written() {
        assert_eq!(normalize([Some("065/123-456")]), "065123456");
        assert_eq!(normalize([Some("+387 65 123 456")]), "387 65 123 456");
    }

    #[test]
    fn joins_parts_and_skips_empty_ones() {
        assert_eq!(
            normalize([Some("Bosch"), None, Some("GSB 13 RE"), Some("")]),
            "bosch gsb 13 re"
        );
    }

    #[test]
    fn compacts_codes_so_dots_dashes_and_spaces_dont_matter() {
        for typed in ["1.2.3.4567", "1 2 3 4567", "1234567", "1-2-3-4567"] {
            assert_eq!(compact(Some(typed)), "1234567", "{typed}");
        }
    }

    /// What the PHP version's SearchText::normalize gave for each (dd0b4df), for the characters PHP's Str::ascii
    /// transliterated and the Rust version leaves to deunicode. Rare ones still differ, as Str::ascii followed tables
    /// of its own: Roman numerals, fractions, "ℓ", "µ", full-width letters and a zero-width space (ideas/012).
    #[test]
    fn transliterates_as_the_php_version_did() {
        let cases = [
            ("Müller Straße", "muller strasse"),
            ("ÆØÅ æøå", "aeoa aeoa"),
            ("Ñandú", "nandu"),
            ("Привет мир", "privet mir"),
            ("0", ""),
            ("Џ dj Dj", "dz d d"),
            ("Tab\there", "tab here"),
            ("a\x0Bb", "ab"),
            ("a\x0Cb", "ab"),
            ("a\rb", "a b"),
            ("a\nb", "a b"),
            ("a\x00b", "ab"),
            ("a\x1Fb", "ab"),
            ("a\u{A0}b", "a b"),
            ("a\u{2003}b", "a b"),
            ("ŒŸ", "oey"),
            ("ﬁ", "fi"),
            ("№5", "5"),
            ("€10", "10"),
            ("ß", "ss"),
            ("Я", "ia"),
            ("Ы", "y"),
            ("ÖL", "ol"),
            ("a©b", "ab"),
            ("a™b", "ab"),
            ("a°b", "ab"),
            ("a–b", "ab"),
            ("a“x”b", "axb"),
            ("a€b", "ab"),
            ("a×b", "ab"),
            ("a✓b", "ab"),
            ("a¹b", "a1b"),
            ("a٣b", "a3b"),
            ("aªb", "aab"),
            ("aΩb", "aob"),
        ];

        let different: Vec<_> = cases
            .into_iter()
            .filter_map(|(typed, php)| {
                let rust = normalize([Some(typed)]);
                (rust != php).then(|| format!("{typed:?}: {rust:?}, PHP {php:?}"))
            })
            .collect();

        assert!(different.is_empty(), "{different:#?}");
    }

    #[test]
    fn splits_a_search_term_into_words() {
        assert_eq!(words(Some("  Угаона   Bušilica ")), ["ugaona", "busilica"]);
        assert!(words(Some(" - ")).is_empty());
    }
}
