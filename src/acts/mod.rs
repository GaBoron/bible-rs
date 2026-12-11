use crate::Chapter;

mod ch01;
mod ch02;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Acts",
        number: 1,
        title: "The ascension and the choice of Matthias",
        verses: 26,
        run: ch01::run,
    },
    Chapter {
        book: "Acts",
        number: 2,
        title: "Pentecost and the first assembly",
        verses: 47,
        run: ch02::run,
    },
];
