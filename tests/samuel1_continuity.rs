use bible_rs::{CHAPTERS, Life, World};
fn after(n: u16) -> World {
    CHAPTERS
        .iter()
        .find(|c| c.book == "1 Samuel" && c.number == n)
        .unwrap()
        .execute()
        .world
}
#[test]
fn ark_moves_without_recreating_it_or_confusing_namesakes() {
    let before = after(4);
    assert!(before.samuel1.ark_captured);
    assert_eq!(
        before.person("Phinehas (son of Eli)").unwrap().life,
        Life::Dead
    );
    assert_ne!(before.person("Phinehas").unwrap().life, Life::Dead);
    let after = after(7);
    assert_eq!(after.joshua.ark_location, Some("Kiriath Jearim"));
    assert!(!after.samuel1.ark_captured && after.samuel1.ark_returned);
    assert_eq!(after.samuel1.ark_keeper, Some("Eleazar (Ark keeper)"));
    assert_eq!(after.person("Eleazar").unwrap().life, Life::Dead);
}
#[test]
fn anointing_does_not_displace_a_living_king_or_replace_davids_forebears() {
    let before = after(16);
    assert_eq!(before.samuel1.king_of_israel, Some("Saul"));
    assert!(before.samuel1.saul_rejected && before.samuel1.david_anointed);
    assert!(before.person("David").unwrap().parents.contains("Jesse"));
    let end = after(31);
    assert_eq!(end.person("Saul").unwrap().life, Life::Dead);
    assert_eq!(end.samuel1.king_of_israel, None);
    assert_eq!(end.samuel1.saul_spared_times, 2);
    assert_eq!(end.samuel1.shares_equal(true, false), Some(true));
    assert_eq!(end.samuel1.shares_equal(false, false), Some(false));
    assert!(end.samuel1.jonathan_house_covenant);
}
