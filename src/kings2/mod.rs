use crate::Chapter;
use crate::leviticus::trace_verses;

mod ch01;
mod ch02;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "2 Kings",
        number: 1,
        title: "Ahaziah dies and Joram succeeds in Israel",
        verses: 18,
        run: ch01::run,
    },
    Chapter {
        book: "2 Kings",
        number: 2,
        title: "Elijah is taken and Elisha takes the mantle",
        verses: 25,
        run: ch02::run,
    },
];
