//! Acrostic headings index stanzas, not merely individual verse strings.

use crate::Trace;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HebrewLetter {
    Aleph,
    Beth,
    Gimel,
    Daleth,
    He,
    Vav,
    Zayin,
    Heth,
    Teth,
    Yodh,
    Kaph,
    Lamedh,
    Mem,
    Nun,
    Samekh,
    Ayin,
    Pe,
    Tzadhe,
    Qoph,
    Resh,
    SinAndShin,
    Tav,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StanzaSpan {
    pub letter: HebrewLetter,
    pub first_verse: u16,
    pub last_verse: u16,
}

/// `N` is the verse count per stanza in the source, not a number inferred
/// from a whitespace split or from the first letters of the English text.
pub struct AcrosticStanza<const N: usize> {
    pub letter: HebrewLetter,
    pub verses: [&'static str; N],
}

pub fn trace_acrostic<const N: usize>(stanzas: &[AcrosticStanza<N>], trace: &mut Trace) {
    if trace.silent {
        return;
    }
    let mut verse = 0;
    for stanza in stanzas {
        let first_verse = verse + 1;
        for line in stanza.verses {
            verse += 1;
            trace.note(verse, line);
        }
        trace.stanzas.push(StanzaSpan {
            letter: stanza.letter,
            first_verse,
            last_verse: verse,
        });
    }
}

/// An English edition's line layout, not a claim about the Hebrew metre.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Indentation {
    Main,
    Continuation,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PoemLine {
    pub text: &'static str,
    pub indentation: Indentation,
    pub break_before: bool,
}

impl PoemLine {
    pub const fn main(text: &'static str, break_before: bool) -> Self {
        Self {
            text,
            indentation: Indentation::Main,
            break_before,
        }
    }

    pub const fn continuation(text: &'static str, break_before: bool) -> Self {
        Self {
            text,
            indentation: Indentation::Continuation,
            break_before,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PoemVerse {
    pub number: u16,
    pub lines: &'static [PoemLine],
}

impl PoemVerse {
    /// Groups a main line with its following indented continuation lines.
    /// This is a layout-derived group, not a claim that every pair is synonymous.
    pub fn line_groups(&self) -> impl Iterator<Item = &'static [PoemLine]> {
        let mut remaining = self.lines;
        std::iter::from_fn(move || {
            if remaining.is_empty() {
                return None;
            }
            let end = remaining
                .iter()
                .skip(1)
                .position(|line| line.break_before || line.indentation == Indentation::Main)
                .map_or(remaining.len(), |next| next + 1);
            let (group, tail) = remaining.split_at(end);
            remaining = tail;
            Some(group)
        })
    }
}

/// Retain the old one-line-per-verse rendering and separately expose the layout.
pub fn trace_poem(verses: &'static [PoemVerse], trace: &mut Trace) {
    if trace.silent {
        return;
    }
    trace.poem = verses;
    for verse in verses {
        let mut words = String::new();
        for line in verse.lines {
            if !words.is_empty() {
                words.push(' ');
            }
            words.push_str(line.text);
        }
        trace.note(verse.number, words);
    }
}
