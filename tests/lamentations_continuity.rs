use bible_rs::CHAPTERS;
#[test]
fn the_laments_do_not_enact_another_fall_of_jerusalem() {
    let a = CHAPTERS
        .iter()
        .find(|c| c.book == "Jeremiah" && c.number == 52)
        .unwrap()
        .execute();
    let b = CHAPTERS
        .iter()
        .find(|c| c.book == "Lamentations" && c.number == 5)
        .unwrap()
        .execute();
    assert_eq!(a.world, b.world);
    assert!(b.world.nehemiah.wall_dedicated);
}
