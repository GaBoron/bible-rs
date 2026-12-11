//! Literary units carry semantic structure without becoming World transitions.
use crate::Trace;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PassageKind {
    Narrative,
    Genealogy,
    Recollection,
    Report,
    Greeting,
    Prayer,
    Teaching,
    Exhortation,
    Parable,
    Prophecy,
    Vision,
    Blessing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PassageSpan {
    pub kind: PassageKind,
    pub first_verse: u16,
    pub last_verse: u16,
}

pub(crate) struct Passage {
    pub kind: PassageKind,
    pub verses: &'static [&'static str],
}

/// Preserve verse numbering and the old readable CLI while giving consumers actual
/// typed units. Only the caller's selected verse transitions can mutate World.
pub(crate) fn trace_passages(units: &[Passage], trace: &mut Trace, mut apply: impl FnMut(u16)) {
    let mut verse = 0;
    for unit in units {
        let start = verse + 1;
        for &line in unit.verses {
            verse += 1;
            apply(verse);
            trace.note(verse, line);
        }
        if !trace.silent {
            trace.passages.push(PassageSpan {
                kind: unit.kind,
                first_verse: start,
                last_verse: verse,
            });
        }
    }
}
