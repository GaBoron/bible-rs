use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;
mod ch02;
mod ch03;
mod ch04;
mod ch05;
mod ch06;
mod ch07;
mod ch08;
mod ch09;
mod ch10;
mod ch11;
mod ch12;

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
    Chapter {
        book: "Ecclesiastes",
        number: 3,
        title: "A time for every purpose",
        verses: 22,
        run: ch03::run,
    },
    Chapter {
        book: "Ecclesiastes",
        number: 4,
        title: "Oppression, companionship, and kingship",
        verses: 16,
        run: ch04::run,
    },
    Chapter {
        book: "Ecclesiastes",
        number: 5,
        title: "Promises and riches",
        verses: 20,
        run: ch05::run,
    },
    Chapter {
        book: "Ecclesiastes",
        number: 6,
        title: "The limits of enjoyment",
        verses: 12,
        run: ch06::run,
    },
    Chapter {
        book: "Ecclesiastes",
        number: 7,
        title: "Proverbs concerning wisdom and sorrow",
        verses: 29,
        run: ch07::run,
    },
    Chapter {
        book: "Ecclesiastes",
        number: 8,
        title: "Authority and the hidden work of God",
        verses: 17,
        run: ch08::run,
    },
    Chapter {
        book: "Ecclesiastes",
        number: 9,
        title: "A common end and the advantage of wisdom",
        verses: 18,
        run: ch09::run,
    },
    Chapter {
        book: "Ecclesiastes",
        number: 10,
        title: "Folly and wise speech",
        verses: 20,
        run: ch10::run,
    },
    Chapter {
        book: "Ecclesiastes",
        number: 11,
        title: "Cast bread upon the waters",
        verses: 10,
        run: ch11::run,
    },
    Chapter {
        book: "Ecclesiastes",
        number: 12,
        title: "Remember your Creator",
        verses: 14,
        run: ch12::run,
    },
];
