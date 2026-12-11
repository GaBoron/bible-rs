use bible_rs::{
    Life, World, chapter,
    passion::{Gospel, PassionEvent, Witness, WitnessKind},
};

#[test]
fn all_four_gospels_attest_one_death_burial_and_resurrection() {
    use PassionEvent::*;
    let execution = chapter("John", 20).unwrap().execute();
    let world = execution.world;
    let events = &world.passion;
    for (event, count, verse) in [(JesusDied, 4, 50), (JesusBuried, 4, 60), (JesusRose, 6, 9)] {
        let report = events.event(event).unwrap();
        assert_eq!(report.witnesses.len(), count);
        let origin = report.applied_at.unwrap();
        assert_eq!((origin.gospel, origin.verse), (Gospel::Matthew, verse));
        assert_ne!(origin.kind, WitnessKind::Announcement);
        for witness in &report.witnesses {
            assert!(
                chapter(witness.gospel.book(), witness.chapter)
                    .is_some_and(|chapter| (1..=chapter.verses).contains(&witness.verse))
            );
        }
    }
    assert_eq!(events.event(BarabbasReleased).unwrap().witnesses.len(), 3);
    assert_eq!(events.barabbas_in_custody, Some(false));
    assert_eq!(world.person("Jesus").unwrap().life, Life::Alive);
    // John and Luke's parallel accounts did not put him back into the tomb.
    assert_ne!(
        world.person("Jesus").unwrap().place,
        Some("tomb of Joseph of Arimathea")
    );
    let buried = chapter("Matthew", 27).unwrap().execute().world;
    assert_eq!(buried.person("Jesus").unwrap().life, Life::Dead);
    assert_eq!(
        buried.person("Jesus").unwrap().place,
        Some("tomb of Joseph of Arimathea")
    );
}

#[test]
fn an_announcement_is_not_a_resurrection_and_an_attestation_is_idempotent() {
    use Gospel::*;
    use PassionEvent::*;
    use WitnessKind::*;
    let mut w = World::default();
    w.attest_passion(JesusDied, Witness::new(Matthew, 27, 50, Narrated));
    w.attest_passion(JesusRose, Witness::new(Matthew, 28, 6, Announcement));
    assert_eq!(w.person("Jesus").unwrap().life, Life::Dead);
    assert_eq!(w.passion.event(JesusRose).unwrap().applied_at, None);
    w.attest_passion(JesusRose, Witness::new(Matthew, 28, 9, Encounter));
    assert_eq!(w.person("Jesus").unwrap().life, Life::Alive);
    w.move_to("Jesus", "Galilee");
    let parallel = Witness::new(Mark, 15, 37, Narrated);
    w.attest_passion(JesusDied, parallel);
    w.attest_passion(JesusDied, parallel);
    assert_eq!(w.passion.event(JesusDied).unwrap().witnesses.len(), 2);
    assert_eq!(w.person("Jesus").unwrap().life, Life::Alive);
    assert_eq!(w.person("Jesus").unwrap().place, Some("Galilee"));
}

#[test]
fn cli_reports_parallel_citations_and_fails_for_events_not_yet_attested() {
    use std::process::Command;
    let bin = env!("CARGO_BIN_EXE_bible-rs");
    let output = Command::new(bin)
        .args(["--event", "John", "20", "jesus-died"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).unwrap();
    assert_eq!(
        text.lines()
            .filter(|line| line.starts_with("Applied in"))
            .count(),
        1
    );
    for citation in ["Matthew 27:50", "Mark 15:37", "Luke 23:46", "John 19:30"] {
        assert!(text.lines().any(|line| line.starts_with(citation)));
    }
    assert!(
        !Command::new(bin)
            .args(["--event", "Matthew", "26", "jesus-died"])
            .status()
            .unwrap()
            .success()
    );
}
