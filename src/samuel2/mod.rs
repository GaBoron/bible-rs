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
mod ch13;
mod ch14;
mod ch15;
mod ch16;
mod ch17;
mod ch18;
mod ch19;
mod ch20;
mod ch21;
mod ch22;
mod ch23;
mod ch24;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "2 Samuel",
        number: 1,
        title: "David hears the news and laments Saul and Jonathan",
        verses: 27,
        run: ch01::run,
    },
    Chapter {
        book: "2 Samuel",
        number: 2,
        title: "Judah and Israel have different kings",
        verses: 32,
        run: ch02::run,
    },
    Chapter {
        book: "2 Samuel",
        number: 3,
        title: "Abner changes sides and dies at Hebron",
        verses: 39,
        run: ch03::run,
    },
    Chapter {
        book: "2 Samuel",
        number: 4,
        title: "Ishbosheth dies; Jonathan's son is remembered",
        verses: 12,
        run: ch04::run,
    },
    Chapter {
        book: "2 Samuel",
        number: 5,
        title: "Israel anoints David and Jerusalem becomes his city",
        verses: 25,
        run: ch05::run,
    },
    Chapter {
        book: "2 Samuel",
        number: 6,
        title: "The Ark reaches David's city by way of Obed-Edom",
        verses: 23,
        run: ch06::run,
    },
    Chapter {
        book: "2 Samuel",
        number: 7,
        title: "Nathan delivers the promise concerning David's house",
        verses: 29,
        run: ch07::run,
    },
    Chapter {
        book: "2 Samuel",
        number: 8,
        title: "David's victories and the offices of his court",
        verses: 18,
        run: ch08::run,
    },
    Chapter {
        book: "2 Samuel",
        number: 9,
        title: "David restores Saul's estate to Jonathan's son",
        verses: 13,
        run: ch09::run,
    },
    Chapter {
        book: "2 Samuel",
        number: 10,
        title: "Ammon and Aram go to war",
        verses: 19,
        run: ch10::run,
    },
    Chapter {
        book: "2 Samuel",
        number: 11,
        title: "David sends Uriah to his death",
        verses: 27,
        run: ch11::run,
    },
    Chapter {
        book: "2 Samuel",
        number: 12,
        title: "Nathan confronts David; Solomon is born",
        verses: 31,
        run: ch12::run,
    },
    Chapter {
        book: "2 Samuel",
        number: 13,
        title: "Amnon and Tamar; Absalom flees",
        verses: 39,
        run: ch13::run,
    },
    Chapter {
        book: "2 Samuel",
        number: 14,
        title: "Absalom returns from Geshur",
        verses: 33,
        run: ch14::run,
    },
    Chapter {
        book: "2 Samuel",
        number: 15,
        title: "Absalom claims the throne and David leaves Jerusalem",
        verses: 37,
        run: ch15::run,
    },
    Chapter {
        book: "2 Samuel",
        number: 16,
        title: "Ziba receives David's first ruling",
        verses: 23,
        run: ch16::run,
    },
    Chapter {
        book: "2 Samuel",
        number: 17,
        title: "The rival counsels and David's crossing",
        verses: 29,
        run: ch17::run,
    },
    Chapter {
        book: "2 Samuel",
        number: 18,
        title: "Absalom dies and David mourns",
        verses: 33,
        run: ch18::run,
    },
    Chapter {
        book: "2 Samuel",
        number: 19,
        title: "David returns; the estate order changes",
        verses: 43,
        run: ch19::run,
    },
    Chapter {
        book: "2 Samuel",
        number: 20,
        title: "Sheba's revolt ends at Abel",
        verses: 26,
        run: ch20::run,
    },
    Chapter {
        book: "2 Samuel",
        number: 21,
        title: "The Gibeonite oath and the burial of Saul's house",
        verses: 22,
        run: ch21::run,
    },
    Chapter {
        book: "2 Samuel",
        number: 22,
        title: "A song of deliverance",
        verses: 51,
        run: ch22::run,
    },
    Chapter {
        book: "2 Samuel",
        number: 23,
        title: "David's last words and the record of the mighty men",
        verses: 39,
        run: ch23::run,
    },
    Chapter {
        book: "2 Samuel",
        number: 24,
        title: "The census, the threshing floor, and the altar",
        verses: 25,
        run: ch24::run,
    },
];
