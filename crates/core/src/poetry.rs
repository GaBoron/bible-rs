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
