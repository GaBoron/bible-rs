use bible_rs::{CHAPTERS, World};
fn world(book: &str, chapter: u16) -> World {
    CHAPTERS
        .iter()
        .find(|c| c.book == book && c.number == chapter)
        .unwrap()
        .execute()
        .world
}

#[test]
fn first_census_is_an_enrollment_not_new_people_or_a_second_tabernacle() {
    let before = world("Leviticus", 27);
    let after = world("Numbers", 1);
    assert_eq!(before.people(), after.people());
    assert_eq!(before.buildings, after.buildings);
    assert_eq!(before.leviticus, after.leviticus);
    let census = after.numbers.sinai_enrollment.unwrap();
    assert_eq!(census.total(), 603_550);
    assert_eq!(census.minimum_years, 20);
    assert!(!census.enrolled_by_tribe.contains_key("Levi"));
    assert_eq!(after.numbers.census_date, Some((2, 2, 1)));
}
