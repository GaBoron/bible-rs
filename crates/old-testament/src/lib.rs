//! Canonical chapter definitions in this testament's reading order.
pub use bible_core::{
    ArkStage, Chapter, Heir, Life, Structure, TabletState, Trace, Tree, World, literary, world,
};

macro_rules! books {
    ($($book:ident),+ $(,)?) => {
        $(mod $book;)+
        pub const BOOKS: &[&[Chapter]] = &[$($book::CHAPTERS),+];
    };
}

books!(
    genesis,
    exodus,
    leviticus,
    numbers,
    deuteronomy,
    joshua,
    judges,
    ruth,
    samuel1,
    samuel2,
    kings1,
    kings2,
    chronicles1,
    chronicles2,
    ezra,
    nehemiah,
    esther,
    job,
    psalms,
    proverbs,
    ecclesiastes,
    song,
    isaiah,
    jeremiah,
    lamentations,
    ezekiel,
    daniel,
    hosea,
    joel,
    amos,
    obadiah,
    jonah,
    micah,
    nahum,
    habakkuk,
    zephaniah,
    haggai,
    zechariah,
    malachi,
);
