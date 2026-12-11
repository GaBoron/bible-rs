use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;
mod ch02;
mod ch03;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "2 Chronicles",
        number: 1,
        title: "Solomon at Gibeon and the request for wisdom",
        verses: 17,
        run: ch01::run,
    },
    Chapter {
        book: "2 Chronicles",
        number: 2,
        title: "Solomon sends to Huram for the house",
        verses: 18,
        run: ch02::run,
    },
    Chapter {
        book: "2 Chronicles",
        number: 3,
        title: "The Chronicler identifies Mount Moriah",
        verses: 17,
        run: ch03::run,
    },
];
