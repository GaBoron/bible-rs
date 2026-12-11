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
    let before = at("Ecclesiastes", 12);
    assert_eq!(at("Song of Solomon", 1).world, before.world);
    assert_eq!(at("Song of Solomon", 8).world, before.world);
}
#[test]
fn the_speech_labels_remain_in_the_song_at_their_verse_boundaries() {
    let chapter = CHAPTERS
        .iter()
        .find(|c| c.book == "Song of Solomon" && c.number == 1)
        .unwrap()
        .execute();
    assert!(chapter.trace.entries()[1].line.starts_with("[Beloved]"));
    assert!(chapter.trace.entries()[3].line.contains("[Friends]"));
}
