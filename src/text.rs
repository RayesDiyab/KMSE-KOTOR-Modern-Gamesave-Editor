//! The games store text in the code page of their own release: Windows-1252 for the Western
//! releases and Windows-1251 for the Russian ones. Decoded for the screen and encoded back
//! when the player types a name; anything outside the code page becomes '?', as the game
//! would draw it.
//!
//! Which code page a text is in is decided when the game is opened, from the text of its
//! own files, and told to `set_code_page`. Every text of the save on screen is read with
//! it. The game's own files carry their own page: its string table and its tables beside
//! it are read with the page they were made in, so a save and the game beside it may each
//! be in the page they were written in.

use std::cell::Cell;

/// The code page a game's text is in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CodePage {
    /// Windows-1252: the Western releases.
    Western,
    /// Windows-1251: the Russian releases.
    Russian,
}

impl CodePage {
    pub fn name(self) -> &'static str {
        match self {
            CodePage::Western => "Windows-1252",
            CodePage::Russian => "Windows-1251",
        }
    }
}

/// The 32 characters of Windows-1252 above ASCII.
const HIGH_1252: [char; 32] = [
    '\u{20AC}', '\u{81}', '\u{201A}', '\u{0192}', '\u{201E}', '\u{2026}', '\u{2020}', '\u{2021}',
    '\u{02C6}', '\u{2030}', '\u{0160}', '\u{2039}', '\u{0152}', '\u{8D}', '\u{017D}', '\u{8F}',
    '\u{90}', '\u{2018}', '\u{2019}', '\u{201C}', '\u{201D}', '\u{2022}', '\u{2013}', '\u{2014}',
    '\u{02DC}', '\u{2122}', '\u{0161}', '\u{203A}', '\u{0153}', '\u{9D}', '\u{017E}', '\u{0178}',
];

/// The 128 characters of Windows-1251 above ASCII, from the operating system.
const HIGH_1251: [char; 128] = [
    '\u{0402}', '\u{0403}', '\u{201A}', '\u{0453}', '\u{201E}', '\u{2026}', '\u{2020}', '\u{2021}',
    '\u{20AC}', '\u{2030}', '\u{0409}', '\u{2039}', '\u{040A}', '\u{040C}', '\u{040B}', '\u{040F}',
    '\u{0452}', '\u{2018}', '\u{2019}', '\u{201C}', '\u{201D}', '\u{2022}', '\u{2013}', '\u{2014}',
    '\u{0098}', '\u{2122}', '\u{0459}', '\u{203A}', '\u{045A}', '\u{045C}', '\u{045B}', '\u{045F}',
    '\u{00A0}', '\u{040E}', '\u{045E}', '\u{0408}', '\u{00A4}', '\u{0490}', '\u{00A6}', '\u{00A7}',
    '\u{0401}', '\u{00A9}', '\u{0404}', '\u{00AB}', '\u{00AC}', '\u{00AD}', '\u{00AE}', '\u{0407}',
    '\u{00B0}', '\u{00B1}', '\u{0406}', '\u{0456}', '\u{0491}', '\u{00B5}', '\u{00B6}', '\u{00B7}',
    '\u{0451}', '\u{2116}', '\u{0454}', '\u{00BB}', '\u{0458}', '\u{0405}', '\u{0455}', '\u{0457}',
    '\u{0410}', '\u{0411}', '\u{0412}', '\u{0413}', '\u{0414}', '\u{0415}', '\u{0416}', '\u{0417}',
    '\u{0418}', '\u{0419}', '\u{041A}', '\u{041B}', '\u{041C}', '\u{041D}', '\u{041E}', '\u{041F}',
    '\u{0420}', '\u{0421}', '\u{0422}', '\u{0423}', '\u{0424}', '\u{0425}', '\u{0426}', '\u{0427}',
    '\u{0428}', '\u{0429}', '\u{042A}', '\u{042B}', '\u{042C}', '\u{042D}', '\u{042E}', '\u{042F}',
    '\u{0430}', '\u{0431}', '\u{0432}', '\u{0433}', '\u{0434}', '\u{0435}', '\u{0436}', '\u{0437}',
    '\u{0438}', '\u{0439}', '\u{043A}', '\u{043B}', '\u{043C}', '\u{043D}', '\u{043E}', '\u{043F}',
    '\u{0440}', '\u{0441}', '\u{0442}', '\u{0443}', '\u{0444}', '\u{0445}', '\u{0446}', '\u{0447}',
    '\u{0448}', '\u{0449}', '\u{044A}', '\u{044B}', '\u{044C}', '\u{044D}', '\u{044E}', '\u{044F}',
];

thread_local! {
    /// The code page of the text on screen: the save's own text, read with it. The game on
    /// screen has its own page, told to it when it is opened (see `GameData::code_page`).
    static CURRENT: Cell<CodePage> = const { Cell::new(CodePage::Western) };
}

/// The code page the player chose in Settings, when they chose one: it is read by every
/// thread, so the game read in the background is in it too.
static FORCED: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

/// The code page the text on screen is read with: the one the player chose, else the one
/// the game or the save was found to be in.
pub fn code_page() -> CodePage {
    forced().unwrap_or_else(|| CURRENT.with(|c| c.get()))
}

/// The code page the text on screen is read with, set when the game or the save is opened.
pub fn set_code_page(page: CodePage) {
    CURRENT.with(|c| c.set(page));
}

/// The code page the player chose in Settings, when they chose one.
pub fn forced() -> Option<CodePage> {
    match FORCED.load(std::sync::atomic::Ordering::Relaxed) {
        1 => Some(CodePage::Western),
        2 => Some(CodePage::Russian),
        _ => None,
    }
}

/// The code page the player chose in Settings, or None to let the editor tell the games
/// and the saves apart by their own text.
pub fn set_forced(page: Option<CodePage>) {
    let n = match page {
        None => 0,
        Some(CodePage::Western) => 1,
        Some(CodePage::Russian) => 2,
    };
    FORCED.store(n, std::sync::atomic::Ordering::Relaxed);
}

/// The character a byte holds in the code page.
fn char_of(page: CodePage, byte: u8) -> char {
    match page {
        CodePage::Western => match byte {
            0x00..=0x7F => byte as char,
            0x80..=0x9F => HIGH_1252[(byte - 0x80) as usize],
            _ => byte as char,
        },
        CodePage::Russian => match byte {
            0x00..=0x7F => byte as char,
            _ => HIGH_1251[(byte - 0x80) as usize],
        },
    }
}

/// The byte a character holds in the code page, '?' when it holds none.
fn byte_of(page: CodePage, c: char) -> u8 {
    match page {
        CodePage::Western => match c as u32 {
            0..=0x7F | 0xA0..=0xFF => c as u8,
            _ => HIGH_1252.iter().position(|&h| h == c).map(|i| 0x80 + i as u8).unwrap_or(b'?'),
        },
        CodePage::Russian => match c as u32 {
            0..=0x7F => c as u8,
            _ => HIGH_1251.iter().position(|&h| h == c).map(|i| 0x80 + i as u8).unwrap_or(b'?'),
        },
    }
}

/// The text of a string, read in the code page on screen.
pub fn decode(bytes: &[u8]) -> String {
    decode_with(bytes, code_page())
}

/// The text of a string, read in the code page given.
pub fn decode_with(bytes: &[u8], page: CodePage) -> String {
    bytes.iter().take_while(|&&b| b != 0).map(|&b| char_of(page, b)).collect()
}

/// Like `decode`, but keeps going past NUL bytes (whole text files).
pub fn decode_all(bytes: &[u8]) -> String {
    bytes.split(|&b| b == 0).map(|b| decode_with(b, code_page())).collect::<Vec<_>>().join("")
}

/// Like `decode_all`, in the code page given.
pub fn decode_all_with(bytes: &[u8], page: CodePage) -> String {
    bytes.split(|&b| b == 0).map(|b| decode_with(b, page)).collect::<Vec<_>>().join("")
}

/// Without the {...} spans the game keeps in some names and hides on screen
/// ("{06}Vibrosword", "{color 02}Crystal, Green"), and the <...> tokens the game fills in
/// at run time ("<FullName> Kristall").
pub fn strip_codes(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut depth = 0;
    for c in text.chars() {
        match c {
            '{' | '<' => depth += 1,
            '}' | '>' if depth > 0 => depth -= 1,
            _ if depth == 0 => out.push(c),
            _ => {}
        }
    }
    out.trim().to_string()
}

/// The bytes of a text, written in the code page on screen.
pub fn encode(text: &str) -> Vec<u8> {
    encode_with(text, code_page())
}

/// The bytes of a text, written in the code page given.
pub fn encode_with(text: &str, page: CodePage) -> Vec<u8> {
    text.chars().map(|c| byte_of(page, c)).collect()
}

/// Whether the character is a Cyrillic letter.
fn is_cyrillic(c: char) -> bool {
    ('\u{0400}'..='\u{04FF}').contains(&c)
}

/// Whether the character is a letter of any alphabet.
fn is_letter(c: char) -> bool {
    c.is_alphabetic()
}

/// Whether the character is a Latin letter above ASCII: the accented letters of the
/// Western releases, which a Russian text has none of.
fn is_latin_above_ascii(c: char) -> bool {
    ('\u{00C0}'..='\u{00FF}').contains(&c) && c != '\u{00D7}' && c != '\u{00F7}'
        || ('\u{0100}'..='\u{017F}').contains(&c)
}

/// The most common Russian words, in lower case. A text read as Windows-1251 that holds
/// many of them is Russian; the Western releases' text read as Windows-1251 holds none.
const RUSSIAN_WORDS: &[&str] = &[
    "и", "в", "не", "на", "я", "с", "по", "это", "как", "но", "он", "она", "мы", "вы", "за", "то",
    "же", "или", "для", "от", "до", "его", "ее", "её", "если", "уже", "так", "все", "всё", "быть",
    "был", "была", "были", "будет", "они", "их", "им", "к", "у", "о", "из", "об", "со", "во", "ко",
    "ли", "ни", "бы", "что", "этот", "эта", "эти", "который", "которая", "которые", "когда", "только",
    "даже", "здесь", "там", "тут", "один", "одна", "два", "две", "три", "нет", "да", "может", "есть",
    "теперь", "тогда", "почему", "зачем", "какой", "какая", "какие", "кто", "где", "куда", "откуда",
    "очень", "также", "более", "менее", "после", "перед", "между", "над", "под", "без", "через",
    "около", "против", "надо", "стоит", "ваш", "ваша", "моя", "мои", "наш", "наша", "сам", "сама",
    "себе", "себя", "свой", "своя", "чтобы", "потому", "поэтому", "сейчас", "сегодня", "вчера",
    "утром", "вечером", "ночь", "день", "дня", "имя", "мир", "город", "земля", "вода", "огонь",
    "свет", "тьма", "сила", "дух", "путь", "дорога", "дом", "дверь", "замок", "ключ", "карта",
    "книга", "слово", "слова", "голос", "глаз", "рука", "сердце", "клинок", "щит", "тело", "рана",
];

/// How a text reads, in the counts the tell is made of.
#[derive(Default)]
struct Counts {
    /// Cyrillic letters, read as Windows-1251.
    cyrillic: usize,
    /// Latin letters above ASCII: the accented letters of the Western releases, read as
    /// Windows-1252.
    accented: usize,
    /// Latin letters, read as Windows-1252.
    latin: usize,
    /// Words of Cyrillic letters only, read as Windows-1251.
    words: usize,
    /// Of those words, the ones that are Russian words.
    hits: usize,
}

impl Counts {
    fn add(&mut self, other: &Counts) {
        self.cyrillic += other.cyrillic;
        self.accented += other.accented;
        self.latin += other.latin;
        self.words += other.words;
        self.hits += other.hits;
    }
}

/// The counts of one string.
fn counts_of(bytes: &[u8]) -> Counts {
    let mut c = Counts::default();
    let russian = decode_with(bytes, CodePage::Russian);
    let western = decode_with(bytes, CodePage::Western);
    c.cyrillic = russian.chars().filter(|&ch| is_cyrillic(ch)).count();
    c.accented = western.chars().filter(|&ch| is_latin_above_ascii(ch)).count();
    c.latin = western.chars().filter(|&ch| ch.is_ascii_alphabetic()).count();
    for word in russian.split(|ch: char| !is_letter(ch)) {
        if word.is_empty() || !word.chars().all(is_cyrillic) {
            continue;
        }
        c.words += 1;
        if RUSSIAN_WORDS.contains(&word.to_lowercase().as_str()) {
            c.hits += 1;
        }
    }
    c
}

/// The code page a text is in.
///
/// Two tells call a text Russian, and either is enough:
///
/// - Read as Windows-1251, a quarter of its words are Russian words. The Western
///   releases' text read as Windows-1251 gives words that are not Russian words, so it is
///   not mistaken for one. This is the tell for the game's own dialogue, which is prose.
/// - Among the strings that hold letters above ASCII, the Cyrillic letters outnumber the
///   Latin ones, read as Windows-1251. This is the tell for a save, which holds names and
///   little else: the names of a Russian save are Cyrillic, and those of a Western one
///   are Latin with the odd accent.
///
/// A text with too little in it tells nothing, and `None` is returned: the caller keeps
/// the page it has.
pub fn detect(bytes: &[&[u8]]) -> Option<CodePage> {
    let mut all = Counts::default();
    let mut high = Counts::default();
    for b in bytes {
        let c = counts_of(b);
        all.add(&c);
        if b.iter().any(|&byte| byte >= 0x80) {
            high.add(&c);
        }
    }
    if (all.words >= 4 && all.hits * 4 >= all.words) || (high.cyrillic >= 3 && high.cyrillic > high.latin) {
        Some(CodePage::Russian)
    } else if high.accented > 0 || all.latin > high.cyrillic {
        Some(CodePage::Western)
    } else {
        None
    }
}

/// Whether a text is Russian.
pub fn is_russian(bytes: &[&[u8]]) -> bool {
    detect(bytes) == Some(CodePage::Russian)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let s = "Carth Onasi \u{2019}s \u{20AC}5 \u{e9}";
        assert_eq!(decode_with(&encode_with(s, CodePage::Western), CodePage::Western), s);
    }

    #[test]
    fn russian_round_trip() {
        let s = "Дарт Вейдер \u{2019}s 5 \u{20AC}";
        assert_eq!(decode_with(&encode_with(s, CodePage::Russian), CodePage::Russian), s);
    }

    #[test]
    fn russian_letters_are_read() {
        // "Привет" in Windows-1251
        let bytes = [0xCF, 0xF0, 0xE8, 0xE2, 0xE5, 0xF2];
        assert_eq!(decode_with(&bytes, CodePage::Russian), "Привет");
        // the same bytes read as Windows-1252 are Latin gibberish
        assert_ne!(decode_with(&bytes, CodePage::Western), "Привет");
    }

    #[test]
    fn a_character_outside_the_code_page_becomes_a_question_mark() {
        assert_eq!(encode_with("é", CodePage::Russian), vec![b'?']);
        assert_eq!(encode_with("Ж", CodePage::Western), vec![b'?']);
        assert_eq!(encode_with("Ж", CodePage::Russian), vec![0xC6]);
    }

    #[test]
    fn russian_text_is_told_from_western_text() {
        let russian = encode_with("Это дверь в тюрьму. Она закрыта.", CodePage::Russian);
        assert_eq!(detect(&[&russian]), Some(CodePage::Russian));
        let western = encode_with("This is the door to the prison. It is locked.", CodePage::Western);
        assert_eq!(detect(&[&western]), Some(CodePage::Western));
    }

    #[test]
    fn a_western_text_read_as_russian_is_not_russian() {
        // the Western release's own text, in Windows-1252, with its accented letters
        let western = encode_with("Café crédits: 50 \u{e9}asons. Répondez.", CodePage::Western);
        assert_eq!(detect(&[&western]), Some(CodePage::Western));
    }

    #[test]
    fn a_name_alone_tells_a_russian_save_from_a_western_one() {
        // a save holds names and little else: a Russian name is the tell
        let russian = encode_with("Иван", CodePage::Russian);
        assert_eq!(detect(&[&russian]), Some(CodePage::Russian));
        // an accented Western name is not
        let western = encode_with("Ren\u{e9}", CodePage::Western);
        assert_eq!(detect(&[&western]), Some(CodePage::Western));
    }

    #[test]
    fn the_names_of_a_save_are_told_from_the_names_of_another() {
        // a save holds a few names among many Latin ones
        let russian = encode_with("Иван Петров", CodePage::Russian);
        let tags = [b"g_w_lghtsbr01".as_slice(), b"SAVEGAMENAME".as_slice()];
        let mut corpus: Vec<&[u8]> = vec![&russian];
        corpus.extend(tags);
        assert_eq!(detect(&corpus), Some(CodePage::Russian));
        let western = encode_with("Ivan Petrov", CodePage::Western);
        let mut corpus: Vec<&[u8]> = vec![&western];
        corpus.extend(tags);
        assert_eq!(detect(&corpus), Some(CodePage::Western));
    }

    #[test]
    fn a_text_with_nothing_in_it_tells_nothing() {
        assert_eq!(detect(&[]), None);
        // a name the game keeps in Latin letters is the Western page
        assert_eq!(detect(&[b"g_w_lghtsbr01"]), Some(CodePage::Western));
    }
}
