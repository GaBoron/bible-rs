use bible_rs::CHAPTERS;
#[test]
fn the_superscriptions_and_poems_do_not_replay_their_historical_settings() {
    let job = CHAPTERS
        .iter()
        .find(|c| c.book == "Job" && c.number == 42)
        .unwrap()
        .execute();
    let psalm = |number| {
        CHAPTERS
            .iter()
            .find(|c| c.book == "Psalms" && c.number == number)
            .unwrap()
    };
    assert!(psalm(3).title.contains("Absalom"));
    assert!(psalm(3).execute().trace.entries()[1].line.contains("Selah"));
    for n in [3, 51, 78, 105, 106, 119, 137, 150] {
        assert_eq!(psalm(n).execute().world, job.world);
    }
    assert_eq!(psalm(119).verses, 176);
}
