//! A deterministic, verse-indexed adaptation. Runtime state is interpretation, not scripture.

use std::fmt::{self, Write};

mod genesis;

/// One source verse and the event or speech associated with it.
#[derive(Debug)]
pub struct Entry {
    pub verse: u16,
    pub line: String,
}

/// Readable execution trace; scenes write entries as they run.
#[derive(Default, Debug)]
pub struct Trace(Vec<Entry>);

impl Trace {
    pub fn note(&mut self, verse: u16, line: impl Into<String>) {
        self.0.push(Entry {
            verse,
            line: line.into(),
        });
    }

    pub fn entries(&self) -> &[Entry] {
        &self.0
    }
}

#[derive(Clone, Copy)]
pub struct Chapter {
    pub book: &'static str,
    pub number: u16,
    pub title: &'static str,
    pub verses: u16,
    pub run: fn() -> Trace,
}

pub static CHAPTERS: &[Chapter] = genesis::CHAPTERS;

impl Chapter {
    pub fn render(self) -> String {
        let mut out = format!("{} {} — {}\n", self.book, self.number, self.title);
        for entry in (self.run)().entries() {
            writeln!(out, "{}:{:02} {}", self.number, entry.verse, entry.line).unwrap();
        }
        out
    }
}

impl fmt::Display for Chapter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {} — {}", self.book, self.number, self.title)
    }
}

#[test]
fn all_implemented_chapters_execute_and_cover_their_verse_numbers() {
    for chapter in CHAPTERS {
        let trace = (chapter.run)();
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
