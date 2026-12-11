//! In-text connections are evidence about a passage, not World transitions.

use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScriptureRange {
    pub book: &'static str,
    pub chapter: u16,
    pub first: u16,
    pub last: u16,
}

impl ScriptureRange {
    pub const fn new(book: &'static str, chapter: u16, first: u16, last: u16) -> Self {
        Self {
            book,
            chapter,
            first,
            last,
        }
    }
}

impl fmt::Display for ScriptureRange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}:{}", self.book, self.chapter, self.first)?;
        if self.last != self.first {
            write!(f, "–{}", self.last)?;
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceContext {
    Recollection,
    Lament,
    Promise,
    Instruction,
    NarratedEvent,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReferenceSource {
    Matched {
        passage: ScriptureRange,
        context: SourceContext,
    },
    /// A collective attribution is not sufficient to pick a single source verse.
    UnresolvedProphets,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReferenceRelation {
    Quotation,
    ArgumentFromHistory,
    RelatedAccountWithDifferentDetails,
    /// The receiving narrator says that the language is fulfilled here.
    /// This does not repurpose the earlier text into a historical state update.
    NarratorCallsFulfillment,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScriptureLink {
    pub receiver: ScriptureRange,
    pub source: ReferenceSource,
    pub relation: ReferenceRelation,
}
