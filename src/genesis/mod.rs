use crate::Chapter;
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
mod ch43;
mod ch44;
mod ch45;
mod ch46;
mod ch47;
mod ch48;
mod ch49;
mod ch50;

mod ch01;
mod ch02;
mod ch03;

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Genesis",
        number: 1,
        title: "Creation",
        verses: 31,
        run: ch01::run,
    },
    Chapter {
        book: "Genesis",
        number: 2,
        title: "Eden",
        verses: 25,
        run: ch02::run,
    },
    Chapter {
        book: "Genesis",
        number: 3,
        title: "The fall",
        verses: 24,
        run: ch03::run,
    },
    Chapter {
        book: "Genesis",
        number: 4,
        title: "Cain and Abel",
        verses: 26,
        run: ch04::run,
    },
    Chapter {
        book: "Genesis",
        number: 5,
        title: "From Adam to Noah",
        verses: 32,
        run: ch05::run,
    },
    Chapter {
        book: "Genesis",
        number: 6,
        title: "Instructions for the ark",
        verses: 22,
        run: ch06::run,
    },
    Chapter {
        book: "Genesis",
        number: 7,
        title: "The flood arrives",
        verses: 24,
        run: ch07::run,
    },
    Chapter {
        book: "Genesis",
        number: 8,
        title: "The waters recede",
        verses: 22,
        run: ch08::run,
    },
    Chapter {
        book: "Genesis",
        number: 9,
        title: "The covenant of the bow",
        verses: 29,
        run: ch09::run,
    },
    Chapter {
        book: "Genesis",
        number: 10,
        title: "The table of nations",
        verses: 32,
        run: ch10::run,
    },
    Chapter {
        book: "Genesis",
        number: 11,
        title: "Babel and the line of Shem",
        verses: 32,
        run: ch11::run,
    },
    Chapter {
        book: "Genesis",
        number: 12,
        title: "Abram goes to Canaan and Egypt",
        verses: 20,
        run: ch12::run,
    },
    Chapter {
        book: "Genesis",
        number: 13,
        title: "Abram and Lot separate",
        verses: 18,
        run: ch13::run,
    },
    Chapter {
        book: "Genesis",
        number: 14,
        title: "Lot rescued and Abram blessed",
        verses: 24,
        run: ch14::run,
    },
    Chapter {
        book: "Genesis",
        number: 15,
        title: "The covenant with Abram",
        verses: 21,
        run: ch15::run,
    },
    Chapter {
        book: "Genesis",
        number: 16,
        title: "Hagar and Ishmael",
        verses: 16,
        run: ch16::run,
    },
    Chapter {
        book: "Genesis",
        number: 17,
        title: "Abraham, Sarah, and the covenant sign",
        verses: 27,
        run: ch17::run,
    },
    Chapter {
        book: "Genesis",
        number: 18,
        title: "Visitors at Mamre and a plea for Sodom",
        verses: 33,
        run: ch18::run,
    },
    Chapter {
        book: "Genesis",
        number: 19,
        title: "Lot leaves Sodom",
        verses: 38,
        run: ch19::run,
    },
    Chapter {
        book: "Genesis",
        number: 20,
        title: "Abraham and Abimelech",
        verses: 18,
        run: ch20::run,
    },
    Chapter {
        book: "Genesis",
        number: 21,
        title: "The promise fulfilled and the oath at Beersheba",
        verses: 34,
        run: ch21::run,
    },
    Chapter {
        book: "Genesis",
        number: 22,
        title: "Isaac is spared",
        verses: 24,
        run: ch22::run,
    },
    Chapter {
        book: "Genesis",
        number: 23,
        title: "Sarah’s burial and the Machpelah deed",
        verses: 20,
        run: ch23::run,
    },
    Chapter {
        book: "Genesis",
        number: 24,
        title: "Rebekah comes to Isaac",
        verses: 67,
        run: ch24::run,
    },
    Chapter {
        book: "Genesis",
        number: 25,
        title: "Abraham buried; the twins and the birthright",
        verses: 34,
        run: ch25::run,
    },
    Chapter {
        book: "Genesis",
        number: 26,
        title: "Isaac’s wells and oath",
        verses: 35,
        run: ch26::run,
    },
    Chapter {
        book: "Genesis",
        number: 27,
        title: "Jacob receives Isaac’s blessing",
        verses: 46,
        run: ch27::run,
    },
    Chapter {
        book: "Genesis",
        number: 28,
        title: "Jacob’s vow at Bethel",
        verses: 22,
        run: ch28::run,
    },
    Chapter {
        book: "Genesis",
        number: 29,
        title: "Jacob’s marriages and Leah’s sons",
        verses: 35,
        run: ch29::run,
    },
    Chapter {
        book: "Genesis",
        number: 30,
        title: "Jacob’s children and flock wages",
        verses: 43,
        run: ch30::run,
    },
    Chapter {
        book: "Genesis",
        number: 31,
        title: "The return from Laban",
        verses: 55,
        run: ch31::run,
    },
    Chapter {
        book: "Genesis",
        number: 32,
        title: "Mahanaim, the gift, and Peniel",
        verses: 32,
        run: ch32::run,
    },
    Chapter {
        book: "Genesis",
        number: 33,
        title: "Reconciliation and the return to Canaan",
        verses: 20,
        run: ch33::run,
    },
    Chapter {
        book: "Genesis",
        number: 34,
        title: "Dinah and the city of Shechem",
        verses: 31,
        run: ch34::run,
    },
    Chapter {
        book: "Genesis",
        number: 35,
        title: "Back to Bethel; Benjamin is born",
        verses: 29,
        run: ch35::run,
    },
    Chapter {
        book: "Genesis",
        number: 36,
        title: "The line and chiefs of Edom",
        verses: 43,
        run: ch36::run,
    },
    Chapter {
        book: "Genesis",
        number: 37,
        title: "Joseph is taken to Egypt",
        verses: 36,
        run: ch37::run,
    },
    Chapter {
        book: "Genesis",
        number: 38,
        title: "Judah and Tamar’s pledge",
        verses: 30,
        run: ch38::run,
    },
    Chapter {
        book: "Genesis",
        number: 39,
        title: "Joseph in Potiphar’s house and in prison",
        verses: 23,
        run: ch39::run,
    },
    Chapter {
        book: "Genesis",
        number: 40,
        title: "The two prisoners’ dreams",
        verses: 23,
        run: ch40::run,
    },
    Chapter {
        book: "Genesis",
        number: 41,
        title: "Pharaoh’s dreams and Egypt’s reserve",
        verses: 57,
        run: ch41::run,
    },
    Chapter {
        book: "Genesis",
        number: 42,
        title: "The first journey for grain",
        verses: 38,
        run: ch42::run,
    },
    Chapter {
        book: "Genesis",
        number: 43,
        title: "The second journey and Simeon’s release",
        verses: 34,
        run: ch43::run,
    },
    Chapter {
        book: "Genesis",
        number: 44,
        title: "The cup and Judah’s offer",
        verses: 34,
        run: ch44::run,
    },
    Chapter {
        book: "Genesis",
        number: 45,
        title: "Joseph reveals himself",
        verses: 28,
        run: ch45::run,
    },
    Chapter {
        book: "Genesis",
        number: 46,
        title: "The household enters Egypt",
        verses: 34,
        run: ch46::run,
    },
    Chapter {
        book: "Genesis",
        number: 47,
        title: "Goshen and the famine settlement",
        verses: 31,
        run: ch47::run,
    },
    Chapter {
        book: "Genesis",
        number: 48,
        title: "Ephraim before Manasseh",
        verses: 22,
        run: ch48::run,
    },
    Chapter {
        book: "Genesis",
        number: 49,
        title: "The blessings and death of Israel",
        verses: 33,
        run: ch49::run,
    },
    Chapter {
        book: "Genesis",
        number: 50,
        title: "Two burials and Joseph’s oath",
        verses: 26,
        run: ch50::run,
    },
];
