use bible_rs::{CHAPTERS, World, jeremiah_state::Scroll};
fn at(n: u16) -> World {
    CHAPTERS
        .iter()
        .find(|c| c.book == "Jeremiah" && c.number == n)
        .unwrap()
        .execute()
        .world
}
#[test]
fn the_burned_scroll_is_rewritten_while_the_deed_and_returned_city_are_preserved() {
    assert!(at(32).jeremiah.deed_held_by_baruch);
    assert_eq!(at(36).jeremiah.scroll, Scroll::Rewritten);
    assert!(at(38).jeremiah.prisoner);
    let a = at(52);
    assert!(!a.jeremiah.prisoner);
    assert_eq!(a.jeremiah.scene, Some("Tahpanhes"));
    assert!(a.jeremiah.jehoiachin_release_recount && a.nehemiah.wall_dedicated);
    assert!(!a.destroyed_places.contains("Jerusalem"));
}
