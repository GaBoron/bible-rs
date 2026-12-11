use bible_rs::{CHAPTERS, Life, World};
fn at(n: u16) -> World {
    CHAPTERS
        .iter()
        .find(|c| c.book == "Esther" && c.number == n)
        .unwrap()
        .execute()
        .world
}
#[test]
fn the_decrees_coexist_and_the_persian_court_does_not_rewind_jerusalem() {
    let old = at(3);
    assert!(old.esther.decree_against_jews && !old.esther.counter_decree_sent);
    let done = at(10);
    assert_eq!(done.esther.queen, Some("Esther"));
    assert_eq!(done.person("Haman").unwrap().life, Life::Dead);
    assert!(done.esther.decree_against_jews && done.esther.counter_decree_sent);
    assert!(done.esther.warning_rewarded);
    assert_eq!(done.esther.purim_days_of_adar, Some((14, 15)));
    assert!(done.nehemiah.wall_dedicated);
}
