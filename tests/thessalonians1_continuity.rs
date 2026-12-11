use bible_rs::CHAPTERS;
#[test]
fn reading_the_letter_does_not_execute_its_instructions() {
    let at = |book, n| {
        CHAPTERS
            .iter()
            .find(|c| c.book == book && c.number == n)
            .unwrap()
            .execute()
            .world
    };
    assert_eq!(at("1 Thessalonians", 5), at("Colossians", 4));
}
