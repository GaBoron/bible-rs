use bible_rs::{CHAPTERS, Life, World};
fn at(n: u16) -> World {
    CHAPTERS
        .iter()
        .find(|c| c.book == "Isaiah" && c.number == n)
        .unwrap()
        .execute()
        .world
}
#[test]
fn isaiah_adds_a_parallel_account_without_rewinding_hezekiah_or_jerusalem() {
    let story = at(39);
    assert!(story.isaiah.assyrian_departure_reported);
    assert_eq!(
        story.isaiah.hezekiah_extension_reported,
        story.kings2.hezekiah_promised_years
    );
    assert_eq!(story.person("Hezekiah").unwrap().life, Life::Dead);
    assert!(story.nehemiah.wall_dedicated);
    assert_eq!(at(66).buildings, story.buildings);
}
