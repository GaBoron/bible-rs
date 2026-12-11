use bible_rs::{CHAPTERS, World};
fn at(n: u16) -> World {
    CHAPTERS
        .iter()
        .find(|c| c.book == "Nehemiah" && c.number == n)
        .unwrap()
        .execute()
        .world
}
#[test]
fn rebuilt_wall_and_public_reading_keep_the_existing_temple_and_ezra() {
    assert!(at(5).nehemiah.wall_elapsed_days.is_none());
    assert_eq!(at(6).nehemiah.wall_elapsed_days, Some(52));
    let done = at(13);
    assert!(done.nehemiah.wall_dedicated && done.nehemiah.ezra_read_publicly);
    assert!(done.nehemiah.register_matches_ezra_total);
    assert_eq!(done.ezra.first_assembly_reported, Some(42_360));
    assert_eq!(
        done.ezra.second_temple,
        bible_rs::ezra_state::SecondTemple::Dedicated
    );
    assert!(!done.destroyed_places.contains("Jerusalem"));
}
