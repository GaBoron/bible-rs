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
pub mod state;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Deuteronomy",
        number: 1,
        title: "Moses opens the wilderness account in the fortieth year",
        verses: 46,
        run: ch01::run,
    },
    Chapter {
        book: "Deuteronomy",
        number: 2,
        title: "The road around Seir and the encounter with Sihon",
        verses: 37,
        run: ch02::run,
    },
    Chapter {
        book: "Deuteronomy",
        number: 3,
        title: "Bashan and Gilead are remembered, not conquered again",
        verses: 29,
        run: ch03::run,
    },
    Chapter {
        book: "Deuteronomy",
        number: 4,
        title: "Horeb remembered and three eastern cities set apart",
        verses: 49,
        run: ch04::run,
    },
    Chapter {
        book: "Deuteronomy",
        number: 5,
        title: "The ten commandments are heard again",
        verses: 33,
        run: ch05::run,
    },
    Chapter {
        book: "Deuteronomy",
        number: 6,
        title: "Hear, Israel: teach these words to your children",
        verses: 25,
        run: ch06::run,
    },
    Chapter {
        book: "Deuteronomy",
        number: 7,
        title: "The charge on entering the land",
        verses: 26,
        run: ch07::run,
    },
    Chapter {
        book: "Deuteronomy",
        number: 8,
        title: "Remember the wilderness when the land is full",
        verses: 20,
        run: ch08::run,
    },
    Chapter {
        book: "Deuteronomy",
        number: 9,
        title: "The broken tablets and the memory of intercession",
        verses: 29,
        run: ch09::run,
    },
    Chapter {
        book: "Deuteronomy",
        number: 10,
        title: "The tablets, Levi, and the charge to love the foreigner",
        verses: 22,
        run: ch10::run,
    },
    Chapter {
        book: "Deuteronomy",
        number: 11,
        title: "Blessing and curse are appointed to two mountains",
        verses: 32,
        run: ch11::run,
    },
    Chapter {
        book: "Deuteronomy",
        number: 12,
        title: "Offerings belong at the place yet to be chosen",
        verses: 32,
        run: ch12::run,
    },
    Chapter {
        book: "Deuteronomy",
        number: 13,
        title: "Neither sign nor kinship excuses turning to other gods",
        verses: 18,
        run: ch13::run,
    },
    Chapter {
        book: "Deuteronomy",
        number: 14,
        title: "The tithe has a third-year destination",
        verses: 29,
        run: ch14::run,
    },
    Chapter {
        book: "Deuteronomy",
        number: 15,
        title: "The seventh year brings release and an open hand",
        verses: 23,
        run: ch15::run,
    },
    Chapter {
        book: "Deuteronomy",
        number: 16,
        title: "Three assemblies and the duty of the judges",
        verses: 22,
        run: ch16::run,
    },
    Chapter {
        book: "Deuteronomy",
        number: 17,
        title: "Witnesses, difficult judgments, and the limits of kingship",
        verses: 20,
        run: ch17::run,
    },
    Chapter {
        book: "Deuteronomy",
        number: 18,
        title: "The portion of Levi and the test of a prophet",
        verses: 22,
        run: ch18::run,
    },
    Chapter {
        book: "Deuteronomy",
        number: 19,
        title: "Refuge west of the Jordan and the rule of witnesses",
        verses: 21,
        run: ch19::run,
    },
    Chapter {
        book: "Deuteronomy",
        number: 20,
        title: "The laws for going out to battle",
        verses: 20,
        run: ch20::run,
    },
    Chapter {
        book: "Deuteronomy",
        number: 21,
        title: "Unsolved deaths and obligations within the household",
        verses: 23,
        run: ch21::run,
    },
    Chapter {
        book: "Deuteronomy",
        number: 22,
        title: "Found property, roofs, and household judgments",
        verses: 30,
        run: ch22::run,
    },
    Chapter {
        book: "Deuteronomy",
        number: 23,
        title: "The assembly, the camp, and obligations to neighbors",
        verses: 25,
        run: ch23::run,
    },
    Chapter {
        book: "Deuteronomy",
        number: 24,
        title: "Pledges, wages, and gleanings",
        verses: 22,
        run: ch24::run,
    },
    Chapter {
        book: "Deuteronomy",
        number: 25,
        title: "The household name and honest measures",
        verses: 19,
        run: ch25::run,
    },
    Chapter {
        book: "Deuteronomy",
        number: 26,
        title: "First fruits, the third-year tithe, and mutual declarations",
        verses: 19,
        run: ch26::run,
    },
    Chapter {
        book: "Deuteronomy",
        number: 27,
        title: "Gerizim and Ebal await the crossing",
        verses: 26,
        run: ch27::run,
    },
    Chapter {
        book: "Deuteronomy",
        number: 28,
        title: "Blessings and curses are declared, not yet fulfilled",
        verses: 68,
        run: ch28::run,
    },
    Chapter {
        book: "Deuteronomy",
        number: 29,
        title: "The covenant in Moab includes those not present",
        verses: 29,
        run: ch29::run,
    },
    Chapter {
        book: "Deuteronomy",
        number: 30,
        title: "The choice of life and the promise of return",
        verses: 20,
        run: ch30::run,
    },
    Chapter {
        book: "Deuteronomy",
        number: 31,
        title: "The law and the song are entrusted; Joshua is charged",
        verses: 30,
        run: ch31::run,
    },
    Chapter {
        book: "Deuteronomy",
        number: 32,
        title: "The song is recited and Moses is sent toward Nebo",
        verses: 52,
        run: ch32::run,
    },
    Chapter {
        book: "Deuteronomy",
        number: 33,
        title: "Moses blesses the tribes before his death",
        verses: 29,
        run: ch33::run,
    },
    Chapter {
        book: "Deuteronomy",
        number: 34,
        title: "Moses dies in Moab and Israel listens to Joshua",
        verses: 12,
        run: ch34::run,
    },
];
