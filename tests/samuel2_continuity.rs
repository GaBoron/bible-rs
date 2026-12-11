use bible_rs::samuel2_state::SaulEstateOrder;
use bible_rs::{CHAPTERS, Life, Structure, World};
fn after(book: &str, n: u16) -> World {
    CHAPTERS
        .iter()
        .find(|c| c.book == book && c.number == n)
        .unwrap()
        .execute()
        .world
}
fn sam(n: u16) -> World {
    after("2 Samuel", n)
}
#[test]
fn contested_and_united_accessions_do_not_rewrite_gilboa() {
    let death = after("1 Samuel", 31);
    assert_eq!(sam(1).person("Saul"), death.person("Saul"));
    assert!(sam(1).samuel2.amalekite_claimed_to_kill_saul);
    assert_eq!(sam(2).samuel1.king_of_israel, Some("Ishbosheth"));
    assert_eq!(sam(2).samuel2.king_of_judah, Some("David"));
    assert_eq!(sam(4).samuel1.king_of_israel, None);
    let united = sam(5);
    assert_eq!(united.samuel1.king_of_israel, Some("David"));
    assert_eq!(united.joshua.ark_location, Some("Kiriath Jearim"));
    assert_eq!(united.person("Solomon").unwrap().life, Life::Unstated);
    let born = sam(12);
    assert_eq!(born.person("Solomon").unwrap().life, Life::Alive);
    assert_eq!(born.person("Solomon").unwrap().name, "Jedidiah");
    assert!(
        born.person("Solomon")
            .unwrap()
            .parents
            .contains("Bathsheba")
    );
    assert_eq!(born.joshua.ark_location, Some("Jerusalem"));
}
#[test]
fn old_oaths_shape_the_estate_and_distinguish_two_mephibosheths() {
    assert_eq!(
        sam(9).samuel2.saul_estate_order,
        SaulEstateOrder::RestoredToJonathanSon
    );
    assert_eq!(
        sam(16).samuel2.saul_estate_order,
        SaulEstateOrder::GrantedToZiba
    );
    assert_eq!(
        sam(19).samuel2.saul_estate_order,
        SaulEstateOrder::DivideBetweenThem
    );
    let final_scene = sam(21);
    assert!(final_scene.samuel2.jonathan_son_spared);
    assert_ne!(
        final_scene
            .person("Mephibosheth (son of Jonathan)")
            .unwrap()
            .life,
        Life::Dead
    );
    assert_eq!(
        final_scene
            .person("Mephibosheth (son of Rizpah)")
            .unwrap()
            .life,
        Life::Dead
    );
    assert!(final_scene.samuel2.gibeon_oath_remembered);
    assert_eq!(final_scene.person("Saul").unwrap().place, Some("Zela"));
}
#[test]
fn dynastic_promise_does_not_build_a_temple_but_the_purchase_enables_the_altar() {
    let before = sam(23);
    assert!(before.samuel2.davidic_promise);
    assert!(!before.samuel2.plague_removed);
    assert!(!before.buildings.contains_key("Araunah's threshing floor"));
    assert_eq!(before.samuel1.king_of_israel, Some("David"));
    let after = sam(24);
    assert_eq!(after.samuel2.reported_census, Some((800_000, 500_000)));
    assert_eq!(after.samuel2.threshing_floor_purchase_shekels, Some(50));
    assert!(
        after.buildings["Araunah's threshing floor"].contains(&("David's altar", Structure::Altar))
    );
    assert!(after.samuel2.plague_relented && after.samuel2.plague_removed);
}
