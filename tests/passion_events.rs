use bible_rs::{
    Life, World, chapter,
    passion::{Gospel, PassionEvent, Witness, WitnessBook, WitnessKind},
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
        assert_eq!(
            (origin.book, origin.verse),
            (WitnessBook::Gospel(Gospel::Matthew), verse)
        );
        assert_ne!(origin.kind, WitnessKind::Announcement);
        for witness in &report.witnesses {
            assert!(
                chapter(witness.book.name(), witness.chapter)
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

#[test]
fn three_books_add_ascension_evidence_to_one_event_without_inventing_a_date() {
    use bible_rs::passion::AscensionDetail;
    let before = chapter("Mark", 15).unwrap().execute().world;
    assert!(before.passion.event(PassionEvent::JesusAscended).is_none());
    let mark = chapter("Mark", 16).unwrap().execute().world;
    let applied_at = mark
        .passion
        .event(PassionEvent::JesusAscended)
        .unwrap()
        .applied_at
        .unwrap();
    assert_eq!(applied_at.book, WitnessBook::Gospel(Gospel::Mark));
    assert_eq!(mark.person("Jesus").unwrap().life, Life::Alive);
    assert_eq!(mark.person("Jesus").unwrap().place, None);
    let acts = chapter("Acts", 1).unwrap().execute().world;
    let event = acts.passion.event(PassionEvent::JesusAscended).unwrap();
    assert_eq!(event.applied_at, Some(applied_at));
    assert_eq!(event.witnesses.len(), 3);
    let expected = [
        (
            WitnessBook::Gospel(Gospel::Mark),
            19,
            AscensionDetail::AtGodsRightHand,
        ),
        (
            WitnessBook::Gospel(Gospel::Luke),
            50,
            AscensionDetail::NearBethany,
        ),
        (WitnessBook::Acts, 3, AscensionDetail::AppearedOverDays(40)),
        (WitnessBook::Acts, 9, AscensionDetail::CloudObscuresSight),
        (
            WitnessBook::Acts,
            12,
            AscensionDetail::DisciplesReturnFromOlivet,
        ),
    ];
    for (book, verse, detail) in expected {
        assert!(event.ascension_details.iter().any(|(witness, details)| {
            witness.book == book
                && details
                    .iter()
                    .any(|item| item.verse == verse && item.detail == detail)
        }));
    }
}

#[test]
fn four_arrest_accounts_preserve_details_without_reopening_custody() {
    use bible_rs::{
        chapter,
        passion::{ArrestDetail, JesusCustody},
    };
    let first = chapter("Matthew", 26).unwrap().execute().world;
    assert_eq!(first.passion.jesus_custody, Some(JesusCustody::UnderArrest));
    let first_citation = first
        .passion
        .event(PassionEvent::JesusArrested)
        .unwrap()
        .applied_at;
    let john = chapter("John", 18).unwrap().execute().world;
    let event = john.passion.event(PassionEvent::JesusArrested).unwrap();
    assert_eq!(event.applied_at, first_citation);
    assert_eq!(event.witnesses.len(), 4);
    assert_eq!(john.passion.jesus_custody, Some(JesusCustody::EndedAtDeath));
    assert_eq!(john.person("Jesus").unwrap().life, Life::Alive);
    let john_witness = event
        .witnesses
        .iter()
        .find(|w| w.book == WitnessBook::Gospel(Gospel::John))
        .unwrap();
    assert!(
        event.arrest_details[john_witness].iter().any(|detail| {
            detail.verse == 13 && detail.detail == ArrestDetail::TakenToAnnasFirst
        })
    );
    assert!(event.arrest_details[john_witness].iter().any(|detail| {
        detail.verse == 24 && detail.detail == ArrestDetail::SentFromAnnasToCaiaphas
    }));
}
