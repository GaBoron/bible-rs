use bible_rs::ezra_state::SecondTemple;
use bible_rs::{CHAPTERS, World};
fn at(n: u16) -> World {
    CHAPTERS
        .iter()
        .find(|c| c.book == "Ezra" && c.number == n)
        .unwrap()
        .execute()
        .world
}
#[test]
fn the_cyrus_proclamation_is_reused_and_the_new_house_is_finished_only_after_resumption() {
    assert!(at(1).ezra.return_permission_reused);
    assert_eq!(at(4).ezra.second_temple, SecondTemple::Halted);
    assert_eq!(at(5).ezra.second_temple, SecondTemple::Resumed);
    let done = at(6);
    assert_eq!(done.ezra.second_temple, SecondTemple::Dedicated);
    assert_eq!(
        done.kings1.temple,
        bible_rs::kings1_state::TempleStatus::Burned
    );
    assert!(
        !done.buildings["Jerusalem"]
            .iter()
            .any(|(name, _)| *name == "Solomon's temple")
    );
    assert!(done.joshua.ark_location.is_none());
    assert!(at(8).ezra.entrusted_goods_delivered);
}
