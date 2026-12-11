use bible_rs::kings1_state::TempleStatus;
use bible_rs::{CHAPTERS, Life, World};
fn after(book: &str, n: u16) -> World {
    CHAPTERS
        .iter()
        .find(|c| c.book == book && c.number == n)
        .unwrap()
        .execute()
        .world
}
#[test]
fn the_chronicler_keeps_both_census_reports_and_both_prices_without_replaying_the_purchase() {
    let before = after("2 Kings", 25);
    let after = after("1 Chronicles", 29);
    assert_eq!(after.samuel2.reported_census, Some((800_000, 500_000)));
    assert_eq!(
        after.chronicles1.david_census_report,
        Some((1_100_000, 470_000))
    );
    assert_eq!(after.samuel2.threshing_floor_purchase_shekels, Some(50));
    assert_eq!(after.chronicles1.site_price_gold_shekels, Some(600));
    assert_eq!(after.buildings, before.buildings);
    assert_eq!(after.person("David").unwrap().life, Life::Dead);
    assert_eq!(after.kings1.temple, TempleStatus::Burned);
    assert_eq!(after.samuel2.king_of_judah, None);
    assert_eq!(after.joshua.ark_location, None);
    assert_eq!(after.chronicles1.temple_plan_recipient, Some("Solomon"));
}
