use bible_rs::CHAPTERS;
#[test]
fn the_canon_ends_in_a_vision_without_changing_historical_places() {
    let book = |book, n| {
        CHAPTERS
            .iter()
            .find(|c| c.book == book && c.number == n)
            .unwrap()
            .execute()
            .world
    };
    let old = book("Jude", 1);
    let new = book("Revelation", 22);
    assert_eq!(CHAPTERS.len(), 1189);
    assert_eq!(new.buildings, old.buildings);
    assert_eq!(new.destroyed_places, old.destroyed_places);
    assert!(new.revelation.holy_city_seen && new.revelation.final_invitation);
    assert_eq!(new.revelation.addressed_assemblies.len(), 7);
}

#[test]
fn every_new_testament_verse_belongs_to_exactly_one_literary_unit() {
    let nt = CHAPTERS.iter().skip_while(|c| c.book != "Matthew");
    assert_eq!(nt.clone().count(), 260);
    for chapter in nt {
        let execution = chapter.execute();
        let mut next = 1;
        for span in execution.trace.passages() {
            assert_eq!(span.first_verse, next, "{chapter}");
            assert!(span.last_verse >= span.first_verse, "{chapter}");
            next = span.last_verse + 1;
        }
        assert_eq!(next, chapter.verses + 1, "{chapter}");
    }
}
