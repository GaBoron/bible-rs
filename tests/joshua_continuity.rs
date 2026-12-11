use bible_rs::{CHAPTERS, Life, World};
fn world(book: &str, number: u16) -> World {
    CHAPTERS
        .iter()
        .find(|ch| ch.book == book && ch.number == number)
        .unwrap()
        .execute()
        .world
}
#[test]
fn crossing_comes_after_moab_and_releases_the_eastern_pledge_only_at_the_return() {
    assert!(!world("Deuteronomy", 34).joshua.jordan_crossed);
    let crossing = world("Joshua", 3);
    assert!(crossing.joshua.jordan_crossed);
    assert_eq!(crossing.joshua.ark_location, Some("Jordan riverbed"));
    let memorial = world("Joshua", 4);
    assert!(memorial.joshua.jordan_water_restored);
    assert_eq!(memorial.joshua.gilgal_memorial_stones, Some(12));
    assert!(!memorial.numbers.eastern_service_fulfilled);
    assert!(world("Joshua", 22).numbers.eastern_service_fulfilled);
}
#[test]
fn earlier_oaths_and_designations_have_consequences() {
    assert!(world("Joshua", 6).joshua.rahab_protected);
    let gibeon = world("Joshua", 10);
    assert!(gibeon.joshua.gibeon_known_neighbor && gibeon.joshua.gibeon_assisted);
    let refuge = world("Joshua", 20);
    assert!(
        refuge
            .deuteronomy
            .eastern_refuge_cities
            .is_subset(&refuge.joshua.refuge_cities)
    );
    assert_eq!(refuge.joshua.refuge_cities.len(), 6);
    let end = world("Joshua", 24);
    assert_eq!(end.person("Joshua").unwrap().life, Life::Dead);
    assert_eq!(end.joshua.former_high_priest, Some("Eleazar"));
    assert!(end.joshua.joseph_reburied);
    assert_eq!(end.person("Joseph").unwrap().place, Some("Shechem"));
    assert!(!end.exodus.joseph_bones_carried);
}
