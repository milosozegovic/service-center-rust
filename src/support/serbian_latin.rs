/// Serbian Cyrillic to Latin, as the SPA's cyrillicToLatin does: Љ, Њ and Џ become two letters, all caps inside an
/// all-caps word ("ЉУБАВ" → "LJUBAV") and capitalized otherwise ("Љубав" → "Ljubav").
pub fn from_cyrillic(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut latin = String::with_capacity(text.len());

    for (i, &char) in chars.iter().enumerate() {
        let Some(letter) = letter(char) else {
            latin.push(char);
            continue;
        };
        let next = chars.get(i + 1).copied();
        let previous = i.checked_sub(1).map(|i| chars[i]);
        let all_caps = is_upper(next) || (!is_letter(next) && is_upper(previous));

        if letter.chars().count() == 2 && is_upper(Some(char)) && all_caps {
            latin.push_str(&letter.to_uppercase());
        } else {
            latin.push_str(letter);
        }
    }

    latin
}

fn letter(char: char) -> Option<&'static str> {
    Some(match char {
        'А' => "A",
        'Б' => "B",
        'В' => "V",
        'Г' => "G",
        'Д' => "D",
        'Ђ' => "Đ",
        'Е' => "E",
        'Ж' => "Ž",
        'З' => "Z",
        'И' => "I",
        'Ј' => "J",
        'К' => "K",
        'Л' => "L",
        'Љ' => "Lj",
        'М' => "M",
        'Н' => "N",
        'Њ' => "Nj",
        'О' => "O",
        'П' => "P",
        'Р' => "R",
        'С' => "S",
        'Т' => "T",
        'Ћ' => "Ć",
        'У' => "U",
        'Ф' => "F",
        'Х' => "H",
        'Ц' => "C",
        'Ч' => "Č",
        'Џ' => "Dž",
        'Ш' => "Š",
        'а' => "a",
        'б' => "b",
        'в' => "v",
        'г' => "g",
        'д' => "d",
        'ђ' => "đ",
        'е' => "e",
        'ж' => "ž",
        'з' => "z",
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
        'с' => "s",
        'т' => "t",
        'ћ' => "ć",
        'у' => "u",
        'ф' => "f",
        'х' => "h",
        'ц' => "c",
        'ч' => "č",
        'џ' => "dž",
        'ш' => "š",
        _ => return None,
    })
}

fn is_upper(char: Option<char>) -> bool {
    char.is_some_and(|char| !char.to_lowercase().eq([char]))
}

fn is_letter(char: Option<char>) -> bool {
    char.is_some_and(|char| !char.to_lowercase().eq(char.to_uppercase()))
}

#[cfg(test)]
mod tests {
    use super::from_cyrillic;

    /// What the PHP version's SerbianLatin::fromCyrillic gave (dd0b4df): every label the seed writes, and the
    /// digraphs in and out of all-caps words.
    #[test]
    fn converts_as_the_php_version_did() {
        let cases = [
            ("Главна локација", "Glavna lokacija"),
            ("ком", "kom"),
            ("м", "m"),
            ("л", "l"),
            ("мл", "ml"),
            ("кг", "kg"),
            ("г", "g"),
            ("ЉУБАВ", "LJUBAV"),
            ("Љубав", "Ljubav"),
            ("ЏЏ", "DŽDŽ"),
            ("НЊ", "NNJ"),
            ("Њ.", "Nj."),
            ("ЉУ", "LJU"),
            ("Љ-Њ", "Lj-Nj"),
            ("ЂОРЂЕ ЏАКОВИЋ", "ĐORĐE DŽAKOVIĆ"),
            ("Đorđe", "Đorđe"),
            ("Бушилица", "Bušilica"),
            ("Бушилица-одвијач", "Bušilica-odvijač"),
            ("Ударна бушилица", "Udarna bušilica"),
            ("Угаона брусилица", "Ugaona brusilica"),
            ("Кружна пила", "Kružna pila"),
            ("Убодна пила", "Ubodna pila"),
            ("Моторна пила", "Motorna pila"),
            ("Апарат за заваривање", "Aparat za zavarivanje"),
            ("Косилица", "Kosilica"),
            ("Тример", "Trimer"),
            ("Остало", "Ostalo"),
            ("Напајање", "Napajanje"),
            ("Мрежно (230 V)", "Mrežno (230 V)"),
            ("Акумулаторско", "Akumulatorsko"),
            ("Бензинско", "Benzinsko"),
            ("Пнеуматско", "Pneumatsko"),
            ("Акумулаторска платформа", "Akumulatorska platforma"),
            ("Снага (W)", "Snaga (W)"),
            ("Датум куповине", "Datum kupovine"),
            ("Гаранција до", "Garancija do"),
            ("Примљено", "Primljeno"),
            ("Дијагностика", "Dijagnostika"),
            ("У поправци", "U popravci"),
            ("Чека одобрење клијента", "Čeka odobrenje klijenta"),
            ("Чека дијелове", "Čeka dijelove"),
            ("Поправљено", "Popravljeno"),
            ("Није поправљиво", "Nije popravljivo"),
            ("Преузето", "Preuzeto"),
            ("Отказано", "Otkazano"),
        ];

        for (cyrillic, latin) in cases {
            assert_eq!(from_cyrillic(cyrillic), latin, "{cyrillic}");
        }
    }
}
