use bible_rs::CHAPTERS;
#[test]
fn mark_does_not_reapply_the_death_he_recounts() {
    let at = |b, n| {
        CHAPTERS
            .iter()
            .find(|c| c.book == b && c.number == n)
            .unwrap()
            .execute()
            .world
    };
    assert_eq!(
        at("Mark", 15).person("Jesus"),
        at("Matthew", 28).person("Jesus")
    );
    let w = at("Mark", 16);
    assert!(w.mark.crucifixion_recount && w.mark.tomb_announcement);
    assert_eq!(w.mark.feeding_baskets_reported, Some(7));
}
