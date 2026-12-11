use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;
mod ch02;
mod ch03;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Numbers",
        number: 1,
        title: "Moses and Aaron enroll the tribes at Sinai",
        verses: 54,
        run: ch01::run,
    },
    Chapter {
        book: "Numbers",
        number: 2,
        title: "The standards order the camp around the Tent",
        verses: 34,
        run: ch02::run,
    },
    Chapter {
        book: "Numbers",
        number: 3,
        title: "The Levites and the redemption of the firstborn",
        verses: 51,
        run: ch03::run,
    },
];
