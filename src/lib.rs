//! Full canonical order and replay over chapter definitions from both testaments.
use std::fmt::{self, Write};

pub use bible_core::{
    ArkStage, Entry, Heir, Life, PassageKind, PassageSpan, Person, Structure, TabletState, Trace,
    Tree, World,
};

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
pub use bible_core::{abraham, acts_state, flood, harvest};
pub use bible_core::{passion, poetry, references, sinai_cases};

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

/// Locate a chapter by its canonical book name, ignoring ASCII case.
pub fn chapter(book: &str, number: u16) -> Option<Chapter> {
    chapter_index(book, number).map(|index| CHAPTERS[index])
}

fn chapter_index(book: &str, number: u16) -> Option<usize> {
    let within_book = usize::from(number.checked_sub(1)?);
    let mut offset = 0;
    for chapters in TESTAMENTS.into_iter().flatten() {
        if chapters[0].book.eq_ignore_ascii_case(book) {
            return (within_book < chapters.len()).then_some(offset + within_book);
        }
        offset += chapters.len();
    }
    None
}

/// A single canonical timeline. Forward access reuses the existing world;
/// independent and backward access may reuse an immutable canonical prefix.
/// Earlier chapters still apply their transitions, but do not render a trace.
#[derive(Default)]
pub struct Replay {
    world: World,
    next: usize,
}

impl Replay {
    pub fn world(&self) -> &World {
        &self.world
    }

    /// Return the next chapter and its trace, leaving the world at its end.
    pub fn advance(&mut self) -> Option<(Chapter, Trace)> {
        let chapter = *CHAPTERS.get(self.next)?;
        let mut trace = Trace::default();
        self.step(&mut trace);
        Some((chapter, trace))
    }

    /// Return the requested trace. An unknown reference does not change state.
    pub fn seek(&mut self, book: &str, number: u16) -> Option<Trace> {
        Some(self.seek_index(chapter_index(book, number)?))
    }

    fn step(&mut self, trace: &mut Trace) {
        (CHAPTERS[self.next].run)(&mut self.world, trace);
        self.next += 1;
    }

    fn skip_to(&mut self, index: usize) {
        let mut sink = Trace::silent();
        while self.next < index {
            self.step(&mut sink);
        }
    }

    fn seek_index(&mut self, index: usize) -> Trace {
        if index < self.next {
            *self = Self::default();
        }
        // Genesis builds the family trees inherited by every later book.
        // Keep one shared snapshot; no cache on advance or within Genesis.
        const AFTER_GENESIS: usize = TESTAMENTS[0][0].len();
        if self.next == 0 && index >= AFTER_GENESIS {
            static GENESIS: std::sync::LazyLock<World> = std::sync::LazyLock::new(|| {
                let mut prefix = Replay::default();
                prefix.skip_to(AFTER_GENESIS);
                prefix.world
            });
            self.world = GENESIS.clone();
            self.next = AFTER_GENESIS;
        }
        self.skip_to(index);
        let mut trace = Trace::default();
        self.step(&mut trace);
        trace
    }
}

impl Chapter {
    /// Execute the same transitions in canonical order, discarding earlier traces.
    pub fn execute(self) -> Execution {
        let mut replay = Replay::default();
        let trace = replay
            .seek(self.book, self.number)
            .expect("chapters originate in the canonical registry");
        Execution {
            world: replay.world,
            trace,
        }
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
    let mut replay = Replay::default();
    while let Some((chapter, trace)) = replay.advance() {
        assert!(
            trace
                .entries()
                .iter()
                .map(|line| line.verse)
                .eq(1..=chapter.verses),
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
    let mut sequential = Replay::default();
    let mut random = Replay::default();
    let mut index = 0;
    while let Some((chapter, trace)) = sequential.advance() {
        let replayed = chapter.execute();
        assert_eq!(
            replayed.world,
            *sequential.world(),
            "state differs at {chapter}"
        );
        assert_eq!(replayed.trace, trace, "trace differs at {chapter}");
        assert_eq!(chapter_index(chapter.book, chapter.number), Some(index));
        if chapter.number == 1 || index % 113 == 0 {
            assert_eq!(random.seek(chapter.book, chapter.number), Some(trace));
            assert_eq!(random.world(), sequential.world());
        }
        index += 1;
    }
    assert_eq!(index, 1189);
    assert_eq!(TESTAMENTS[0].len(), 39);
    assert_eq!(TESTAMENTS[1].len(), 27);
}

#[test]
fn rewinding_and_invalid_refs_keep_replay_deterministic() {
    let mut replay = Replay::default();
    for (book, number) in [
        ("Revelation", 22),
        ("Genesis", 46),
        ("Matthew", 1),
        ("Matthew", 1),
    ] {
        let once = chapter(book, number).unwrap().execute();
        assert_eq!(replay.seek(book, number), Some(once.trace));
        assert_eq!(*replay.world(), once.world);
        assert_eq!(replay.seek(book, 0), None);
        assert_eq!(replay.seek("not a book", 1), None);
        assert_eq!(*replay.world(), once.world);
    }
}

#[test]
fn standalone_worlds_do_not_share_mutations_at_the_genesis_boundary() {
    let exodus = chapter("Exodus", 1).unwrap();
    let mut first = exodus.execute();
    first.world.person_mut("Joseph").assets.insert("test-only");
    let second = exodus.execute();
    assert!(
        !second
            .world
            .person("Joseph")
            .unwrap()
            .assets
            .contains("test-only")
    );
    assert_eq!(first.trace, second.trace);
}
