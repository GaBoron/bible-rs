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
pub mod state;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Numbers",
        number: 1,
        title: "Moses and Aaron enroll the tribes at Sinai",
        verses: 54,
        run: ch01::run,
    },
    Chapter {
        book: "Numbers",
        number: 2,
        title: "The standards order the camp around the Tent",
        verses: 34,
        run: ch02::run,
    },
    Chapter {
        book: "Numbers",
        number: 3,
        title: "The Levites and the redemption of the firstborn",
        verses: 51,
        run: ch03::run,
    },
    Chapter {
        book: "Numbers",
        number: 4,
        title: "The clans divide the work of carrying the sanctuary",
        verses: 49,
        run: ch04::run,
    },
    Chapter {
        book: "Numbers",
        number: 5,
        title: "Camp separation and restitution without a relative",
        verses: 31,
        run: ch05::run,
    },
    Chapter {
        book: "Numbers",
        number: 6,
        title: "The Nazirite vow and the priestly blessing",
        verses: 27,
        run: ch06::run,
    },
    Chapter {
        book: "Numbers",
        number: 7,
        title: "Dedication recalls the erected Tabernacle and supplies transport",
        verses: 89,
        run: ch07::run,
    },
    Chapter {
        book: "Numbers",
        number: 8,
        title: "The Levites are cleansed and take up service",
        verses: 26,
        run: ch08::run,
    },
    Chapter {
        book: "Numbers",
        number: 9,
        title: "The Sinai Passover and the cloud that governs departure",
        verses: 23,
        run: ch09::run,
    },
    Chapter {
        book: "Numbers",
        number: 10,
        title: "The cloud lifts and the ordered march leaves Sinai",
        verses: 36,
        run: ch10::run,
    },
    Chapter {
        book: "Numbers",
        number: 11,
        title: "Moses shares the burden; quail and plague reach the camp",
        verses: 35,
        run: ch11::run,
    },
    Chapter {
        book: "Numbers",
        number: 12,
        title: "The camp waits for Miriam during her exclusion",
        verses: 16,
        run: ch12::run,
    },
    Chapter {
        book: "Numbers",
        number: 13,
        title: "Twelve scouts return from Canaan with a divided report",
        verses: 33,
        run: ch13::run,
    },
    Chapter {
        book: "Numbers",
        number: 14,
        title: "Rebellion turns forty scouting days into forty years",
        verses: 45,
        run: ch14::run,
    },
    Chapter {
        book: "Numbers",
        number: 15,
        title: "Offering measures, the Sabbath case, and tassels",
        verses: 41,
        run: ch15::run,
    },
    Chapter {
        book: "Numbers",
        number: 16,
        title: "The rebellion falls; the censers and the stopped plague remain",
        verses: 50,
        run: ch16::run,
    },
    Chapter {
        book: "Numbers",
        number: 17,
        title: "Aaron's flowering rod stays before the testimony",
        verses: 13,
        run: ch17::run,
    },
    Chapter {
        book: "Numbers",
        number: 18,
        title: "Service, priestly portions, and the tithe of the tithe",
        verses: 32,
        run: ch18::run,
    },
    Chapter {
        book: "Numbers",
        number: 19,
        title: "Purification marks the third and seventh days",
        verses: 22,
        run: ch19::run,
    },
    Chapter {
        book: "Numbers",
        number: 20,
        title: "Miriam dies; Meribah and Mount Hor change the leadership",
        verses: 29,
        run: ch20::run,
    },
    Chapter {
        book: "Numbers",
        number: 21,
        title: "The bronze serpent and settlements east of the Jordan",
        verses: 35,
        run: ch21::run,
    },
    Chapter {
        book: "Numbers",
        number: 22,
        title: "Balak summons Balaam while Israel camps in Moab",
        verses: 41,
        run: ch22::run,
    },
    Chapter {
        book: "Numbers",
        number: 23,
        title: "The first two oracles bless instead of cursing",
        verses: 30,
        run: ch23::run,
    },
    Chapter {
        book: "Numbers",
        number: 24,
        title: "A third blessing precedes the unfulfilled oracles",
        verses: 25,
        run: ch24::run,
    },
    Chapter {
        book: "Numbers",
        number: 25,
        title: "Baal Peor, the stopped plague, and Phinehas's covenant",
        verses: 18,
        run: ch25::run,
    },
    Chapter {
        book: "Numbers",
        number: 26,
        title: "A second enrollment counts the next generation",
        verses: 65,
        run: ch26::run,
    },
    Chapter {
        book: "Numbers",
        number: 27,
        title: "Zelophehad's daughters inherit; Joshua is commissioned",
        verses: 23,
        run: ch27::run,
    },
    Chapter {
        book: "Numbers",
        number: 28,
        title: "Morning and evening offerings anchor the calendar",
        verses: 31,
        run: ch28::run,
    },
    Chapter {
        book: "Numbers",
        number: 29,
        title: "The seventh month's additional offerings do not advance time",
        verses: 40,
        run: ch29::run,
    },
    Chapter {
        book: "Numbers",
        number: 30,
        title: "Vows are binding unless subject to the stated objection rule",
        verses: 16,
        run: ch30::run,
    },
    Chapter {
        book: "Numbers",
        number: 31,
        title: "The Midian campaign and the reckoning of its shares",
        verses: 54,
        run: ch31::run,
    },
    Chapter {
        book: "Numbers",
        number: 32,
        title: "East-Jordan land is granted with an unfinished obligation",
        verses: 42,
        run: ch32::run,
    },
    Chapter {
        book: "Numbers",
        number: 33,
        title: "The itinerary remembers the journeys without replaying them",
        verses: 56,
        run: ch33::run,
    },
    Chapter {
        book: "Numbers",
        number: 34,
        title: "The borders and future allotment officers are named",
        verses: 29,
        run: ch34::run,
    },
    Chapter {
        book: "Numbers",
        number: 35,
        title: "Refuge cities and a term governed by the high priest",
        verses: 34,
        run: ch35::run,
    },
    Chapter {
        book: "Numbers",
        number: 36,
        title: "The daughters keep their inheritance in Manasseh",
        verses: 13,
        run: ch36::run,
    },
];
