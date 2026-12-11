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
mod ch25;
mod ch26;
mod ch27;
mod ch28;
mod ch29;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "1 Chronicles",
        number: 1,
        title: "From Adam to the peoples descended from Esau",
        verses: 54,
        run: ch01::run,
    },
    Chapter {
        book: "1 Chronicles",
        number: 2,
        title: "Judah, Perez, and the household of Jesse",
        verses: 55,
        run: ch02::run,
    },
    Chapter {
        book: "1 Chronicles",
        number: 3,
        title: "David's family and the descendants of the kings",
        verses: 24,
        run: ch03::run,
    },
    Chapter {
        book: "1 Chronicles",
        number: 4,
        title: "The families and settlements of Judah and Simeon",
        verses: 43,
        run: ch04::run,
    },
    Chapter {
        book: "1 Chronicles",
        number: 5,
        title: "The tribes east of the Jordan",
        verses: 26,
        run: ch05::run,
    },
    Chapter {
        book: "1 Chronicles",
        number: 6,
        title: "The houses and towns of Levi",
        verses: 81,
        run: ch06::run,
    },
    Chapter {
        book: "1 Chronicles",
        number: 7,
        title: "The households of the northern tribes",
        verses: 40,
        run: ch07::run,
    },
    Chapter {
        book: "1 Chronicles",
        number: 8,
        title: "Benjamin and the house of Saul",
        verses: 40,
        run: ch08::run,
    },
    Chapter {
        book: "1 Chronicles",
        number: 9,
        title: "The register of Jerusalem and the gatekeepers",
        verses: 44,
        run: ch09::run,
    },
    Chapter {
        book: "1 Chronicles",
        number: 10,
        title: "Saul's fall is remembered",
        verses: 14,
        run: ch10::run,
    },
    Chapter {
        book: "1 Chronicles",
        number: 11,
        title: "David at Hebron, Jerusalem, and the mighty men",
        verses: 47,
        run: ch11::run,
    },
    Chapter {
        book: "1 Chronicles",
        number: 12,
        title: "The people gather to make David king",
        verses: 40,
        run: ch12::run,
    },
    Chapter {
        book: "1 Chronicles",
        number: 13,
        title: "The Ark pauses with Obed-Edom",
        verses: 14,
        run: ch13::run,
    },
    Chapter {
        book: "1 Chronicles",
        number: 14,
        title: "David's household and victories at Jerusalem",
        verses: 17,
        run: ch14::run,
    },
    Chapter {
        book: "1 Chronicles",
        number: 15,
        title: "The Levites carry the Ark to David's city",
        verses: 29,
        run: ch15::run,
    },
    Chapter {
        book: "1 Chronicles",
        number: 16,
        title: "Song and service before the Ark",
        verses: 43,
        run: ch16::run,
    },
    Chapter {
        book: "1 Chronicles",
        number: 17,
        title: "David's promise is remembered",
        verses: 27,
        run: ch17::run,
    },
    Chapter {
        book: "1 Chronicles",
        number: 18,
        title: "The extent and officers of David's kingdom",
        verses: 17,
        run: ch18::run,
    },
    Chapter {
        book: "1 Chronicles",
        number: 19,
        title: "Ammon and Aram array against David",
        verses: 19,
        run: ch19::run,
    },
    Chapter {
        book: "1 Chronicles",
        number: 20,
        title: "Rabbah and the wars with the Philistines",
        verses: 8,
        run: ch20::run,
    },
    Chapter {
        book: "1 Chronicles",
        number: 21,
        title: "The census and the price of Ornan's site",
        verses: 30,
        run: ch21::run,
    },
    Chapter {
        book: "1 Chronicles",
        number: 22,
        title: "David prepares for the house he will not build",
        verses: 19,
        run: ch22::run,
    },
    Chapter {
        book: "1 Chronicles",
        number: 23,
        title: "The Levites and the accession of Solomon",
        verses: 32,
        run: ch23::run,
    },
    Chapter {
        book: "1 Chronicles",
        number: 24,
        title: "The divisions of the priests",
        verses: 31,
        run: ch24::run,
    },
    Chapter {
        book: "1 Chronicles",
        number: 25,
        title: "The families of the musicians",
        verses: 31,
        run: ch25::run,
    },
    Chapter {
        book: "1 Chronicles",
        number: 26,
        title: "Gatekeepers, treasurers, and officers",
        verses: 32,
        run: ch26::run,
    },
    Chapter {
        book: "1 Chronicles",
        number: 27,
        title: "The divisions by month and the royal stewards",
        verses: 34,
        run: ch27::run,
    },
    Chapter {
        book: "1 Chronicles",
        number: 28,
        title: "David entrusts the temple plans to Solomon",
        verses: 21,
        run: ch28::run,
    },
    Chapter {
        book: "1 Chronicles",
        number: 29,
        title: "The gifts, the second anointing, and David's death",
        verses: 30,
        run: ch29::run,
    },
];
