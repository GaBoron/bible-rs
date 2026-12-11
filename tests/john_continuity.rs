use bible_rs::{CHAPTERS, Life};
#[test]
fn a_distinct_restoration_and_the_post_resurrection_witnesses_are_kept() {
    let w = CHAPTERS
        .iter()
        .find(|c| c.book == "John" && c.number == 21)
        .unwrap()
        .execute()
        .world;
    assert!(w.john.lazarus_restored && w.john.thomas_witness && w.john.peter_charged);
    assert_eq!(w.person("Lazarus of Bethany").unwrap().life, Life::Alive);
    assert!(w.matthew.crucifixion_recorded && w.matthew.risen);
    assert_eq!(w.john.reported_fish, Some(153));
}
