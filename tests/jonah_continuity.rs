use bible_rs::CHAPTERS;
#[test]
fn jonahs_warning_does_not_destroy_the_city_and_the_response_changes_the_outcome() {
    let at = |n| {
        CHAPTERS
            .iter()
            .find(|c| c.book == "Jonah" && c.number == n)
            .unwrap()
            .execute()
            .world
    };
    assert!(!at(1).jonah.released_to_dry_land);
    let w = at(4);
    assert!(w.jonah.released_to_dry_land && w.jonah.nineveh_spared_in_this_account);
    assert!(!w.destroyed_places.contains("Nineveh"));
}
