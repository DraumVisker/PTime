use super::language::Numerals;

const PERSIAN_DIGITS: [char; 10] = ['۰', '۱', '۲', '۳', '۴', '۵', '۶', '۷', '۸', '۹'];

pub fn to_persian_digits(text: &str) -> String {
    text.chars()
        .map(|character| {
            if character.is_ascii_digit() {
                PERSIAN_DIGITS[(character as u8 - b'0') as usize]
            } else {
                character
            }
        })
        .collect()
}

pub fn to_latin_digits(text: &str) -> String {
    text.chars()
        .map(|character| match character {
            '۰' | '٠' => '0',
            '۱' | '١' => '1',
            '۲' | '٢' => '2',
            '۳' | '٣' => '3',
            '۴' | '٤' => '4',
            '۵' | '٥' => '5',
            '۶' | '٦' => '6',
            '۷' | '٧' => '7',
            '۸' | '٨' => '8',
            '۹' | '٩' => '9',
            _ => character,
        })
        .collect()
}

pub fn format_number(value: impl ToString, numerals: Numerals) -> String {
    let text = value.to_string();

    match numerals {
        Numerals::Latin => to_latin_digits(&text),
        Numerals::Persian => to_persian_digits(&text),
    }
}
