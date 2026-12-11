use bible_rs::{CHAPTERS, Life, World};
fn at(n: u16) -> World {
    CHAPTERS
        .iter()
        .find(|c| c.book == "Daniel" && c.number == n)
        .unwrap()
        .execute()
        .world
}
#[test]
fn renamings_and_retroactive_visions_preserve_the_people_and_reigns() {
    let earlier = at(6);
    assert!(earlier.daniel.companions_delivered && earlier.daniel.daniel_released);
    assert_eq!(earlier.person("Daniel").unwrap().name, "Belteshazzar");
    assert_eq!(earlier.person("Belshazzar").unwrap().life, Life::Dead);
    let end = at(12);
    assert_eq!(end.person("Belshazzar"), earlier.person("Belshazzar"));
    assert_eq!(end.daniel.ruler_in_account, earlier.daniel.ruler_in_account);
    assert_eq!(end.daniel.recorded_vision_reigns.last(), Some(&"Cyrus"));
    assert!(end.nehemiah.wall_dedicated);
}
