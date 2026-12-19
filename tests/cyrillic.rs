//! The text of the Russian releases: read and written in Windows-1251, and not read as
//! the Western releases' Windows-1252 (which showed the letters as Latin gibberish).
use kse_core::formats::gff::{Gff, LocString, Struct, Value};
use kse_core::text::{self, CodePage};

/// A file with a name in it, as the games keep it.
fn file_with_name(name: &str) -> Vec<u8> {
    let mut root = Struct::new(u32::MAX);
    root.set(
        "FirstName",
        Value::LocString(LocString { strref: u32::MAX, strings: vec![(0, text::encode(name))] }),
    );
    Gff { file_type: *b"UTC ", root }.write()
}

#[test]
fn a_russian_name_written_to_a_file_is_read_back_unchanged() {
    text::set_code_page(CodePage::Russian);
    let name = "Дарт Вейдер";
    let bytes = file_with_name(name);
    let back = Gff::read(&bytes).unwrap();
    let Some(Value::LocString(l)) = back.root.get("FirstName") else { panic!("the name is not there") };
    assert_eq!(text::decode(&l.strings[0].1), name);
    // the bytes are the ones the game writes: Windows-1251, not UTF-8
    assert_eq!(l.strings[0].1[0], 0xC4);
    assert!(!l.strings[0].1.windows(2).any(|w| w[0] == 0xD0 && w[1] < 0x80));
}

#[test]
fn the_same_bytes_read_as_the_western_page_are_the_gibberish_the_editor_showed() {
    text::set_code_page(CodePage::Russian);
    let bytes = file_with_name("Дарт Вейдер");
    let back = Gff::read(&bytes).unwrap();
    let Some(Value::LocString(l)) = back.root.get("FirstName") else { panic!("the name is not there") };
    // read as Windows-1252 the same bytes are Latin letters, not Cyrillic ones
    let western = text::decode_with(&l.strings[0].1, CodePage::Western);
    assert!(western.chars().all(|c| !('\u{0400}'..='\u{04FF}').contains(&c)));
    assert_ne!(western, "Дарт Вейдер");
}

#[test]
fn a_name_in_the_western_page_is_written_as_before() {
    text::set_code_page(CodePage::Western);
    let bytes = file_with_name("Revan");
    let back = Gff::read(&bytes).unwrap();
    let Some(Value::LocString(l)) = back.root.get("FirstName") else { panic!("the name is not there") };
    assert_eq!(text::decode(&l.strings[0].1), "Revan");
    // a letter the Western page cannot hold is a question mark, as the game would draw it
    assert_eq!(text::encode("Ж"), vec![b'?']);
}

#[test]
fn the_code_page_of_a_save_is_told_from_its_own_names() {
    let russian = text::encode_with("Иван Петров", CodePage::Russian);
    assert_eq!(text::detect(&[&russian]), Some(CodePage::Russian));
    let western = text::encode_with("Ivan Petrov", CodePage::Western);
    assert_eq!(text::detect(&[&western]), Some(CodePage::Western));
}
