use bible_rs::kings1_state::TempleStatus;
use bible_rs::{CHAPTERS, Life, World};
fn at(n: u16) -> World {
    CHAPTERS
        .iter()
        .find(|c| c.book == "2 Chronicles" && c.number == n)
        .unwrap()
        .execute()
        .world
}
#[test]
fn the_chronicle_adds_reports_without_repairing_the_destroyed_temple() {
    assert_eq!(at(3).chronicles2.first_temple_site, Some("Mount Moriah"));
    let a = at(30);
    assert!(a.chronicles2.hezekiah_doors_reopened);
    assert_eq!(a.chronicles2.hezekiah_passover, Some((2, 14)));
    assert_eq!(a.kings1.temple, TempleStatus::Burned);
    assert_eq!(a.person("Hezekiah").unwrap().life, Life::Dead);
    assert_eq!(a.person("Jehoiada (priest)").unwrap().lifespan, Some(130));
    assert!(at(34).chronicles2.law_book_read_to_josiah);
    assert_eq!(at(35).chronicles2.josiah_passover, Some((1, 14)));
}
#[test]
fn cyrus_gives_permission_without_pretending_that_exiles_or_the_ark_have_returned() {
    assert!(at(35).chronicles2.rebuild_permission_from.is_none());
    let end = at(36);
    assert!(end.chronicles2.exile_until_persia_reported);
    assert_eq!(end.chronicles2.rebuild_permission_from, Some("Cyrus"));
    assert_eq!(end.chronicles2.rebuild_permission_for, Some("Jerusalem"));
    assert_eq!(end.kings1.temple, TempleStatus::Burned);
    assert_eq!(end.samuel2.king_of_judah, None);
    assert_eq!(end.joshua.ark_location, None);
    assert!(end.destroyed_places.contains("Jerusalem"));
}
