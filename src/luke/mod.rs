use crate::Chapter;

mod ch01;
mod ch02;
mod ch03;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Luke",
        number: 1,
        title: "The announcements and birth of John",
        verses: 80,
        run: ch01::run,
    },
    Chapter {
        book: "Luke",
        number: 2,
        title: "Jesus is born and presented in Jerusalem",
        verses: 52,
        run: ch02::run,
    },
    Chapter {
        book: "Luke",
        number: 3,
        title: "John and the genealogy",
        verses: 38,
        run: ch03::run,
    },
];
