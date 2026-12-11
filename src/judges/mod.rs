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
pub mod state;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Judges",
        number: 1,
        title: "Judah advances and old grants are remembered",
        verses: 36,
        run: ch01::run,
    },
    Chapter {
        book: "Judges",
        number: 2,
        title: "The generation after Joshua and the cycle of judges",
        verses: 23,
        run: ch02::run,
    },
    Chapter {
        book: "Judges",
        number: 3,
        title: "Othniel, Ehud, and Shamgar",
        verses: 31,
        run: ch03::run,
    },
    Chapter {
        book: "Judges",
        number: 4,
        title: "Deborah judges and Jabin falls",
        verses: 24,
        run: ch04::run,
    },
    Chapter {
        book: "Judges",
        number: 5,
        title: "Deborah and Barak sing",
        verses: 31,
        run: ch05::run,
    },
    Chapter {
        book: "Judges",
        number: 6,
        title: "Gideon is called and named Jerubbaal",
        verses: 40,
        run: ch06::run,
    },
    Chapter {
        book: "Judges",
        number: 7,
        title: "Gideon retains three hundred",
        verses: 25,
        run: ch07::run,
    },
    Chapter {
        book: "Judges",
        number: 8,
        title: "Gideon's ephod and household",
        verses: 35,
        run: ch08::run,
    },
    Chapter {
        book: "Judges",
        number: 9,
        title: "Abimelech and Jotham's parable",
        verses: 57,
        run: ch09::run,
    },
    Chapter {
        book: "Judges",
        number: 10,
        title: "Tola, Jair, and renewed oppression",
        verses: 18,
        run: ch10::run,
    },
    Chapter {
        book: "Judges",
        number: 11,
        title: "Jephthah's commission and vow",
        verses: 40,
        run: ch11::run,
    },
    Chapter {
        book: "Judges",
        number: 12,
        title: "The crossings of the Jordan and four tenures",
        verses: 15,
        run: ch12::run,
    },
    Chapter {
        book: "Judges",
        number: 13,
        title: "Samson is born to Manoah's household",
        verses: 25,
        run: ch13::run,
    },
    Chapter {
        book: "Judges",
        number: 14,
        title: "Samson's wedding at Timnah",
        verses: 20,
        run: ch14::run,
    },
    Chapter {
        book: "Judges",
        number: 15,
        title: "Samson judges in the days of the Philistines",
        verses: 20,
        run: ch15::run,
    },
    Chapter {
        book: "Judges",
        number: 16,
        title: "Samson is imprisoned and dies at Gaza",
        verses: 31,
        run: ch16::run,
    },
    Chapter {
        book: "Judges",
        number: 17,
        title: "Micah sets up a household shrine",
        verses: 13,
        run: ch17::run,
    },
    Chapter {
        book: "Judges",
        number: 18,
        title: "The Danites take the shrine to Laish",
        verses: 31,
        run: ch18::run,
    },
    Chapter {
        book: "Judges",
        number: 19,
        title: "The outrage at Gibeah",
        verses: 30,
        run: ch19::run,
    },
    Chapter {
        book: "Judges",
        number: 20,
        title: "Benjamin withdraws to the rock of Rimmon",
        verses: 48,
        run: ch20::run,
    },
    Chapter {
        book: "Judges",
        number: 21,
        title: "Peace is proclaimed to Benjamin's survivors",
        verses: 25,
        run: ch21::run,
    },
];
