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
        book: "Joshua",
        number: 1,
        title: "Joshua receives the charge to cross",
        verses: 18,
        run: ch01::run,
    },
    Chapter {
        book: "Joshua",
        number: 2,
        title: "Rahab binds the scarlet line",
        verses: 24,
        run: ch02::run,
    },
    Chapter {
        book: "Joshua",
        number: 3,
        title: "Israel crosses the Jordan",
        verses: 17,
        run: ch03::run,
    },
    Chapter {
        book: "Joshua",
        number: 4,
        title: "Twelve stones remember the crossing",
        verses: 24,
        run: ch04::run,
    },
    Chapter {
        book: "Joshua",
        number: 5,
        title: "Passover at Gilgal and the end of manna",
        verses: 15,
        run: ch05::run,
    },
    Chapter {
        book: "Joshua",
        number: 6,
        title: "Jericho falls and Rahab is spared",
        verses: 27,
        run: ch06::run,
    },
    Chapter {
        book: "Joshua",
        number: 7,
        title: "The concealed goods are recovered at Achor",
        verses: 26,
        run: ch07::run,
    },
    Chapter {
        book: "Joshua",
        number: 8,
        title: "Ai falls and the law is read at Ebal",
        verses: 35,
        run: ch08::run,
    },
    Chapter {
        book: "Joshua",
        number: 9,
        title: "An oath protects Gibeon",
        verses: 27,
        run: ch09::run,
    },
    Chapter {
        book: "Joshua",
        number: 10,
        title: "Joshua answers Gibeon's appeal",
        verses: 43,
        run: ch10::run,
    },
    Chapter {
        book: "Joshua",
        number: 11,
        title: "The northern campaign ends in rest",
        verses: 23,
        run: ch11::run,
    },
    Chapter {
        book: "Joshua",
        number: 12,
        title: "The roll of defeated kings",
        verses: 24,
        run: ch12::run,
    },
    Chapter {
        book: "Joshua",
        number: 13,
        title: "The eastern inheritance and land still to come",
        verses: 33,
        run: ch13::run,
    },
    Chapter {
        book: "Joshua",
        number: 14,
        title: "Caleb receives Hebron",
        verses: 15,
        run: ch14::run,
    },
    Chapter {
        book: "Joshua",
        number: 15,
        title: "Judah and the springs of Achsah",
        verses: 63,
        run: ch15::run,
    },
    Chapter {
        book: "Joshua",
        number: 16,
        title: "Ephraim receives its lot",
        verses: 10,
        run: ch16::run,
    },
    Chapter {
        book: "Joshua",
        number: 17,
        title: "The daughters inherit among Manasseh",
        verses: 18,
        run: ch17::run,
    },
    Chapter {
        book: "Joshua",
        number: 18,
        title: "Shiloh and the survey of the land",
        verses: 28,
        run: ch18::run,
    },
    Chapter {
        book: "Joshua",
        number: 19,
        title: "The lots are completed",
        verses: 51,
        run: ch19::run,
    },
    Chapter {
        book: "Joshua",
        number: 20,
        title: "Cities of refuge are appointed",
        verses: 9,
        run: ch20::run,
    },
    Chapter {
        book: "Joshua",
        number: 21,
        title: "The Levites receive their cities",
        verses: 45,
        run: ch21::run,
    },
    Chapter {
        book: "Joshua",
        number: 22,
        title: "An altar bears witness rather than sacrifice",
        verses: 34,
        run: ch22::run,
    },
    Chapter {
        book: "Joshua",
        number: 23,
        title: "Joshua's farewell warns against forgetting",
        verses: 16,
        run: ch23::run,
    },
    Chapter {
        book: "Joshua",
        number: 24,
        title: "The covenant at Shechem and three burials",
        verses: 33,
        run: ch24::run,
    },
];
