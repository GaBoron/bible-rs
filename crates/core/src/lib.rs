//! Shared domain state and chapter execution primitives.
//! This crate never depends on a testament or on an execution order.

pub mod abraham;
pub mod flood;
pub mod harvest;
pub mod literary;
pub mod passion;
pub mod poetry;
pub mod references;
pub mod sinai_cases;
pub mod world;
pub use literary::{PassageKind, PassageSpan};
pub use world::{ArkStage, Heir, Life, Person, Structure, TabletState, Tree, World};

#[path = "state/acts_state.rs"]
pub mod acts_state;
#[path = "state/amos_state.rs"]
pub mod amos_state;
#[path = "state/chronicles1_state.rs"]
pub mod chronicles1_state;
#[path = "state/chronicles2_state.rs"]
pub mod chronicles2_state;
#[path = "state/daniel_state.rs"]
pub mod daniel_state;
#[path = "state/deuteronomic.rs"]
pub mod deuteronomic;
#[path = "state/esther_state.rs"]
pub mod esther_state;
#[path = "state/ezekiel_state.rs"]
pub mod ezekiel_state;
#[path = "state/ezra_state.rs"]
pub mod ezra_state;
#[path = "state/haggai_state.rs"]
pub mod haggai_state;
#[path = "state/hosea_state.rs"]
pub mod hosea_state;
#[path = "state/isaiah_state.rs"]
pub mod isaiah_state;
#[path = "state/jeremiah_state.rs"]
pub mod jeremiah_state;
#[path = "state/job_state.rs"]
pub mod job_state;
#[path = "state/john_state.rs"]
pub mod john_state;
#[path = "state/jonah_state.rs"]
pub mod jonah_state;
#[path = "state/joshua_state.rs"]
pub mod joshua_state;
#[path = "state/judges_state.rs"]
pub mod judges_state;
#[path = "state/kings1_state.rs"]
pub mod kings1_state;
#[path = "state/kings2_state.rs"]
pub mod kings2_state;
#[path = "state/levitical.rs"]
pub mod levitical;
#[path = "state/luke_state.rs"]
pub mod luke_state;
#[path = "state/mark_state.rs"]
pub mod mark_state;
#[path = "state/matthew_state.rs"]
pub mod matthew_state;
#[path = "state/nehemiah_state.rs"]
pub mod nehemiah_state;
#[path = "state/philemon_state.rs"]
pub mod philemon_state;
#[path = "state/revelation_state.rs"]
pub mod revelation_state;
#[path = "state/ruth_state.rs"]
pub mod ruth_state;
#[path = "state/samuel1_state.rs"]
pub mod samuel1_state;
#[path = "state/samuel2_state.rs"]
pub mod samuel2_state;
#[path = "state/wilderness.rs"]
pub mod wilderness;
#[path = "state/zechariah_state.rs"]
pub mod zechariah_state;

/// One source verse and the event or speech associated with it.
#[derive(Debug, PartialEq, Eq)]
pub struct Entry {
    pub verse: u16,
    pub line: String,
}

/// Readable execution trace; scenes write entries as they run.
#[derive(Default, Debug, PartialEq, Eq)]
pub struct Trace {
    entries: Vec<Entry>,
    passages: Vec<PassageSpan>,
    stanzas: Vec<poetry::StanzaSpan>,
    poem: &'static [poetry::PoemVerse],
    links: Vec<references::ScriptureLink>,
    silent: bool,
}

impl Trace {
    /// Discard presentation while still applying chapter transitions.
    pub fn silent() -> Self {
        Self {
            silent: true,
            ..Self::default()
        }
    }

    pub fn note(&mut self, verse: u16, line: impl Into<String>) {
        if self.silent {
            return;
        }
        self.entries.push(Entry {
            verse,
            line: line.into(),
        });
    }

    pub fn passages(&self) -> &[PassageSpan] {
        &self.passages
    }

    pub fn poem(&self) -> &'static [poetry::PoemVerse] {
        self.poem
    }

    pub fn stanzas(&self) -> &[poetry::StanzaSpan] {
        &self.stanzas
    }

    pub fn cite(&mut self, links: &[references::ScriptureLink]) {
        if !self.silent {
            self.links.extend_from_slice(links);
        }
    }

    pub fn references(&self) -> &[references::ScriptureLink] {
        &self.links
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }
}

#[derive(Clone, Copy)]
pub struct Chapter {
    pub book: &'static str,
    pub number: u16,
    pub title: &'static str,
    pub verses: u16,
    pub run: fn(&mut World, &mut Trace),
}

impl std::fmt::Display for Chapter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {} — {}", self.book, self.number, self.title)
    }
}
