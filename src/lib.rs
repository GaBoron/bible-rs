//! A deterministic, verse-indexed adaptation. Runtime state is interpretation, not scripture.

use std::fmt::{self, Write};

mod deuteronomy;
pub use deuteronomy::state as deuteronomic;
mod joshua;
pub use joshua::state as joshua_state;
mod judges;
pub use judges::state as judges_state;
mod ruth;
pub use ruth::state as ruth_state;
mod samuel1;
pub use samuel1::state as samuel1_state;
mod samuel2;
pub use samuel2::state as samuel2_state;
mod kings1;
pub use kings1::state as kings1_state;
mod kings2;
pub use kings2::state as kings2_state;
mod chronicles1;
pub use chronicles1::state as chronicles1_state;
mod chronicles2;
pub use chronicles2::state as chronicles2_state;
mod ezra;
pub use ezra::state as ezra_state;
mod nehemiah;
pub use nehemiah::state as nehemiah_state;
mod esther;
pub use esther::state as esther_state;
mod job;
pub use job::state as job_state;
mod ecclesiastes;
mod isaiah;
pub use isaiah::state as isaiah_state;
mod jeremiah;
pub use jeremiah::state as jeremiah_state;
mod ezekiel;
pub use ezekiel::state as ezekiel_state;
mod daniel;
pub use daniel::state as daniel_state;
mod hosea;
pub use hosea::state as hosea_state;
mod amos;
pub use amos::state as amos_state;
mod jonah;
pub use jonah::state as jonah_state;
mod haggai;
pub use haggai::state as haggai_state;
mod zechariah;
pub use zechariah::state as zechariah_state;
mod matthew;
pub use matthew::state as matthew_state;
mod mark;
pub use mark::state as mark_state;
mod luke;
pub use luke::state as luke_state;
mod john;
pub use john::state as john_state;
mod acts;
pub use acts::state as acts_state;
mod colossians;
mod corinthians1;
mod corinthians2;
mod ephesians;
mod philemon;
pub use philemon::state as philemon_state;
mod revelation;
pub use revelation::state as revelation_state;
mod exodus;
mod galatians;
mod genesis;
mod habakkuk;
mod hebrews;
mod james;
mod joel;
mod john1;
mod john2;
mod john3;
mod jude;
mod lamentations;
mod leviticus;
mod malachi;
mod micah;
mod nahum;
mod numbers;
mod obadiah;
mod peter1;
mod peter2;
mod philippians;
mod proverbs;
mod psalms;
mod romans;
mod song;
mod thessalonians1;
mod thessalonians2;
mod timothy1;
mod timothy2;
mod titus;
mod zephaniah;
pub use leviticus::state as levitical;
pub use numbers::state as wilderness;
mod literary;
pub use literary::{PassageKind, PassageSpan};
mod world;
pub use world::TabletState;
pub use world::{ArkStage, Heir, Life, Person, Structure, Tree, World};

/// One source verse and the event or speech associated with it.
#[derive(Debug)]
pub struct Entry {
    pub verse: u16,
    pub line: String,
}

/// Readable execution trace; scenes write entries as they run.
#[derive(Default, Debug)]
pub struct Trace {
    entries: Vec<Entry>,
    passages: Vec<PassageSpan>,
    silent: bool,
}

impl Trace {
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
    pub(crate) run: fn(&mut World, &mut Trace),
}

// Read order is canonical; replay never resets World at a book boundary.
const CHAPTER_COUNT: usize = genesis::CHAPTERS.len()
    + exodus::CHAPTERS.len()
    + leviticus::CHAPTERS.len()
    + numbers::CHAPTERS.len()
    + deuteronomy::CHAPTERS.len()
    + joshua::CHAPTERS.len()
    + judges::CHAPTERS.len()
    + ruth::CHAPTERS.len()
    + samuel1::CHAPTERS.len()
    + samuel2::CHAPTERS.len()
    + kings1::CHAPTERS.len()
    + kings2::CHAPTERS.len()
    + chronicles1::CHAPTERS.len()
    + chronicles2::CHAPTERS.len()
    + ezra::CHAPTERS.len()
    + nehemiah::CHAPTERS.len()
    + esther::CHAPTERS.len()
    + job::CHAPTERS.len()
    + psalms::CHAPTERS.len()
    + proverbs::CHAPTERS.len()
    + ecclesiastes::CHAPTERS.len()
    + song::CHAPTERS.len()
    + isaiah::CHAPTERS.len()
    + jeremiah::CHAPTERS.len()
    + lamentations::CHAPTERS.len()
    + ezekiel::CHAPTERS.len()
    + daniel::CHAPTERS.len()
    + hosea::CHAPTERS.len()
    + joel::CHAPTERS.len()
    + amos::CHAPTERS.len()
    + obadiah::CHAPTERS.len()
    + jonah::CHAPTERS.len()
    + micah::CHAPTERS.len()
    + nahum::CHAPTERS.len()
    + habakkuk::CHAPTERS.len()
    + zephaniah::CHAPTERS.len()
    + haggai::CHAPTERS.len()
    + zechariah::CHAPTERS.len()
    + malachi::CHAPTERS.len()
    + matthew::CHAPTERS.len()
    + mark::CHAPTERS.len()
    + luke::CHAPTERS.len()
    + john::CHAPTERS.len()
    + acts::CHAPTERS.len()
    + romans::CHAPTERS.len()
    + corinthians1::CHAPTERS.len()
    + corinthians2::CHAPTERS.len()
    + galatians::CHAPTERS.len()
    + ephesians::CHAPTERS.len()
    + philippians::CHAPTERS.len()
    + colossians::CHAPTERS.len()
    + thessalonians1::CHAPTERS.len()
    + thessalonians2::CHAPTERS.len()
    + timothy1::CHAPTERS.len()
    + timothy2::CHAPTERS.len()
    + titus::CHAPTERS.len()
    + philemon::CHAPTERS.len()
    + hebrews::CHAPTERS.len()
    + james::CHAPTERS.len()
    + peter1::CHAPTERS.len()
    + peter2::CHAPTERS.len()
    + john1::CHAPTERS.len()
    + john2::CHAPTERS.len()
    + john3::CHAPTERS.len()
    + jude::CHAPTERS.len()
    + revelation::CHAPTERS.len();
pub static CHAPTERS: &[Chapter] = &{
    let mut chapters = [genesis::CHAPTERS[0]; CHAPTER_COUNT];
    let mut i = 0;
    while i < genesis::CHAPTERS.len() {
        chapters[i] = genesis::CHAPTERS[i];
        i += 1;
    }
    let mut j = 0;
    while j < exodus::CHAPTERS.len() {
        chapters[i + j] = exodus::CHAPTERS[j];
        j += 1;
    }
    let mut k = 0;
    while k < leviticus::CHAPTERS.len() {
        chapters[i + j + k] = leviticus::CHAPTERS[k];
        k += 1;
    }
    let mut l = 0;
    while l < numbers::CHAPTERS.len() {
        chapters[i + j + k + l] = numbers::CHAPTERS[l];
        l += 1;
    }
    let mut m = 0;
    while m < deuteronomy::CHAPTERS.len() {
        chapters[i + j + k + l + m] = deuteronomy::CHAPTERS[m];
        m += 1;
    }
    let mut count_joshua = 0;
    while count_joshua < joshua::CHAPTERS.len() {
        chapters[i + j + k + l + m + count_joshua] = joshua::CHAPTERS[count_joshua];
        count_joshua += 1;
    }
    let mut count_judges = 0;
    while count_judges < judges::CHAPTERS.len() {
        chapters[i + j + k + l + m + count_joshua + count_judges] = judges::CHAPTERS[count_judges];
        count_judges += 1;
    }
    let mut count_ruth = 0;
    while count_ruth < ruth::CHAPTERS.len() {
        chapters[i + j + k + l + m + count_joshua + count_judges + count_ruth] =
            ruth::CHAPTERS[count_ruth];
        count_ruth += 1;
    }
    let mut count_samuel1 = 0;
    while count_samuel1 < samuel1::CHAPTERS.len() {
        chapters[i + j + k + l + m + count_joshua + count_judges + count_ruth + count_samuel1] =
            samuel1::CHAPTERS[count_samuel1];
        count_samuel1 += 1;
    }
    let mut count_samuel2 = 0;
    while count_samuel2 < samuel2::CHAPTERS.len() {
        chapters[i
            + j
            + k
            + l
            + m
            + count_joshua
            + count_judges
            + count_ruth
            + count_samuel1
            + count_samuel2] = samuel2::CHAPTERS[count_samuel2];
        count_samuel2 += 1;
    }
    let mut count_kings1 = 0;
    while count_kings1 < kings1::CHAPTERS.len() {
        chapters[i
            + j
            + k
            + l
            + m
            + count_joshua
            + count_judges
            + count_ruth
            + count_samuel1
            + count_samuel2
            + count_kings1] = kings1::CHAPTERS[count_kings1];
        count_kings1 += 1;
    }
    let mut count_kings2 = 0;
    while count_kings2 < kings2::CHAPTERS.len() {
        chapters[i
            + j
            + k
            + l
            + m
            + count_joshua
            + count_judges
            + count_ruth
            + count_samuel1
            + count_samuel2
            + count_kings1
            + count_kings2] = kings2::CHAPTERS[count_kings2];
        count_kings2 += 1;
    }
    let mut count_chronicles1 = 0;
    while count_chronicles1 < chronicles1::CHAPTERS.len() {
        chapters[i
            + j
            + k
            + l
            + m
            + count_joshua
            + count_judges
            + count_ruth
            + count_samuel1
            + count_samuel2
            + count_kings1
            + count_kings2
            + count_chronicles1] = chronicles1::CHAPTERS[count_chronicles1];
        count_chronicles1 += 1;
    }
    let mut count_chronicles2 = 0;
    while count_chronicles2 < chronicles2::CHAPTERS.len() {
        chapters[i
            + j
            + k
            + l
            + m
            + count_joshua
            + count_judges
            + count_ruth
            + count_samuel1
            + count_samuel2
            + count_kings1
            + count_kings2
            + count_chronicles1
            + count_chronicles2] = chronicles2::CHAPTERS[count_chronicles2];
        count_chronicles2 += 1;
    }
    let mut count_ezra = 0;
    while count_ezra < ezra::CHAPTERS.len() {
        chapters[i
            + j
            + k
            + l
            + m
            + count_joshua
            + count_judges
            + count_ruth
            + count_samuel1
            + count_samuel2
            + count_kings1
            + count_kings2
            + count_chronicles1
            + count_chronicles2
            + count_ezra] = ezra::CHAPTERS[count_ezra];
        count_ezra += 1;
    }
    let mut count_nehemiah = 0;
    while count_nehemiah < nehemiah::CHAPTERS.len() {
        chapters[i
            + j
            + k
            + l
            + m
            + count_joshua
            + count_judges
            + count_ruth
            + count_samuel1
            + count_samuel2
            + count_kings1
            + count_kings2
            + count_chronicles1
            + count_chronicles2
            + count_ezra
            + count_nehemiah] = nehemiah::CHAPTERS[count_nehemiah];
        count_nehemiah += 1;
    }
    let mut count_esther = 0;
    while count_esther < esther::CHAPTERS.len() {
        chapters[i
            + j
            + k
            + l
            + m
            + count_joshua
            + count_judges
            + count_ruth
            + count_samuel1
            + count_samuel2
            + count_kings1
            + count_kings2
            + count_chronicles1
            + count_chronicles2
            + count_ezra
            + count_nehemiah
            + count_esther] = esther::CHAPTERS[count_esther];
        count_esther += 1;
    }
    let mut count_job = 0;
    while count_job < job::CHAPTERS.len() {
        chapters[i
            + j
            + k
            + l
            + m
            + count_joshua
            + count_judges
            + count_ruth
            + count_samuel1
            + count_samuel2
            + count_kings1
            + count_kings2
            + count_chronicles1
            + count_chronicles2
            + count_ezra
            + count_nehemiah
            + count_esther
            + count_job] = job::CHAPTERS[count_job];
        count_job += 1;
    }
    let mut count_psalms = 0;
    while count_psalms < psalms::CHAPTERS.len() {
        chapters[i
            + j
            + k
            + l
            + m
            + count_joshua
            + count_judges
            + count_ruth
            + count_samuel1
            + count_samuel2
            + count_kings1
            + count_kings2
            + count_chronicles1
            + count_chronicles2
            + count_ezra
            + count_nehemiah
            + count_esther
            + count_job
            + count_psalms] = psalms::CHAPTERS[count_psalms];
        count_psalms += 1;
    }
    let mut count_proverbs = 0;
    while count_proverbs < proverbs::CHAPTERS.len() {
        chapters[i
            + j
            + k
            + l
            + m
            + count_joshua
            + count_judges
            + count_ruth
            + count_samuel1
            + count_samuel2
            + count_kings1
            + count_kings2
            + count_chronicles1
            + count_chronicles2
            + count_ezra
            + count_nehemiah
            + count_esther
            + count_job
            + count_psalms
            + count_proverbs] = proverbs::CHAPTERS[count_proverbs];
        count_proverbs += 1;
    }
    let mut count_ecclesiastes = 0;
    while count_ecclesiastes < ecclesiastes::CHAPTERS.len() {
        chapters[i
            + j
            + k
            + l
            + m
            + count_joshua
            + count_judges
            + count_ruth
            + count_samuel1
            + count_samuel2
            + count_kings1
            + count_kings2
            + count_chronicles1
            + count_chronicles2
            + count_ezra
            + count_nehemiah
            + count_esther
            + count_job
            + count_psalms
            + count_proverbs
            + count_ecclesiastes] = ecclesiastes::CHAPTERS[count_ecclesiastes];
        count_ecclesiastes += 1;
    }
    let mut count_song = 0;
    while count_song < song::CHAPTERS.len() {
        chapters[i
            + j
            + k
            + l
            + m
            + count_joshua
            + count_judges
            + count_ruth
            + count_samuel1
            + count_samuel2
            + count_kings1
            + count_kings2
            + count_chronicles1
            + count_chronicles2
            + count_ezra
            + count_nehemiah
            + count_esther
            + count_job
            + count_psalms
            + count_proverbs
            + count_ecclesiastes
            + count_song] = song::CHAPTERS[count_song];
        count_song += 1;
    }
    let mut count_isaiah = 0;
    while count_isaiah < isaiah::CHAPTERS.len() {
        chapters[i
            + j
            + k
            + l
            + m
            + count_joshua
            + count_judges
            + count_ruth
            + count_samuel1
            + count_samuel2
            + count_kings1
            + count_kings2
            + count_chronicles1
            + count_chronicles2
            + count_ezra
            + count_nehemiah
            + count_esther
            + count_job
            + count_psalms
            + count_proverbs
            + count_ecclesiastes
            + count_song
            + count_isaiah] = isaiah::CHAPTERS[count_isaiah];
        count_isaiah += 1;
    }
    let mut count_jeremiah = 0;
    while count_jeremiah < jeremiah::CHAPTERS.len() {
        chapters[i
            + j
            + k
            + l
            + m
            + count_joshua
            + count_judges
            + count_ruth
            + count_samuel1
            + count_samuel2
            + count_kings1
            + count_kings2
            + count_chronicles1
            + count_chronicles2
            + count_ezra
            + count_nehemiah
            + count_esther
            + count_job
            + count_psalms
            + count_proverbs
            + count_ecclesiastes
            + count_song
            + count_isaiah
            + count_jeremiah] = jeremiah::CHAPTERS[count_jeremiah];
        count_jeremiah += 1;
    }
    let mut count_lamentations = 0;
    while count_lamentations < lamentations::CHAPTERS.len() {
        chapters[i
            + j
            + k
            + l
            + m
            + count_joshua
            + count_judges
            + count_ruth
            + count_samuel1
            + count_samuel2
            + count_kings1
            + count_kings2
            + count_chronicles1
            + count_chronicles2
            + count_ezra
            + count_nehemiah
            + count_esther
            + count_job
            + count_psalms
            + count_proverbs
            + count_ecclesiastes
            + count_song
            + count_isaiah
            + count_jeremiah
            + count_lamentations] = lamentations::CHAPTERS[count_lamentations];
        count_lamentations += 1;
    }
    let mut count_ezekiel = 0;
    while count_ezekiel < ezekiel::CHAPTERS.len() {
        chapters[i
            + j
            + k
            + l
            + m
            + count_joshua
            + count_judges
            + count_ruth
            + count_samuel1
            + count_samuel2
            + count_kings1
            + count_kings2
            + count_chronicles1
            + count_chronicles2
            + count_ezra
            + count_nehemiah
            + count_esther
            + count_job
            + count_psalms
            + count_proverbs
            + count_ecclesiastes
            + count_song
            + count_isaiah
            + count_jeremiah
            + count_lamentations
            + count_ezekiel] = ezekiel::CHAPTERS[count_ezekiel];
        count_ezekiel += 1;
    }
    let mut count_daniel = 0;
    while count_daniel < daniel::CHAPTERS.len() {
        chapters[i
            + j
            + k
            + l
            + m
            + count_joshua
            + count_judges
            + count_ruth
            + count_samuel1
            + count_samuel2
            + count_kings1
            + count_kings2
            + count_chronicles1
            + count_chronicles2
            + count_ezra
            + count_nehemiah
            + count_esther
            + count_job
            + count_psalms
            + count_proverbs
            + count_ecclesiastes
            + count_song
            + count_isaiah
            + count_jeremiah
            + count_lamentations
            + count_ezekiel
            + count_daniel] = daniel::CHAPTERS[count_daniel];
        count_daniel += 1;
    }
    let mut count_hosea = 0;
    while count_hosea < hosea::CHAPTERS.len() {
        chapters[i
            + j
            + k
            + l
            + m
            + count_joshua
            + count_judges
            + count_ruth
            + count_samuel1
            + count_samuel2
            + count_kings1
            + count_kings2
            + count_chronicles1
            + count_chronicles2
            + count_ezra
            + count_nehemiah
            + count_esther
            + count_job
            + count_psalms
            + count_proverbs
            + count_ecclesiastes
            + count_song
            + count_isaiah
            + count_jeremiah
            + count_lamentations
            + count_ezekiel
            + count_daniel
            + count_hosea] = hosea::CHAPTERS[count_hosea];
        count_hosea += 1;
    }
    let mut count_joel = 0;
    while count_joel < joel::CHAPTERS.len() {
        chapters[i
            + j
            + k
            + l
            + m
            + count_joshua
            + count_judges
            + count_ruth
            + count_samuel1
            + count_samuel2
            + count_kings1
            + count_kings2
            + count_chronicles1
            + count_chronicles2
            + count_ezra
            + count_nehemiah
            + count_esther
            + count_job
            + count_psalms
            + count_proverbs
            + count_ecclesiastes
            + count_song
            + count_isaiah
            + count_jeremiah
            + count_lamentations
            + count_ezekiel
            + count_daniel
            + count_hosea
            + count_joel] = joel::CHAPTERS[count_joel];
        count_joel += 1;
    }
    let mut count_amos = 0;
    while count_amos < amos::CHAPTERS.len() {
        chapters[i
            + j
            + k
            + l
            + m
            + count_joshua
            + count_judges
            + count_ruth
            + count_samuel1
            + count_samuel2
            + count_kings1
            + count_kings2
            + count_chronicles1
            + count_chronicles2
            + count_ezra
            + count_nehemiah
            + count_esther
            + count_job
            + count_psalms
            + count_proverbs
            + count_ecclesiastes
            + count_song
            + count_isaiah
            + count_jeremiah
            + count_lamentations
            + count_ezekiel
            + count_daniel
            + count_hosea
            + count_joel
            + count_amos] = amos::CHAPTERS[count_amos];
        count_amos += 1;
    }
    let mut count_obadiah = 0;
    while count_obadiah < obadiah::CHAPTERS.len() {
        chapters[i
            + j
            + k
            + l
            + m
            + count_joshua
            + count_judges
            + count_ruth
            + count_samuel1
            + count_samuel2
            + count_kings1
            + count_kings2
            + count_chronicles1
            + count_chronicles2
            + count_ezra
            + count_nehemiah
            + count_esther
            + count_job
            + count_psalms
            + count_proverbs
            + count_ecclesiastes
            + count_song
            + count_isaiah
            + count_jeremiah
            + count_lamentations
            + count_ezekiel
            + count_daniel
            + count_hosea
            + count_joel
            + count_amos
            + count_obadiah] = obadiah::CHAPTERS[count_obadiah];
        count_obadiah += 1;
    }
    let mut count_jonah = 0;
    while count_jonah < jonah::CHAPTERS.len() {
        chapters[i
            + j
            + k
            + l
            + m
            + count_joshua
            + count_judges
            + count_ruth
            + count_samuel1
            + count_samuel2
            + count_kings1
            + count_kings2
            + count_chronicles1
            + count_chronicles2
            + count_ezra
            + count_nehemiah
            + count_esther
            + count_job
            + count_psalms
            + count_proverbs
            + count_ecclesiastes
            + count_song
            + count_isaiah
            + count_jeremiah
            + count_lamentations
            + count_ezekiel
            + count_daniel
            + count_hosea
            + count_joel
            + count_amos
            + count_obadiah
            + count_jonah] = jonah::CHAPTERS[count_jonah];
        count_jonah += 1;
    }
    let mut count_micah = 0;
    while count_micah < micah::CHAPTERS.len() {
        chapters[i
            + j
            + k
            + l
            + m
            + count_joshua
            + count_judges
            + count_ruth
            + count_samuel1
            + count_samuel2
            + count_kings1
            + count_kings2
            + count_chronicles1
            + count_chronicles2
            + count_ezra
            + count_nehemiah
            + count_esther
            + count_job
            + count_psalms
            + count_proverbs
            + count_ecclesiastes
            + count_song
            + count_isaiah
            + count_jeremiah
            + count_lamentations
            + count_ezekiel
            + count_daniel
            + count_hosea
            + count_joel
            + count_amos
            + count_obadiah
            + count_jonah
            + count_micah] = micah::CHAPTERS[count_micah];
        count_micah += 1;
    }
    let mut count_nahum = 0;
    while count_nahum < nahum::CHAPTERS.len() {
        chapters[i
            + j
            + k
            + l
            + m
            + count_joshua
            + count_judges
            + count_ruth
            + count_samuel1
            + count_samuel2
            + count_kings1
            + count_kings2
            + count_chronicles1
            + count_chronicles2
            + count_ezra
            + count_nehemiah
            + count_esther
            + count_job
            + count_psalms
            + count_proverbs
            + count_ecclesiastes
            + count_song
            + count_isaiah
            + count_jeremiah
            + count_lamentations
            + count_ezekiel
            + count_daniel
            + count_hosea
            + count_joel
            + count_amos
            + count_obadiah
            + count_jonah
            + count_micah
            + count_nahum] = nahum::CHAPTERS[count_nahum];
        count_nahum += 1;
    }
    let mut count_habakkuk = 0;
    while count_habakkuk < habakkuk::CHAPTERS.len() {
        chapters[i
            + j
            + k
            + l
            + m
            + count_joshua
            + count_judges
            + count_ruth
            + count_samuel1
            + count_samuel2
            + count_kings1
            + count_kings2
            + count_chronicles1
            + count_chronicles2
            + count_ezra
            + count_nehemiah
            + count_esther
            + count_job
            + count_psalms
            + count_proverbs
            + count_ecclesiastes
            + count_song
            + count_isaiah
            + count_jeremiah
            + count_lamentations
            + count_ezekiel
            + count_daniel
            + count_hosea
            + count_joel
            + count_amos
            + count_obadiah
            + count_jonah
            + count_micah
            + count_nahum
            + count_habakkuk] = habakkuk::CHAPTERS[count_habakkuk];
        count_habakkuk += 1;
    }
    let mut count_zephaniah = 0;
    while count_zephaniah < zephaniah::CHAPTERS.len() {
        chapters[i
            + j
            + k
            + l
            + m
            + count_joshua
            + count_judges
            + count_ruth
            + count_samuel1
            + count_samuel2
            + count_kings1
            + count_kings2
            + count_chronicles1
            + count_chronicles2
            + count_ezra
            + count_nehemiah
            + count_esther
            + count_job
            + count_psalms
            + count_proverbs
            + count_ecclesiastes
            + count_song
            + count_isaiah
            + count_jeremiah
            + count_lamentations
            + count_ezekiel
            + count_daniel
            + count_hosea
            + count_joel
            + count_amos
            + count_obadiah
            + count_jonah
            + count_micah
            + count_nahum
            + count_habakkuk
            + count_zephaniah] = zephaniah::CHAPTERS[count_zephaniah];
        count_zephaniah += 1;
    }
    let mut count_haggai = 0;
    while count_haggai < haggai::CHAPTERS.len() {
        chapters[i
            + j
            + k
            + l
            + m
            + count_joshua
            + count_judges
            + count_ruth
            + count_samuel1
            + count_samuel2
            + count_kings1
            + count_kings2
            + count_chronicles1
            + count_chronicles2
            + count_ezra
            + count_nehemiah
            + count_esther
            + count_job
            + count_psalms
            + count_proverbs
            + count_ecclesiastes
            + count_song
            + count_isaiah
            + count_jeremiah
            + count_lamentations
            + count_ezekiel
            + count_daniel
            + count_hosea
            + count_joel
            + count_amos
            + count_obadiah
            + count_jonah
            + count_micah
            + count_nahum
            + count_habakkuk
            + count_zephaniah
            + count_haggai] = haggai::CHAPTERS[count_haggai];
        count_haggai += 1;
    }
    let mut count_zechariah = 0;
    while count_zechariah < zechariah::CHAPTERS.len() {
        chapters[i
            + j
            + k
            + l
            + m
            + count_joshua
            + count_judges
            + count_ruth
            + count_samuel1
            + count_samuel2
            + count_kings1
            + count_kings2
            + count_chronicles1
            + count_chronicles2
            + count_ezra
            + count_nehemiah
            + count_esther
            + count_job
            + count_psalms
            + count_proverbs
            + count_ecclesiastes
            + count_song
            + count_isaiah
            + count_jeremiah
            + count_lamentations
            + count_ezekiel
            + count_daniel
            + count_hosea
            + count_joel
            + count_amos
            + count_obadiah
            + count_jonah
            + count_micah
            + count_nahum
            + count_habakkuk
            + count_zephaniah
            + count_haggai
            + count_zechariah] = zechariah::CHAPTERS[count_zechariah];
        count_zechariah += 1;
    }
    let mut count_malachi = 0;
    while count_malachi < malachi::CHAPTERS.len() {
        chapters[i
            + j
            + k
            + l
            + m
            + count_joshua
            + count_judges
            + count_ruth
            + count_samuel1
            + count_samuel2
            + count_kings1
            + count_kings2
            + count_chronicles1
            + count_chronicles2
            + count_ezra
            + count_nehemiah
            + count_esther
            + count_job
            + count_psalms
            + count_proverbs
            + count_ecclesiastes
            + count_song
            + count_isaiah
            + count_jeremiah
            + count_lamentations
            + count_ezekiel
            + count_daniel
            + count_hosea
            + count_joel
            + count_amos
            + count_obadiah
            + count_jonah
            + count_micah
            + count_nahum
            + count_habakkuk
            + count_zephaniah
            + count_haggai
            + count_zechariah
            + count_malachi] = malachi::CHAPTERS[count_malachi];
        count_malachi += 1;
    }
    let mut count_matthew = 0;
    while count_matthew < matthew::CHAPTERS.len() {
        chapters[i
            + j
            + k
            + l
            + m
            + count_joshua
            + count_judges
            + count_ruth
            + count_samuel1
            + count_samuel2
            + count_kings1
            + count_kings2
            + count_chronicles1
            + count_chronicles2
            + count_ezra
            + count_nehemiah
            + count_esther
            + count_job
            + count_psalms
            + count_proverbs
            + count_ecclesiastes
            + count_song
            + count_isaiah
            + count_jeremiah
            + count_lamentations
            + count_ezekiel
            + count_daniel
            + count_hosea
            + count_joel
            + count_amos
            + count_obadiah
            + count_jonah
            + count_micah
            + count_nahum
            + count_habakkuk
            + count_zephaniah
            + count_haggai
            + count_zechariah
            + count_malachi
            + count_matthew] = matthew::CHAPTERS[count_matthew];
        count_matthew += 1;
    }
    let mut count_mark = 0;
    while count_mark < mark::CHAPTERS.len() {
        chapters[i
            + j
            + k
            + l
            + m
            + count_joshua
            + count_judges
            + count_ruth
            + count_samuel1
            + count_samuel2
            + count_kings1
            + count_kings2
            + count_chronicles1
            + count_chronicles2
            + count_ezra
            + count_nehemiah
            + count_esther
            + count_job
            + count_psalms
            + count_proverbs
            + count_ecclesiastes
            + count_song
            + count_isaiah
            + count_jeremiah
            + count_lamentations
            + count_ezekiel
            + count_daniel
            + count_hosea
            + count_joel
            + count_amos
            + count_obadiah
            + count_jonah
            + count_micah
            + count_nahum
            + count_habakkuk
            + count_zephaniah
            + count_haggai
            + count_zechariah
            + count_malachi
            + count_matthew
            + count_mark] = mark::CHAPTERS[count_mark];
        count_mark += 1;
    }
    let mut count_luke = 0;
    while count_luke < luke::CHAPTERS.len() {
        chapters[i
            + j
            + k
            + l
            + m
            + count_joshua
            + count_judges
            + count_ruth
            + count_samuel1
            + count_samuel2
            + count_kings1
            + count_kings2
            + count_chronicles1
            + count_chronicles2
            + count_ezra
            + count_nehemiah
            + count_esther
            + count_job
            + count_psalms
            + count_proverbs
            + count_ecclesiastes
            + count_song
            + count_isaiah
            + count_jeremiah
            + count_lamentations
            + count_ezekiel
            + count_daniel
            + count_hosea
            + count_joel
            + count_amos
            + count_obadiah
            + count_jonah
            + count_micah
            + count_nahum
            + count_habakkuk
            + count_zephaniah
            + count_haggai
            + count_zechariah
            + count_malachi
            + count_matthew
            + count_mark
            + count_luke] = luke::CHAPTERS[count_luke];
        count_luke += 1;
    }
    let mut count_john = 0;
    while count_john < john::CHAPTERS.len() {
        chapters[i
            + j
            + k
            + l
            + m
            + count_joshua
            + count_judges
            + count_ruth
            + count_samuel1
            + count_samuel2
            + count_kings1
            + count_kings2
            + count_chronicles1
            + count_chronicles2
            + count_ezra
            + count_nehemiah
            + count_esther
            + count_job
            + count_psalms
            + count_proverbs
            + count_ecclesiastes
            + count_song
            + count_isaiah
            + count_jeremiah
            + count_lamentations
            + count_ezekiel
            + count_daniel
            + count_hosea
            + count_joel
            + count_amos
            + count_obadiah
            + count_jonah
            + count_micah
            + count_nahum
            + count_habakkuk
            + count_zephaniah
            + count_haggai
            + count_zechariah
            + count_malachi
            + count_matthew
            + count_mark
            + count_luke
            + count_john] = john::CHAPTERS[count_john];
        count_john += 1;
    }
    let mut count_acts = 0;
    while count_acts < acts::CHAPTERS.len() {
        chapters[i
            + j
            + k
            + l
            + m
            + count_joshua
            + count_judges
            + count_ruth
            + count_samuel1
            + count_samuel2
            + count_kings1
            + count_kings2
            + count_chronicles1
            + count_chronicles2
            + count_ezra
            + count_nehemiah
            + count_esther
            + count_job
            + count_psalms
            + count_proverbs
            + count_ecclesiastes
            + count_song
            + count_isaiah
            + count_jeremiah
            + count_lamentations
            + count_ezekiel
            + count_daniel
            + count_hosea
            + count_joel
            + count_amos
            + count_obadiah
            + count_jonah
            + count_micah
            + count_nahum
            + count_habakkuk
            + count_zephaniah
            + count_haggai
            + count_zechariah
            + count_malachi
            + count_matthew
            + count_mark
            + count_luke
            + count_john
            + count_acts] = acts::CHAPTERS[count_acts];
        count_acts += 1;
    }
    let mut count_romans = 0;
    while count_romans < romans::CHAPTERS.len() {
        chapters[i
            + j
            + k
            + l
            + m
            + count_joshua
            + count_judges
            + count_ruth
            + count_samuel1
            + count_samuel2
            + count_kings1
            + count_kings2
            + count_chronicles1
            + count_chronicles2
            + count_ezra
            + count_nehemiah
            + count_esther
            + count_job
            + count_psalms
            + count_proverbs
            + count_ecclesiastes
            + count_song
            + count_isaiah
            + count_jeremiah
            + count_lamentations
            + count_ezekiel
            + count_daniel
            + count_hosea
            + count_joel
            + count_amos
            + count_obadiah
            + count_jonah
            + count_micah
            + count_nahum
            + count_habakkuk
            + count_zephaniah
            + count_haggai
            + count_zechariah
            + count_malachi
            + count_matthew
            + count_mark
            + count_luke
            + count_john
            + count_acts
            + count_romans] = romans::CHAPTERS[count_romans];
        count_romans += 1;
    }
    let mut count_corinthians1 = 0;
    while count_corinthians1 < corinthians1::CHAPTERS.len() {
        chapters[i
            + j
            + k
            + l
            + m
            + count_joshua
            + count_judges
            + count_ruth
            + count_samuel1
            + count_samuel2
            + count_kings1
            + count_kings2
            + count_chronicles1
            + count_chronicles2
            + count_ezra
            + count_nehemiah
            + count_esther
            + count_job
            + count_psalms
            + count_proverbs
            + count_ecclesiastes
            + count_song
            + count_isaiah
            + count_jeremiah
            + count_lamentations
            + count_ezekiel
            + count_daniel
            + count_hosea
            + count_joel
            + count_amos
            + count_obadiah
            + count_jonah
            + count_micah
            + count_nahum
            + count_habakkuk
            + count_zephaniah
            + count_haggai
            + count_zechariah
            + count_malachi
            + count_matthew
            + count_mark
            + count_luke
            + count_john
            + count_acts
            + count_romans
            + count_corinthians1] = corinthians1::CHAPTERS[count_corinthians1];
        count_corinthians1 += 1;
    }
    let mut count_corinthians2 = 0;
    while count_corinthians2 < corinthians2::CHAPTERS.len() {
        chapters[i
            + j
            + k
            + l
            + m
            + count_joshua
            + count_judges
            + count_ruth
            + count_samuel1
            + count_samuel2
            + count_kings1
            + count_kings2
            + count_chronicles1
            + count_chronicles2
            + count_ezra
            + count_nehemiah
            + count_esther
            + count_job
            + count_psalms
            + count_proverbs
            + count_ecclesiastes
            + count_song
            + count_isaiah
            + count_jeremiah
            + count_lamentations
            + count_ezekiel
            + count_daniel
            + count_hosea
            + count_joel
            + count_amos
            + count_obadiah
            + count_jonah
            + count_micah
            + count_nahum
            + count_habakkuk
            + count_zephaniah
            + count_haggai
            + count_zechariah
            + count_malachi
            + count_matthew
            + count_mark
            + count_luke
            + count_john
            + count_acts
            + count_romans
            + count_corinthians1
            + count_corinthians2] = corinthians2::CHAPTERS[count_corinthians2];
        count_corinthians2 += 1;
    }
    let mut count_galatians = 0;
    while count_galatians < galatians::CHAPTERS.len() {
        chapters[i
            + j
            + k
            + l
            + m
            + count_joshua
            + count_judges
            + count_ruth
            + count_samuel1
            + count_samuel2
            + count_kings1
            + count_kings2
            + count_chronicles1
            + count_chronicles2
            + count_ezra
            + count_nehemiah
            + count_esther
            + count_job
            + count_psalms
            + count_proverbs
            + count_ecclesiastes
            + count_song
            + count_isaiah
            + count_jeremiah
            + count_lamentations
            + count_ezekiel
            + count_daniel
            + count_hosea
            + count_joel
            + count_amos
            + count_obadiah
            + count_jonah
            + count_micah
            + count_nahum
            + count_habakkuk
            + count_zephaniah
            + count_haggai
            + count_zechariah
            + count_malachi
            + count_matthew
            + count_mark
            + count_luke
            + count_john
            + count_acts
            + count_romans
            + count_corinthians1
            + count_corinthians2
            + count_galatians] = galatians::CHAPTERS[count_galatians];
        count_galatians += 1;
    }
    let mut count_ephesians = 0;
    while count_ephesians < ephesians::CHAPTERS.len() {
        chapters[i
            + j
            + k
            + l
            + m
            + count_joshua
            + count_judges
            + count_ruth
            + count_samuel1
            + count_samuel2
            + count_kings1
            + count_kings2
            + count_chronicles1
            + count_chronicles2
            + count_ezra
            + count_nehemiah
            + count_esther
            + count_job
            + count_psalms
            + count_proverbs
            + count_ecclesiastes
            + count_song
            + count_isaiah
            + count_jeremiah
            + count_lamentations
            + count_ezekiel
            + count_daniel
            + count_hosea
            + count_joel
            + count_amos
            + count_obadiah
            + count_jonah
            + count_micah
            + count_nahum
            + count_habakkuk
            + count_zephaniah
            + count_haggai
            + count_zechariah
            + count_malachi
            + count_matthew
            + count_mark
            + count_luke
            + count_john
            + count_acts
            + count_romans
            + count_corinthians1
            + count_corinthians2
            + count_galatians
            + count_ephesians] = ephesians::CHAPTERS[count_ephesians];
        count_ephesians += 1;
    }
    let mut count_philippians = 0;
    while count_philippians < philippians::CHAPTERS.len() {
        chapters[i
            + j
            + k
            + l
            + m
            + count_joshua
            + count_judges
            + count_ruth
            + count_samuel1
            + count_samuel2
            + count_kings1
            + count_kings2
            + count_chronicles1
            + count_chronicles2
            + count_ezra
            + count_nehemiah
            + count_esther
            + count_job
            + count_psalms
            + count_proverbs
            + count_ecclesiastes
            + count_song
            + count_isaiah
            + count_jeremiah
            + count_lamentations
            + count_ezekiel
            + count_daniel
            + count_hosea
            + count_joel
            + count_amos
            + count_obadiah
            + count_jonah
            + count_micah
            + count_nahum
            + count_habakkuk
            + count_zephaniah
            + count_haggai
            + count_zechariah
            + count_malachi
            + count_matthew
            + count_mark
            + count_luke
            + count_john
            + count_acts
            + count_romans
            + count_corinthians1
            + count_corinthians2
            + count_galatians
            + count_ephesians
            + count_philippians] = philippians::CHAPTERS[count_philippians];
        count_philippians += 1;
    }
    let mut count_colossians = 0;
    while count_colossians < colossians::CHAPTERS.len() {
        chapters[i
            + j
            + k
            + l
            + m
            + count_joshua
            + count_judges
            + count_ruth
            + count_samuel1
            + count_samuel2
            + count_kings1
            + count_kings2
            + count_chronicles1
            + count_chronicles2
            + count_ezra
            + count_nehemiah
            + count_esther
            + count_job
            + count_psalms
            + count_proverbs
            + count_ecclesiastes
            + count_song
            + count_isaiah
            + count_jeremiah
            + count_lamentations
            + count_ezekiel
            + count_daniel
            + count_hosea
            + count_joel
            + count_amos
            + count_obadiah
            + count_jonah
            + count_micah
            + count_nahum
            + count_habakkuk
            + count_zephaniah
            + count_haggai
            + count_zechariah
            + count_malachi
            + count_matthew
            + count_mark
            + count_luke
            + count_john
            + count_acts
            + count_romans
            + count_corinthians1
            + count_corinthians2
            + count_galatians
            + count_ephesians
            + count_philippians
            + count_colossians] = colossians::CHAPTERS[count_colossians];
        count_colossians += 1;
    }
    let mut count_thessalonians1 = 0;
    while count_thessalonians1 < thessalonians1::CHAPTERS.len() {
        chapters[i
            + j
            + k
            + l
            + m
            + count_joshua
            + count_judges
            + count_ruth
            + count_samuel1
            + count_samuel2
            + count_kings1
            + count_kings2
            + count_chronicles1
            + count_chronicles2
            + count_ezra
            + count_nehemiah
            + count_esther
            + count_job
            + count_psalms
            + count_proverbs
            + count_ecclesiastes
            + count_song
            + count_isaiah
            + count_jeremiah
            + count_lamentations
            + count_ezekiel
            + count_daniel
            + count_hosea
            + count_joel
            + count_amos
            + count_obadiah
            + count_jonah
            + count_micah
            + count_nahum
            + count_habakkuk
            + count_zephaniah
            + count_haggai
            + count_zechariah
            + count_malachi
            + count_matthew
            + count_mark
            + count_luke
            + count_john
            + count_acts
            + count_romans
            + count_corinthians1
            + count_corinthians2
            + count_galatians
            + count_ephesians
            + count_philippians
            + count_colossians
            + count_thessalonians1] = thessalonians1::CHAPTERS[count_thessalonians1];
        count_thessalonians1 += 1;
    }
    let mut count_thessalonians2 = 0;
    while count_thessalonians2 < thessalonians2::CHAPTERS.len() {
        chapters[i
            + j
            + k
            + l
            + m
            + count_joshua
            + count_judges
            + count_ruth
            + count_samuel1
            + count_samuel2
            + count_kings1
            + count_kings2
            + count_chronicles1
            + count_chronicles2
            + count_ezra
            + count_nehemiah
            + count_esther
            + count_job
            + count_psalms
            + count_proverbs
            + count_ecclesiastes
            + count_song
            + count_isaiah
            + count_jeremiah
            + count_lamentations
            + count_ezekiel
            + count_daniel
            + count_hosea
            + count_joel
            + count_amos
            + count_obadiah
            + count_jonah
            + count_micah
            + count_nahum
            + count_habakkuk
            + count_zephaniah
            + count_haggai
            + count_zechariah
            + count_malachi
            + count_matthew
            + count_mark
            + count_luke
            + count_john
            + count_acts
            + count_romans
            + count_corinthians1
            + count_corinthians2
            + count_galatians
            + count_ephesians
            + count_philippians
            + count_colossians
            + count_thessalonians1
            + count_thessalonians2] = thessalonians2::CHAPTERS[count_thessalonians2];
        count_thessalonians2 += 1;
    }
    let mut count_timothy1 = 0;
    while count_timothy1 < timothy1::CHAPTERS.len() {
        chapters[i
            + j
            + k
            + l
            + m
            + count_joshua
            + count_judges
            + count_ruth
            + count_samuel1
            + count_samuel2
            + count_kings1
            + count_kings2
            + count_chronicles1
            + count_chronicles2
            + count_ezra
            + count_nehemiah
            + count_esther
            + count_job
            + count_psalms
            + count_proverbs
            + count_ecclesiastes
            + count_song
            + count_isaiah
            + count_jeremiah
            + count_lamentations
            + count_ezekiel
            + count_daniel
            + count_hosea
            + count_joel
            + count_amos
            + count_obadiah
            + count_jonah
            + count_micah
            + count_nahum
            + count_habakkuk
            + count_zephaniah
            + count_haggai
            + count_zechariah
            + count_malachi
            + count_matthew
            + count_mark
            + count_luke
            + count_john
            + count_acts
            + count_romans
            + count_corinthians1
            + count_corinthians2
            + count_galatians
            + count_ephesians
            + count_philippians
            + count_colossians
            + count_thessalonians1
            + count_thessalonians2
            + count_timothy1] = timothy1::CHAPTERS[count_timothy1];
        count_timothy1 += 1;
    }
    let mut count_timothy2 = 0;
    while count_timothy2 < timothy2::CHAPTERS.len() {
        chapters[i
            + j
            + k
            + l
            + m
            + count_joshua
            + count_judges
            + count_ruth
            + count_samuel1
            + count_samuel2
            + count_kings1
            + count_kings2
            + count_chronicles1
            + count_chronicles2
            + count_ezra
            + count_nehemiah
            + count_esther
            + count_job
            + count_psalms
            + count_proverbs
            + count_ecclesiastes
            + count_song
            + count_isaiah
            + count_jeremiah
            + count_lamentations
            + count_ezekiel
            + count_daniel
            + count_hosea
            + count_joel
            + count_amos
            + count_obadiah
            + count_jonah
            + count_micah
            + count_nahum
            + count_habakkuk
            + count_zephaniah
            + count_haggai
            + count_zechariah
            + count_malachi
            + count_matthew
            + count_mark
            + count_luke
            + count_john
            + count_acts
            + count_romans
            + count_corinthians1
            + count_corinthians2
            + count_galatians
            + count_ephesians
            + count_philippians
            + count_colossians
            + count_thessalonians1
            + count_thessalonians2
            + count_timothy1
            + count_timothy2] = timothy2::CHAPTERS[count_timothy2];
        count_timothy2 += 1;
    }
    let mut count_titus = 0;
    while count_titus < titus::CHAPTERS.len() {
        chapters[i
            + j
            + k
            + l
            + m
            + count_joshua
            + count_judges
            + count_ruth
            + count_samuel1
            + count_samuel2
            + count_kings1
            + count_kings2
            + count_chronicles1
            + count_chronicles2
            + count_ezra
            + count_nehemiah
            + count_esther
            + count_job
            + count_psalms
            + count_proverbs
            + count_ecclesiastes
            + count_song
            + count_isaiah
            + count_jeremiah
            + count_lamentations
            + count_ezekiel
            + count_daniel
            + count_hosea
            + count_joel
            + count_amos
            + count_obadiah
            + count_jonah
            + count_micah
            + count_nahum
            + count_habakkuk
            + count_zephaniah
            + count_haggai
            + count_zechariah
            + count_malachi
            + count_matthew
            + count_mark
            + count_luke
            + count_john
            + count_acts
            + count_romans
            + count_corinthians1
            + count_corinthians2
            + count_galatians
            + count_ephesians
            + count_philippians
            + count_colossians
            + count_thessalonians1
            + count_thessalonians2
            + count_timothy1
            + count_timothy2
            + count_titus] = titus::CHAPTERS[count_titus];
        count_titus += 1;
    }
    let mut count_philemon = 0;
    while count_philemon < philemon::CHAPTERS.len() {
        chapters[i
            + j
            + k
            + l
            + m
            + count_joshua
            + count_judges
            + count_ruth
            + count_samuel1
            + count_samuel2
            + count_kings1
            + count_kings2
            + count_chronicles1
            + count_chronicles2
            + count_ezra
            + count_nehemiah
            + count_esther
            + count_job
            + count_psalms
            + count_proverbs
            + count_ecclesiastes
            + count_song
            + count_isaiah
            + count_jeremiah
            + count_lamentations
            + count_ezekiel
            + count_daniel
            + count_hosea
            + count_joel
            + count_amos
            + count_obadiah
            + count_jonah
            + count_micah
            + count_nahum
            + count_habakkuk
            + count_zephaniah
            + count_haggai
            + count_zechariah
            + count_malachi
            + count_matthew
            + count_mark
            + count_luke
            + count_john
            + count_acts
            + count_romans
            + count_corinthians1
            + count_corinthians2
            + count_galatians
            + count_ephesians
            + count_philippians
            + count_colossians
            + count_thessalonians1
            + count_thessalonians2
            + count_timothy1
            + count_timothy2
            + count_titus
            + count_philemon] = philemon::CHAPTERS[count_philemon];
        count_philemon += 1;
    }
    let mut count_hebrews = 0;
    while count_hebrews < hebrews::CHAPTERS.len() {
        chapters[i
            + j
            + k
            + l
            + m
            + count_joshua
            + count_judges
            + count_ruth
            + count_samuel1
            + count_samuel2
            + count_kings1
            + count_kings2
            + count_chronicles1
            + count_chronicles2
            + count_ezra
            + count_nehemiah
            + count_esther
            + count_job
            + count_psalms
            + count_proverbs
            + count_ecclesiastes
            + count_song
            + count_isaiah
            + count_jeremiah
            + count_lamentations
            + count_ezekiel
            + count_daniel
            + count_hosea
            + count_joel
            + count_amos
            + count_obadiah
            + count_jonah
            + count_micah
            + count_nahum
            + count_habakkuk
            + count_zephaniah
            + count_haggai
            + count_zechariah
            + count_malachi
            + count_matthew
            + count_mark
            + count_luke
            + count_john
            + count_acts
            + count_romans
            + count_corinthians1
            + count_corinthians2
            + count_galatians
            + count_ephesians
            + count_philippians
            + count_colossians
            + count_thessalonians1
            + count_thessalonians2
            + count_timothy1
            + count_timothy2
            + count_titus
            + count_philemon
            + count_hebrews] = hebrews::CHAPTERS[count_hebrews];
        count_hebrews += 1;
    }
    let mut count_james = 0;
    while count_james < james::CHAPTERS.len() {
        chapters[i
            + j
            + k
            + l
            + m
            + count_joshua
            + count_judges
            + count_ruth
            + count_samuel1
            + count_samuel2
            + count_kings1
            + count_kings2
            + count_chronicles1
            + count_chronicles2
            + count_ezra
            + count_nehemiah
            + count_esther
            + count_job
            + count_psalms
            + count_proverbs
            + count_ecclesiastes
            + count_song
            + count_isaiah
            + count_jeremiah
            + count_lamentations
            + count_ezekiel
            + count_daniel
            + count_hosea
            + count_joel
            + count_amos
            + count_obadiah
            + count_jonah
            + count_micah
            + count_nahum
            + count_habakkuk
            + count_zephaniah
            + count_haggai
            + count_zechariah
            + count_malachi
            + count_matthew
            + count_mark
            + count_luke
            + count_john
            + count_acts
            + count_romans
            + count_corinthians1
            + count_corinthians2
            + count_galatians
            + count_ephesians
            + count_philippians
            + count_colossians
            + count_thessalonians1
            + count_thessalonians2
            + count_timothy1
            + count_timothy2
            + count_titus
            + count_philemon
            + count_hebrews
            + count_james] = james::CHAPTERS[count_james];
        count_james += 1;
    }
    let mut count_peter1 = 0;
    while count_peter1 < peter1::CHAPTERS.len() {
        chapters[i
            + j
            + k
            + l
            + m
            + count_joshua
            + count_judges
            + count_ruth
            + count_samuel1
            + count_samuel2
            + count_kings1
            + count_kings2
            + count_chronicles1
            + count_chronicles2
            + count_ezra
            + count_nehemiah
            + count_esther
            + count_job
            + count_psalms
            + count_proverbs
            + count_ecclesiastes
            + count_song
            + count_isaiah
            + count_jeremiah
            + count_lamentations
            + count_ezekiel
            + count_daniel
            + count_hosea
            + count_joel
            + count_amos
            + count_obadiah
            + count_jonah
            + count_micah
            + count_nahum
            + count_habakkuk
            + count_zephaniah
            + count_haggai
            + count_zechariah
            + count_malachi
            + count_matthew
            + count_mark
            + count_luke
            + count_john
            + count_acts
            + count_romans
            + count_corinthians1
            + count_corinthians2
            + count_galatians
            + count_ephesians
            + count_philippians
            + count_colossians
            + count_thessalonians1
            + count_thessalonians2
            + count_timothy1
            + count_timothy2
            + count_titus
            + count_philemon
            + count_hebrews
            + count_james
            + count_peter1] = peter1::CHAPTERS[count_peter1];
        count_peter1 += 1;
    }
    let mut count_peter2 = 0;
    while count_peter2 < peter2::CHAPTERS.len() {
        chapters[i
            + j
            + k
            + l
            + m
            + count_joshua
            + count_judges
            + count_ruth
            + count_samuel1
            + count_samuel2
            + count_kings1
            + count_kings2
            + count_chronicles1
            + count_chronicles2
            + count_ezra
            + count_nehemiah
            + count_esther
            + count_job
            + count_psalms
            + count_proverbs
            + count_ecclesiastes
            + count_song
            + count_isaiah
            + count_jeremiah
            + count_lamentations
            + count_ezekiel
            + count_daniel
            + count_hosea
            + count_joel
            + count_amos
            + count_obadiah
            + count_jonah
            + count_micah
            + count_nahum
            + count_habakkuk
            + count_zephaniah
            + count_haggai
            + count_zechariah
            + count_malachi
            + count_matthew
            + count_mark
            + count_luke
            + count_john
            + count_acts
            + count_romans
            + count_corinthians1
            + count_corinthians2
            + count_galatians
            + count_ephesians
            + count_philippians
            + count_colossians
            + count_thessalonians1
            + count_thessalonians2
            + count_timothy1
            + count_timothy2
            + count_titus
            + count_philemon
            + count_hebrews
            + count_james
            + count_peter1
            + count_peter2] = peter2::CHAPTERS[count_peter2];
        count_peter2 += 1;
    }
    let mut count_john1 = 0;
    while count_john1 < john1::CHAPTERS.len() {
        chapters[i
            + j
            + k
            + l
            + m
            + count_joshua
            + count_judges
            + count_ruth
            + count_samuel1
            + count_samuel2
            + count_kings1
            + count_kings2
            + count_chronicles1
            + count_chronicles2
            + count_ezra
            + count_nehemiah
            + count_esther
            + count_job
            + count_psalms
            + count_proverbs
            + count_ecclesiastes
            + count_song
            + count_isaiah
            + count_jeremiah
            + count_lamentations
            + count_ezekiel
            + count_daniel
            + count_hosea
            + count_joel
            + count_amos
            + count_obadiah
            + count_jonah
            + count_micah
            + count_nahum
            + count_habakkuk
            + count_zephaniah
            + count_haggai
            + count_zechariah
            + count_malachi
            + count_matthew
            + count_mark
            + count_luke
            + count_john
            + count_acts
            + count_romans
            + count_corinthians1
            + count_corinthians2
            + count_galatians
            + count_ephesians
            + count_philippians
            + count_colossians
            + count_thessalonians1
            + count_thessalonians2
            + count_timothy1
            + count_timothy2
            + count_titus
            + count_philemon
            + count_hebrews
            + count_james
            + count_peter1
            + count_peter2
            + count_john1] = john1::CHAPTERS[count_john1];
        count_john1 += 1;
    }
    let mut count_john2 = 0;
    while count_john2 < john2::CHAPTERS.len() {
        chapters[i
            + j
            + k
            + l
            + m
            + count_joshua
            + count_judges
            + count_ruth
            + count_samuel1
            + count_samuel2
            + count_kings1
            + count_kings2
            + count_chronicles1
            + count_chronicles2
            + count_ezra
            + count_nehemiah
            + count_esther
            + count_job
            + count_psalms
            + count_proverbs
            + count_ecclesiastes
            + count_song
            + count_isaiah
            + count_jeremiah
            + count_lamentations
            + count_ezekiel
            + count_daniel
            + count_hosea
            + count_joel
            + count_amos
            + count_obadiah
            + count_jonah
            + count_micah
            + count_nahum
            + count_habakkuk
            + count_zephaniah
            + count_haggai
            + count_zechariah
            + count_malachi
            + count_matthew
            + count_mark
            + count_luke
            + count_john
            + count_acts
            + count_romans
            + count_corinthians1
            + count_corinthians2
            + count_galatians
            + count_ephesians
            + count_philippians
            + count_colossians
            + count_thessalonians1
            + count_thessalonians2
            + count_timothy1
            + count_timothy2
            + count_titus
            + count_philemon
            + count_hebrews
            + count_james
            + count_peter1
            + count_peter2
            + count_john1
            + count_john2] = john2::CHAPTERS[count_john2];
        count_john2 += 1;
    }
    let mut count_john3 = 0;
    while count_john3 < john3::CHAPTERS.len() {
        chapters[i
            + j
            + k
            + l
            + m
            + count_joshua
            + count_judges
            + count_ruth
            + count_samuel1
            + count_samuel2
            + count_kings1
            + count_kings2
            + count_chronicles1
            + count_chronicles2
            + count_ezra
            + count_nehemiah
            + count_esther
            + count_job
            + count_psalms
            + count_proverbs
            + count_ecclesiastes
            + count_song
            + count_isaiah
            + count_jeremiah
            + count_lamentations
            + count_ezekiel
            + count_daniel
            + count_hosea
            + count_joel
            + count_amos
            + count_obadiah
            + count_jonah
            + count_micah
            + count_nahum
            + count_habakkuk
            + count_zephaniah
            + count_haggai
            + count_zechariah
            + count_malachi
            + count_matthew
            + count_mark
            + count_luke
            + count_john
            + count_acts
            + count_romans
            + count_corinthians1
            + count_corinthians2
            + count_galatians
            + count_ephesians
            + count_philippians
            + count_colossians
            + count_thessalonians1
            + count_thessalonians2
            + count_timothy1
            + count_timothy2
            + count_titus
            + count_philemon
            + count_hebrews
            + count_james
            + count_peter1
            + count_peter2
            + count_john1
            + count_john2
            + count_john3] = john3::CHAPTERS[count_john3];
        count_john3 += 1;
    }
    let mut count_jude = 0;
    while count_jude < jude::CHAPTERS.len() {
        chapters[i
            + j
            + k
            + l
            + m
            + count_joshua
            + count_judges
            + count_ruth
            + count_samuel1
            + count_samuel2
            + count_kings1
            + count_kings2
            + count_chronicles1
            + count_chronicles2
            + count_ezra
            + count_nehemiah
            + count_esther
            + count_job
            + count_psalms
            + count_proverbs
            + count_ecclesiastes
            + count_song
            + count_isaiah
            + count_jeremiah
            + count_lamentations
            + count_ezekiel
            + count_daniel
            + count_hosea
            + count_joel
            + count_amos
            + count_obadiah
            + count_jonah
            + count_micah
            + count_nahum
            + count_habakkuk
            + count_zephaniah
            + count_haggai
            + count_zechariah
            + count_malachi
            + count_matthew
            + count_mark
            + count_luke
            + count_john
            + count_acts
            + count_romans
            + count_corinthians1
            + count_corinthians2
            + count_galatians
            + count_ephesians
            + count_philippians
            + count_colossians
            + count_thessalonians1
            + count_thessalonians2
            + count_timothy1
            + count_timothy2
            + count_titus
            + count_philemon
            + count_hebrews
            + count_james
            + count_peter1
            + count_peter2
            + count_john1
            + count_john2
            + count_john3
            + count_jude] = jude::CHAPTERS[count_jude];
        count_jude += 1;
    }
    let mut count_revelation = 0;
    while count_revelation < revelation::CHAPTERS.len() {
        chapters[i
            + j
            + k
            + l
            + m
            + count_joshua
            + count_judges
            + count_ruth
            + count_samuel1
            + count_samuel2
            + count_kings1
            + count_kings2
            + count_chronicles1
            + count_chronicles2
            + count_ezra
            + count_nehemiah
            + count_esther
            + count_job
            + count_psalms
            + count_proverbs
            + count_ecclesiastes
            + count_song
            + count_isaiah
            + count_jeremiah
            + count_lamentations
            + count_ezekiel
            + count_daniel
            + count_hosea
            + count_joel
            + count_amos
            + count_obadiah
            + count_jonah
            + count_micah
            + count_nahum
            + count_habakkuk
            + count_zephaniah
            + count_haggai
            + count_zechariah
            + count_malachi
            + count_matthew
            + count_mark
            + count_luke
            + count_john
            + count_acts
            + count_romans
            + count_corinthians1
            + count_corinthians2
            + count_galatians
            + count_ephesians
            + count_philippians
            + count_colossians
            + count_thessalonians1
            + count_thessalonians2
            + count_timothy1
            + count_timothy2
            + count_titus
            + count_philemon
            + count_hebrews
            + count_james
            + count_peter1
            + count_peter2
            + count_john1
            + count_john2
            + count_john3
            + count_jude
            + count_revelation] = revelation::CHAPTERS[count_revelation];
        count_revelation += 1;
    }
    chapters
};

impl Chapter {
    /// Execute the same transitions in canonical order, discarding earlier traces.
    pub fn execute(self) -> Execution {
        let mut world = World::default();
        let mut sink = Trace {
            silent: true,
            ..Trace::default()
        };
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
    let mut trace = Trace::default();
    for chapter in CHAPTERS {
        trace.entries.clear();
        (chapter.run)(&mut world, &mut trace);
        let replayed = chapter.execute();
        assert_eq!(replayed.world, world, "state differs at {chapter}");
        assert_eq!(replayed.trace.entries().len(), trace.entries().len());
    }
}
