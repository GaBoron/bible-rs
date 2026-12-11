use crate::Chapter;

mod ch01;
mod ch02;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Mark",
        number: 1,
        title: "John, the baptism, and the first disciples",
        verses: 45,
        run: ch01::run,
    },
    Chapter {
        book: "Mark",
        number: 2,
        title: "When he entered again into Capernaum after some days, it was…",
        verses: 28,
        run: ch02::run,
    },
];
