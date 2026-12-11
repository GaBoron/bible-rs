use bible_rs::{CHAPTERS, Life, World};
fn at(n: u16) -> World {
    CHAPTERS
        .iter()
        .find(|c| c.book == "Ezekiel" && c.number == n)
        .unwrap()
        .execute()
        .world
}
#[test]
fn the_visions_do_not_raise_known_dead_people_or_materialize_another_temple() {
    let before = at(33);
    assert!(before.ezekiel.fall_report_received);
    let after = at(48);
    assert!(after.ezekiel.restored_bones_seen_in_vision && after.ezekiel.temple_seen_in_vision);
    assert_eq!(after.ezekiel.vision_city_perimeter_reeds, Some(18_000));
    assert_eq!(after.buildings, before.buildings);
    assert_eq!(after.person("Ezekiel's wife").unwrap().life, Life::Dead);
}
