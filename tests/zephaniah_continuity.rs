use bible_rs::CHAPTERS;
#[test]
fn oracles_do_not_replay_history_or_execute_future_events() {
    let state = |book, n| {
        CHAPTERS
            .iter()
            .find(|c| c.book == book && c.number == n)
            .unwrap()
            .execute()
            .world
    };
    assert_eq!(state("Habakkuk", 3), state("Zephaniah", 3));
}
