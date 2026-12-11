use bible_rs::CHAPTERS;
#[test]
fn amos_adds_visions_without_rerunning_the_kingdoms() {
    let a = |n| {
        CHAPTERS
            .iter()
            .find(|c| c.book == "Amos" && c.number == n)
            .unwrap()
            .execute()
            .world
    };
    assert!(a(7).amos.amaziah_opposed && a(7).amos.plumb_line_vision);
    assert!(a(9).amos.basket_vision);
    assert_eq!(a(1).buildings, a(9).buildings);
}
