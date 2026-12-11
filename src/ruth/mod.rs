use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;
mod ch02;
mod ch03;
mod ch04;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Ruth",
        number: 1,
        title: "Naomi returns to Bethlehem with Ruth",
        verses: 22,
        run: ch01::run,
    },
    Chapter {
        book: "Ruth",
        number: 2,
        title: "Ruth gleans in the fields of Boaz",
        verses: 23,
        run: ch02::run,
    },
    Chapter {
        book: "Ruth",
        number: 3,
        title: "The nearer kinsman has first claim",
        verses: 18,
        run: ch03::run,
    },
    Chapter {
        book: "Ruth",
        number: 4,
        title: "Boaz redeems the estate and Obed is born",
        verses: 22,
        run: ch04::run,
    },
];
