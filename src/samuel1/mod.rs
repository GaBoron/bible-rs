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
mod ch30;
mod ch31;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "1 Samuel",
        number: 1,
        title: "Hannah's vow and the birth of Samuel",
        verses: 28,
        run: ch01::run,
    },
    Chapter {
        book: "1 Samuel",
        number: 2,
        title: "Hannah's song and the warning to Eli's house",
        verses: 36,
        run: ch02::run,
    },
    Chapter {
        book: "1 Samuel",
        number: 3,
        title: "Samuel is called at Shiloh",
        verses: 21,
        run: ch03::run,
    },
    Chapter {
        book: "1 Samuel",
        number: 4,
        title: "The Ark is taken and Eli's house falls",
        verses: 22,
        run: ch04::run,
    },
    Chapter {
        book: "1 Samuel",
        number: 5,
        title: "The captured Ark moves among Philistine cities",
        verses: 12,
        run: ch05::run,
    },
    Chapter {
        book: "1 Samuel",
        number: 6,
        title: "The Ark returns to Beth Shemesh",
        verses: 21,
        run: ch06::run,
    },
    Chapter {
        book: "1 Samuel",
        number: 7,
        title: "The Ark reaches Kiriath Jearim and Samuel judges",
        verses: 17,
        run: ch07::run,
    },
    Chapter {
        book: "1 Samuel",
        number: 8,
        title: "Israel asks for a king",
        verses: 22,
        run: ch08::run,
    },
    Chapter {
        book: "1 Samuel",
        number: 9,
        title: "Saul seeks the lost donkeys",
        verses: 27,
        run: ch09::run,
    },
    Chapter {
        book: "1 Samuel",
        number: 10,
        title: "Samuel anoints Saul and the assembly chooses him",
        verses: 27,
        run: ch10::run,
    },
    Chapter {
        book: "1 Samuel",
        number: 11,
        title: "Jabesh is delivered and Saul is confirmed at Gilgal",
        verses: 15,
        run: ch11::run,
    },
    Chapter {
        book: "1 Samuel",
        number: 12,
        title: "Samuel gives his public account",
        verses: 25,
        run: ch12::run,
    },
    Chapter {
        book: "1 Samuel",
        number: 13,
        title: "Saul's offering and the warning about his dynasty",
        verses: 23,
        run: ch13::run,
    },
    Chapter {
        book: "1 Samuel",
        number: 14,
        title: "Jonathan is spared from Saul's oath",
        verses: 52,
        run: ch14::run,
    },
    Chapter {
        book: "1 Samuel",
        number: 15,
        title: "Saul is rejected, but is not yet removed",
        verses: 35,
        run: ch15::run,
    },
    Chapter {
        book: "1 Samuel",
        number: 16,
        title: "David is anointed in Jesse's house",
        verses: 23,
        run: ch16::run,
    },
    Chapter {
        book: "1 Samuel",
        number: 17,
        title: "David and Goliath in the valley of Elah",
        verses: 58,
        run: ch17::run,
    },
    Chapter {
        book: "1 Samuel",
        number: 18,
        title: "Jonathan's covenant and David's marriage to Michal",
        verses: 30,
        run: ch18::run,
    },
    Chapter {
        book: "1 Samuel",
        number: 19,
        title: "Michal helps David escape to Samuel",
        verses: 24,
        run: ch19::run,
    },
    Chapter {
        book: "1 Samuel",
        number: 20,
        title: "Jonathan pledges kindness to David's house",
        verses: 42,
        run: ch20::run,
    },
    Chapter {
        book: "1 Samuel",
        number: 21,
        title: "David comes to Ahimelech at Nob",
        verses: 15,
        run: ch21::run,
    },
    Chapter {
        book: "1 Samuel",
        number: 22,
        title: "Abiathar escapes the fall of Nob",
        verses: 23,
        run: ch22::run,
    },
    Chapter {
        book: "1 Samuel",
        number: 23,
        title: "Keilah and the flight into the wilderness",
        verses: 29,
        run: ch23::run,
    },
    Chapter {
        book: "1 Samuel",
        number: 24,
        title: "David spares Saul in the cave",
        verses: 22,
        run: ch24::run,
    },
    Chapter {
        book: "1 Samuel",
        number: 25,
        title: "Samuel dies and Abigail joins David",
        verses: 44,
        run: ch25::run,
    },
    Chapter {
        book: "1 Samuel",
        number: 26,
        title: "David spares Saul a second time",
        verses: 25,
        run: ch26::run,
    },
    Chapter {
        book: "1 Samuel",
        number: 27,
        title: "Achish grants David Ziklag",
        verses: 12,
        run: ch27::run,
    },
    Chapter {
        book: "1 Samuel",
        number: 28,
        title: "Saul seeks an answer at Endor",
        verses: 25,
        run: ch28::run,
    },
    Chapter {
        book: "1 Samuel",
        number: 29,
        title: "The Philistine lords send David away",
        verses: 11,
        run: ch29::run,
    },
    Chapter {
        book: "1 Samuel",
        number: 30,
        title: "The people of Ziklag return and shares are equal",
        verses: 31,
        run: ch30::run,
    },
    Chapter {
        book: "1 Samuel",
        number: 31,
        title: "Saul and his sons die at Gilboa",
        verses: 13,
        run: ch31::run,
    },
];
