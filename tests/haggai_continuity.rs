use bible_rs::{CHAPTERS, ezra_state::SecondTemple};
#[test]
fn haggai_addresses_the_same_leaders_without_restarting_the_completed_temple() {
    let w = CHAPTERS
        .iter()
        .find(|c| c.book == "Haggai" && c.number == 2)
        .unwrap()
        .execute()
        .world;
    assert_eq!(w.haggai.builders_addressed, w.ezra.first_return_leaders);
    assert_eq!(w.haggai.renewed_work_date, Some((2, 6, 24)));
    assert_eq!(w.ezra.second_temple, SecondTemple::Dedicated);
}
