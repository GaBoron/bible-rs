use bible_rs::{CHAPTERS, Life, World};
fn after(n: u16) -> World {
    CHAPTERS
        .iter()
        .find(|c| c.book == "Ruth" && c.number == n)
        .unwrap()
        .execute()
        .world
}
#[test]
fn the_nearer_claim_must_be_released_and_the_genealogy_preserves_both_generations() {
    let before = after(3);
    assert_eq!(before.person("Mahlon").unwrap().life, Life::Dead);
    assert_eq!(before.ruth.first_gleaning_about_ephah, Some(1));
    assert!(before.ruth.nearer_redeemer);
    assert!(before.ruth.elimelech_estate_redeemed_by.is_none());
    let after = after(4);
    assert_eq!(after.ruth.elimelech_estate_redeemed_by, Some("Boaz"));
    assert!(after.person("Obed").unwrap().parents.contains("Ruth"));
    assert!(after.person("Jesse").unwrap().parents.contains("Obed"));
    assert!(after.person("David").unwrap().parents.contains("Jesse"));
    assert_eq!(after.person("David").unwrap().life, Life::Unstated);
    assert!(
        after
            .person("Nahshon")
            .unwrap()
            .parents
            .contains("Amminadab")
    );
}
