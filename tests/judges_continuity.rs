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
fn remembered_people_are_not_created_or_killed_twice() {
    let original = world("Joshua", 24);
    let judges = world("Judges", 2);
    assert_eq!(judges.person("Joshua"), original.person("Joshua"));
    assert_eq!(judges.person("Achsah"), original.person("Achsah"));
    assert!(judges.judges.unfulfilled_dispossessions);
    let gideon = world("Judges", 9);
    assert_eq!(gideon.person("Gideon").unwrap().name, "Jerubbaal");
    assert!(
        gideon
            .person("Abimelech (son of Gideon)")
            .unwrap()
            .parents
            .contains("Gideon")
    );
    assert_eq!(gideon.person("Gideon").unwrap().life, Life::Dead);
}
#[test]
fn captivity_ends_in_death_and_the_appendix_does_not_relocate_the_main_sanctuary() {
    let end = world("Judges", 21);
    assert_eq!(end.person("Samson").unwrap().life, Life::Dead);
    assert!(!end.judges.samson_imprisoned);
    assert_eq!(end.judges.benjamin_appendix_priest, Some("Phinehas"));
    assert_eq!(end.judges.benjamin_appendix_ark_place, Some("Bethel"));
    assert_eq!(end.joshua.sanctuary_location, Some("Shiloh"));
    assert_eq!(end.judges.benjamin_survivors_at_rimmon, Some(600));
    assert!(end.judges.benjamin_peace_proclaimed);
}
