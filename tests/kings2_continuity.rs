use bible_rs::kings1_state::TempleStatus;
use bible_rs::{CHAPTERS, Life, World};
fn at(n: u16) -> World {
    CHAPTERS
        .iter()
        .find(|c| c.book == "2 Kings" && c.number == n)
        .unwrap()
        .execute()
        .world
}
#[test]
fn elisha_inherits_the_mantle_without_turning_elijahs_departure_into_a_death() {
    let after = at(2);
    assert_eq!(after.person("Elijah").unwrap().life, Life::Taken);
    assert!(
        after
            .person("Elisha")
            .unwrap()
            .assets
            .contains("Elijah's mantle")
    );
    assert_eq!(after.kings2.prophetic_successor, Some("Elisha"));
    assert!(at(17).numbers.bronze_serpent_raised);
    assert!(!at(18).numbers.bronze_serpent_raised);
}
#[test]
fn samaria_and_jerusalem_fall_separately_and_release_does_not_restore_the_throne() {
    let north = at(17);
    assert!(north.kings2.israel_fell);
    assert_eq!(north.samuel1.king_of_israel, None);
    assert_eq!(north.samuel2.king_of_judah, Some("Hezekiah"));
    assert_eq!(north.kings1.temple, TempleStatus::Dedicated);
    let before = at(24);
    assert!(before.captives.contains("Jehoiachin"));
    assert_eq!(before.person("Mattaniah").unwrap().name, "Zedekiah");
    let end = at(25);
    assert_eq!(end.kings1.temple, TempleStatus::Burned);
    assert!(end.kings2.jerusalem_fell && end.kings2.jehoiachin_released);
    assert!(end.joshua.ark_location.is_none());
    assert!(!end.captives.contains("Jehoiachin"));
    assert_eq!(end.person("Jehoiachin").unwrap().place, Some("Babylon"));
    assert_eq!(end.samuel2.king_of_judah, None);
}
