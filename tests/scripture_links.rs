use bible_rs::{
    Replay, chapter,
    references::{ReferenceRelation, ReferenceSource, ScriptureRange, SourceContext},
};

#[test]
fn matthew_does_not_rewrite_hoseas_recollection_as_a_forecast() {
    let trace = chapter("Matthew", 2).unwrap().execute().trace;
    let links = trace.references();
    assert_eq!(links.len(), 3);
    assert_eq!(
        links[0].relation,
        ReferenceRelation::NarratorCallsFulfillment
    );
    assert_eq!(
        links[0].source,
        ReferenceSource::Matched {
            passage: ScriptureRange::new("Hosea", 11, 1, 1),
            context: SourceContext::Recollection,
        }
    );
    assert_eq!(links[2].source, ReferenceSource::UnresolvedProphets);
    for link in links {
        assert_eq!(link.receiver.book, "Matthew");
        if let ReferenceSource::Matched { passage, .. } = link.source {
            let chapter = chapter(passage.book, passage.chapter).unwrap();
            assert!(
                passage.first > 0
                    && passage.first <= passage.last
                    && passage.last <= chapter.verses
            );
        }
    }
}

#[test]
fn hebrews_quotes_a_promise_without_executing_it_as_an_earthly_event() {
    let mut replay = Replay::default();
    replay.seek("Hebrews", 7).unwrap();
    let before = replay.world().clone();
    let trace = replay.seek("Hebrews", 8).unwrap();
    assert_eq!(replay.world(), &before);
    assert_eq!(
        trace.references()[1].source,
        ReferenceSource::Matched {
            passage: ScriptureRange::new("Jeremiah", 31, 31, 34),
            context: SourceContext::Promise,
        }
    );
    assert_eq!(trace.references()[1].relation, ReferenceRelation::Quotation);
}
