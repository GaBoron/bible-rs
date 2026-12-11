use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;
mod ch02;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Ecclesiastes",
        number: 1,
        title: "The words of the Preacher and the passing generations",
        verses: 18,
        run: ch01::run,
    },
    Chapter {
        book: "Ecclesiastes",
        number: 2,
        title: "The test of pleasure, labor, and wisdom",
        verses: 26,
        run: ch02::run,
    },
];
