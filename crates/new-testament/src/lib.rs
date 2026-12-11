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
    matthew,
    mark,
    luke,
    john,
    acts,
    romans,
    corinthians1,
    corinthians2,
    galatians,
    ephesians,
    philippians,
    colossians,
    thessalonians1,
    thessalonians2,
    timothy1,
    timothy2,
    titus,
    philemon,
    hebrews,
    james,
    peter1,
    peter2,
    john1,
    john2,
    john3,
    jude,
    revelation,
);
