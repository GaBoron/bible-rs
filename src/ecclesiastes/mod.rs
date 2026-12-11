use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;

pub const CHAPTERS: &[Chapter] = &[Chapter {
    book: "Ecclesiastes",
    number: 1,
    title: "The words of the Preacher and the passing generations",
    verses: 18,
    run: ch01::run,
}];
