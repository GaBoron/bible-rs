use crate::Chapter;

mod ch01;
mod ch02;
mod ch03;
mod ch04;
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
    Chapter {
        book: "Mark",
        number: 3,
        title: "He entered again into the synagogue, and there was a man…",
        verses: 35,
        run: ch03::run,
    },
    Chapter {
        book: "Mark",
        number: 4,
        title: "Again he began to teach by the seaside. A great multitude…",
        verses: 41,
        run: ch04::run,
    },
];
