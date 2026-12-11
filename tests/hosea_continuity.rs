use bible_rs::CHAPTERS;
#[test]
fn named_children_are_not_realized_prophecies() {
    let w = CHAPTERS
        .iter()
        .find(|c| c.book == "Hosea" && c.number == 14)
        .unwrap()
        .execute()
        .world;
    assert_eq!(w.hosea.named_children.len(), 3);
    assert!(
        w.person("Lo-Ruhamah")
            .unwrap()
            .parents
            .contains("Gomer (wife of Hosea)")
    );
    assert_eq!(w.hosea.silver_payment_shekels, Some(15));
    assert!(w.kings2.israel_fell);
}
