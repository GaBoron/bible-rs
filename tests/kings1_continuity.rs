use bible_rs::kings1_state::TempleStatus;
use bible_rs::{CHAPTERS, Life, World};
fn at(n: u16) -> World {
    CHAPTERS
        .iter()
        .find(|c| c.book == "1 Kings" && c.number == n)
        .unwrap()
        .execute()
        .world
}
#[test]
fn solomon_succeeds_david_and_moves_the_existing_ark_into_the_new_temple() {
    assert_eq!(at(1).person("David").unwrap().life, Life::Alive);
    assert_eq!(at(1).samuel1.king_of_israel, Some("Solomon"));
    assert_eq!(at(2).person("David").unwrap().life, Life::Dead);
    assert_eq!(at(6).kings1.temple, TempleStatus::Built);
    assert_eq!(at(6).joshua.ark_location, Some("Jerusalem"));
    assert_eq!(at(8).joshua.ark_location, Some("temple inner sanctuary"));
    assert_eq!(at(8).kings1.temple, TempleStatus::Dedicated);
}
#[test]
fn prophecy_does_not_split_the_kingdom_before_the_assembly() {
    assert!(!at(11).kings1.kingdom_divided);
    let split = at(12);
    assert!(split.kings1.kingdom_divided);
    assert_eq!(split.samuel1.king_of_israel, Some("Jeroboam I"));
    assert_eq!(split.samuel2.king_of_judah, Some("Rehoboam"));
    assert_eq!(at(21).person("Naboth").unwrap().life, Life::Dead);
    assert_eq!(at(21).kings1.naboth_vineyard_taken_by, Some("Ahab"));
    assert!(at(22).kings1.elisha_called);
}
