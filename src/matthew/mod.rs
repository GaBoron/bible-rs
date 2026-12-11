use crate::Chapter;

mod ch01;
mod ch02;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Matthew",
        number: 1,
        title: "The genealogy and the birth of Jesus",
        verses: 25,
        run: ch01::run,
    },
    Chapter {
        book: "Matthew",
        number: 2,
        title: "Bethlehem, Egypt, and Nazareth",
        verses: 23,
        run: ch02::run,
    },
];
