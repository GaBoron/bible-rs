use bible_rs::CHAPTERS;
#[test]
fn joshua_the_priest_is_not_joshua_son_of_nun() {
    let w = CHAPTERS
        .iter()
        .find(|c| c.book == "Zechariah" && c.number == 14)
        .unwrap()
        .execute()
        .world;
    assert_eq!(
        w.zechariah.priest_crowned_in_sign,
        Some("Jeshua (son of Jozadak)")
    );
    assert_eq!(w.zechariah.builder_named, Some("Zerubbabel"));
    assert_eq!(w.person("Joshua").unwrap().life, bible_rs::Life::Dead);
}
