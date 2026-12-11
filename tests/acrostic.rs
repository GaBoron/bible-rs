use bible_rs::{Replay, poetry::HebrewLetter};

#[test]
fn psalm_119_exposes_the_source_stanzas_without_changing_world() {
    let mut replay = Replay::default();
    replay.seek("Psalms", 118).unwrap();
    let before = replay.world().clone();
    let trace = replay.seek("Psalms", 119).unwrap();
    assert_eq!(replay.world(), &before);
    assert_eq!(trace.stanzas().len(), 22);
    assert_eq!(trace.entries().len(), 176);
    assert_eq!(trace.stanzas()[0].letter, HebrewLetter::Aleph);
    assert_eq!(trace.stanzas()[20].letter, HebrewLetter::SinAndShin);
    assert_eq!(trace.stanzas()[21].letter, HebrewLetter::Tav);
    for (index, stanza) in trace.stanzas().iter().enumerate() {
        assert_eq!(stanza.first_verse as usize, index * 8 + 1);
        assert_eq!(stanza.last_verse as usize, index * 8 + 8);
    }
}
