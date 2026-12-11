//! Full canonical order and replay over chapter definitions from both testaments.
use std::fmt::{self, Write};

pub use bible_core::{
    ArkStage, Entry, Heir, Life, PassageKind, PassageSpan, Person, Structure, TabletState, Trace,
    Tree, World,
};

pub use bible_core::acts_state;
pub use bible_core::amos_state;
pub use bible_core::chronicles1_state;
pub use bible_core::chronicles2_state;
pub use bible_core::daniel_state;
pub use bible_core::deuteronomic;
pub use bible_core::esther_state;
pub use bible_core::ezekiel_state;
pub use bible_core::ezra_state;
pub use bible_core::haggai_state;
pub use bible_core::hosea_state;
pub use bible_core::isaiah_state;
pub use bible_core::jeremiah_state;
pub use bible_core::job_state;
pub use bible_core::john_state;
pub use bible_core::jonah_state;
pub use bible_core::joshua_state;
pub use bible_core::judges_state;
pub use bible_core::kings1_state;
pub use bible_core::kings2_state;
pub use bible_core::levitical;
pub use bible_core::luke_state;
pub use bible_core::mark_state;
pub use bible_core::matthew_state;
pub use bible_core::nehemiah_state;
pub use bible_core::philemon_state;
pub use bible_core::revelation_state;
pub use bible_core::ruth_state;
pub use bible_core::samuel1_state;
pub use bible_core::samuel2_state;
pub use bible_core::wilderness;
pub use bible_core::zechariah_state;

// Keep the runtime descriptor's existing public fields and inherent methods.
// The testament crates only know about core definitions, not the full canon.
#[derive(Clone, Copy)]
pub struct Chapter {
    pub book: &'static str,
    pub number: u16,
    pub title: &'static str,
    pub verses: u16,
    run: fn(&mut World, &mut Trace),
}

const fn descriptor(c: bible_core::Chapter) -> Chapter {
    Chapter {
        book: c.book,
        number: c.number,
        title: c.title,
        verses: c.verses,
        run: c.run,
    }
}

const TESTAMENTS: [&[&[bible_core::Chapter]]; 2] =
    [bible_old_testament::BOOKS, bible_new_testament::BOOKS];

const fn chapter_count() -> usize {
    let mut count = 0;
    let mut t = 0;
    while t < TESTAMENTS.len() {
        let mut b = 0;
        while b < TESTAMENTS[t].len() {
            count += TESTAMENTS[t][b].len();
            b += 1;
        }
        t += 1;
    }
    count
}

pub static CHAPTERS: &[Chapter] = &{
    let mut chapters = [descriptor(TESTAMENTS[0][0][0]); chapter_count()];
    let mut index = 0;
    let mut t = 0;
    while t < TESTAMENTS.len() {
        let mut b = 0;
        while b < TESTAMENTS[t].len() {
            let book = TESTAMENTS[t][b];
            let mut c = 0;
            while c < book.len() {
                chapters[index] = descriptor(book[c]);
                index += 1;
                c += 1;
            }
            b += 1;
        }
        t += 1;
    }
    chapters
};

impl Chapter {
    /// Execute the same transitions in canonical order, discarding earlier traces.
    pub fn execute(self) -> Execution {
        let mut world = World::default();
        let mut sink = Trace::silent();
        for chapter in CHAPTERS {
            if chapter.book == self.book && chapter.number == self.number {
                let mut trace = Trace::default();
                (chapter.run)(&mut world, &mut trace);
                return Execution { world, trace };
            }
            (chapter.run)(&mut world, &mut sink);
        }
        unreachable!("chapters originate in the canonical registry")
    }

    pub fn render(self) -> String {
        let mut out = format!("{} {} — {}\n", self.book, self.number, self.title);
        for entry in self.execute().trace.entries() {
            writeln!(
                out,
                "{}:{:02} {}",
                self.number,
                entry.verse,
                entry.line.replace('\n', "\n     ")
            )
            .unwrap();
        }
        out
    }
}

/// The world after the requested chapter and that chapter's presentation trace.
#[derive(Debug)]
pub struct Execution {
    pub world: World,
    pub trace: Trace,
}

impl fmt::Display for Chapter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {} — {}", self.book, self.number, self.title)
    }
}

#[test]
fn all_implemented_chapters_execute_and_cover_their_verse_numbers() {
    for chapter in CHAPTERS {
        let trace = chapter.execute().trace;
        assert_eq!(
            trace
                .entries()
                .iter()
                .map(|line| line.verse)
                .collect::<Vec<_>>(),
            (1..=chapter.verses).collect::<Vec<_>>(),
            "{chapter}"
        );
        assert!(
            trace
                .entries()
                .iter()
                .all(|entry| !entry.line.trim().is_empty()),
            "{chapter}"
        );
    }
}

#[test]
fn sequential_execution_and_random_access_reach_the_same_world() {
    let mut world = World::default();
    for chapter in CHAPTERS {
        let mut trace = Trace::default();
        (chapter.run)(&mut world, &mut trace);
        let replayed = chapter.execute();
        assert_eq!(replayed.world, world, "state differs at {chapter}");
        assert_eq!(replayed.trace, trace, "trace differs at {chapter}");
    }
}
