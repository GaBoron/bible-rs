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
mod ch32;
mod ch33;
mod ch34;
mod ch35;
mod ch36;
mod ch37;
mod ch38;
mod ch39;
mod ch40;
mod ch41;
mod ch42;
pub mod state;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Job",
        number: 1,
        title: "Job of Uz and the four messages",
        verses: 22,
        run: ch01::run,
    },
    Chapter {
        book: "Job",
        number: 2,
        title: "Job's affliction and the friends' silence",
        verses: 13,
        run: ch02::run,
    },
    Chapter {
        book: "Job",
        number: 3,
        title: "Job laments the day of his birth",
        verses: 26,
        run: ch03::run,
    },
    Chapter {
        book: "Job",
        number: 4,
        title: "Eliphaz begins his reply",
        verses: 21,
        run: ch04::run,
    },
    Chapter {
        book: "Job",
        number: 5,
        title: "Eliphaz counsels appeal to God",
        verses: 27,
        run: ch05::run,
    },
    Chapter {
        book: "Job",
        number: 6,
        title: "Job weighs his grief",
        verses: 30,
        run: ch06::run,
    },
    Chapter {
        book: "Job",
        number: 7,
        title: "Job speaks of frailty and sleeplessness",
        verses: 21,
        run: ch07::run,
    },
    Chapter {
        book: "Job",
        number: 8,
        title: "Bildad appeals to former generations",
        verses: 22,
        run: ch08::run,
    },
    Chapter {
        book: "Job",
        number: 9,
        title: "Job asks how to answer God",
        verses: 35,
        run: ch09::run,
    },
    Chapter {
        book: "Job",
        number: 10,
        title: "Job asks why he was formed",
        verses: 22,
        run: ch10::run,
    },
    Chapter {
        book: "Job",
        number: 11,
        title: "Zophar replies to Job",
        verses: 20,
        run: ch11::run,
    },
    Chapter {
        book: "Job",
        number: 12,
        title: "Job answers his friends about power and wisdom",
        verses: 25,
        run: ch12::run,
    },
    Chapter {
        book: "Job",
        number: 13,
        title: "Job asks to argue his case",
        verses: 28,
        run: ch13::run,
    },
    Chapter {
        book: "Job",
        number: 14,
        title: "Job considers the days of a mortal",
        verses: 22,
        run: ch14::run,
    },
    Chapter {
        book: "Job",
        number: 15,
        title: "Eliphaz answers a second time",
        verses: 35,
        run: ch15::run,
    },
    Chapter {
        book: "Job",
        number: 16,
        title: "Job names his miserable comforters",
        verses: 22,
        run: ch16::run,
    },
    Chapter {
        book: "Job",
        number: 17,
        title: "Job looks for an advocate and for hope",
        verses: 16,
        run: ch17::run,
    },
    Chapter {
        book: "Job",
        number: 18,
        title: "Bildad describes the end of the wicked",
        verses: 21,
        run: ch18::run,
    },
    Chapter {
        book: "Job",
        number: 19,
        title: "Job answers his accusers",
        verses: 29,
        run: ch19::run,
    },
    Chapter {
        book: "Job",
        number: 20,
        title: "Zophar speaks of the brief triumph of the wicked",
        verses: 29,
        run: ch20::run,
    },
    Chapter {
        book: "Job",
        number: 21,
        title: "Job points to the prosperity of the wicked",
        verses: 34,
        run: ch21::run,
    },
    Chapter {
        book: "Job",
        number: 22,
        title: "Eliphaz makes charges against Job",
        verses: 30,
        run: ch22::run,
    },
    Chapter {
        book: "Job",
        number: 23,
        title: "Job seeks a hearing",
        verses: 17,
        run: ch23::run,
    },
    Chapter {
        book: "Job",
        number: 24,
        title: "Job questions the times of judgment",
        verses: 25,
        run: ch24::run,
    },
    Chapter {
        book: "Job",
        number: 25,
        title: "Bildad speaks of God's dominion",
        verses: 6,
        run: ch25::run,
    },
    Chapter {
        book: "Job",
        number: 26,
        title: "Job speaks of God's power",
        verses: 14,
        run: ch26::run,
    },
    Chapter {
        book: "Job",
        number: 27,
        title: "Job holds to his integrity",
        verses: 23,
        run: ch27::run,
    },
    Chapter {
        book: "Job",
        number: 28,
        title: "Where wisdom may be found",
        verses: 28,
        run: ch28::run,
    },
    Chapter {
        book: "Job",
        number: 29,
        title: "Job recalls his former days",
        verses: 25,
        run: ch29::run,
    },
    Chapter {
        book: "Job",
        number: 30,
        title: "Job describes his present humiliation",
        verses: 31,
        run: ch30::run,
    },
    Chapter {
        book: "Job",
        number: 31,
        title: "Job gives his final oath of innocence",
        verses: 40,
        run: ch31::run,
    },
    Chapter {
        book: "Job",
        number: 32,
        title: "Elihu begins speaking",
        verses: 22,
        run: ch32::run,
    },
    Chapter {
        book: "Job",
        number: 33,
        title: "Elihu addresses Job",
        verses: 33,
        run: ch33::run,
    },
    Chapter {
        book: "Job",
        number: 34,
        title: "Elihu argues for divine justice",
        verses: 37,
        run: ch34::run,
    },
    Chapter {
        book: "Job",
        number: 35,
        title: "Elihu answers Job on righteousness",
        verses: 16,
        run: ch35::run,
    },
    Chapter {
        book: "Job",
        number: 36,
        title: "Elihu speaks of power and instruction",
        verses: 33,
        run: ch36::run,
    },
    Chapter {
        book: "Job",
        number: 37,
        title: "Elihu speaks of weather and wonder",
        verses: 24,
        run: ch37::run,
    },
    Chapter {
        book: "Job",
        number: 38,
        title: "The LORD answers from the whirlwind",
        verses: 41,
        run: ch38::run,
    },
    Chapter {
        book: "Job",
        number: 39,
        title: "The wild creatures and their ways",
        verses: 30,
        run: ch39::run,
    },
    Chapter {
        book: "Job",
        number: 40,
        title: "Job replies and hears of Behemoth",
        verses: 24,
        run: ch40::run,
    },
    Chapter {
        book: "Job",
        number: 41,
        title: "The answer concerning Leviathan",
        verses: 34,
        run: ch41::run,
    },
    Chapter {
        book: "Job",
        number: 42,
        title: "Job prays for his friends and his household is restored",
        verses: 17,
        run: ch42::run,
    },
];
