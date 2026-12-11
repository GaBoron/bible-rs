use bible_rs::CHAPTERS;
#[test]
fn the_poetic_book_preserves_the_inherited_world() {
    let at = |book, n| {
        CHAPTERS
            .iter()
            .find(|c| c.book == book && c.number == n)
            .unwrap()
            .execute()
    };
    let before = at("Proverbs", 31);
    assert_eq!(at("Ecclesiastes", 1).world, before.world);
    assert_eq!(at("Ecclesiastes", 12).world, before.world);
}
