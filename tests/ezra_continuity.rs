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

#[test]
fn an_itemized_manifest_is_not_the_same_as_the_reported_total() {
    use bible_rs::{chapter, ezra_state::VesselKind};
    let before = chapter("2 Chronicles", 36).unwrap().execute().world;
    assert_eq!(before.ezra.first_vessel_return, None);
    let at_return = chapter("Ezra", 1).unwrap().execute().world;
    let manifest = at_return.ezra.first_vessel_return.as_ref().unwrap();
    assert_eq!(manifest.released_by, "Cyrus");
    assert_eq!(manifest.entrusted_to, Some("Sheshbazzar"));
    assert_eq!(manifest.carried_to, Some("Jerusalem"));
    assert_eq!(manifest.line_items[&VesselKind::SecondKindSilverBowl], 410);
    assert_eq!(manifest.listed_count(), Some(2499));
    assert_eq!(manifest.reported_total, Some(5400));
    let after = chapter("Ezra", 8).unwrap().execute().world;
    assert_eq!(after.ezra.first_vessel_return.as_ref(), Some(manifest));
}
