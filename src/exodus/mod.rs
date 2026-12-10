use crate::Chapter;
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

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Exodus",
        number: 1,
        title: "Egypt oppresses the Israelites",
        verses: 22,
        run: ch01::run,
    },
    Chapter {
        book: "Exodus",
        number: 2,
        title: "Moses is spared and flees to Midian",
        verses: 25,
        run: ch02::run,
    },
    Chapter {
        book: "Exodus",
        number: 3,
        title: "Moses is called at Horeb",
        verses: 22,
        run: ch03::run,
    },
    Chapter {
        book: "Exodus",
        number: 4,
        title: "Signs and the appointment of Aaron",
        verses: 31,
        run: ch04::run,
    },
    Chapter {
        book: "Exodus",
        number: 5,
        title: "Refusal and the brick quota",
        verses: 23,
        run: ch05::run,
    },
    Chapter {
        book: "Exodus",
        number: 6,
        title: "The renewed commission and Levitical genealogy",
        verses: 30,
        run: ch06::run,
    },
    Chapter {
        book: "Exodus",
        number: 7,
        title: "Signs before Pharaoh and the Nile struck",
        verses: 25,
        run: ch07::run,
    },
    Chapter {
        book: "Exodus",
        number: 8,
        title: "Frogs, lice, and swarms",
        verses: 32,
        run: ch08::run,
    },
    Chapter {
        book: "Exodus",
        number: 9,
        title: "Disease, boils, and hail",
        verses: 35,
        run: ch09::run,
    },
    Chapter {
        book: "Exodus",
        number: 10,
        title: "Locusts and darkness",
        verses: 29,
        run: ch10::run,
    },
    Chapter {
        book: "Exodus",
        number: 11,
        title: "One final plague announced",
        verses: 10,
        run: ch11::run,
    },
    Chapter {
        book: "Exodus",
        number: 12,
        title: "Passover and Departure",
        verses: 51,
        run: ch12::run,
    },
    Chapter {
        book: "Exodus",
        number: 13,
        title: "Remembering the Exodus",
        verses: 22,
        run: ch13::run,
    },
    Chapter {
        book: "Exodus",
        number: 14,
        title: "Crossing the Sea",
        verses: 31,
        run: ch14::run,
    },
    Chapter {
        book: "Exodus",
        number: 15,
        title: "The Song and the Springs",
        verses: 27,
        run: ch15::run,
    },
    Chapter {
        book: "Exodus",
        number: 16,
        title: "Manna and the Sabbath",
        verses: 36,
        run: ch16::run,
    },
    Chapter {
        book: "Exodus",
        number: 17,
        title: "Water from the Rock and Amalek",
        verses: 16,
        run: ch17::run,
    },
    Chapter {
        book: "Exodus",
        number: 18,
        title: "Jethro and the Judges",
        verses: 27,
        run: ch18::run,
    },
    Chapter {
        book: "Exodus",
        number: 19,
        title: "At Mount Sinai",
        verses: 25,
        run: ch19::run,
    },
    Chapter {
        book: "Exodus",
        number: 20,
        title: "The Ten Words",
        verses: 26,
        run: ch20::run,
    },
    Chapter {
        book: "Exodus",
        number: 21,
        title: "Ordinances for Disputes",
        verses: 36,
        run: ch21::run,
    },
    Chapter {
        book: "Exodus",
        number: 22,
        title: "Restitution and Care for the Vulnerable",
        verses: 31,
        run: ch22::run,
    },
    Chapter {
        book: "Exodus",
        number: 23,
        title: "Justice, Rest and Festivals",
        verses: 33,
        run: ch23::run,
    },
    Chapter {
        book: "Exodus",
        number: 24,
        title: "The Covenant Ratified",
        verses: 18,
        run: ch24::run,
    },
    Chapter {
        book: "Exodus",
        number: 25,
        title: "Pattern of the Sanctuary",
        verses: 40,
        run: ch25::run,
    },
    Chapter {
        book: "Exodus",
        number: 26,
        title: "Fabric, Framework and Veil",
        verses: 37,
        run: ch26::run,
    },
    Chapter {
        book: "Exodus",
        number: 27,
        title: "Altar, Courtyard and Light",
        verses: 21,
        run: ch27::run,
    },
    Chapter {
        book: "Exodus",
        number: 28,
        title: "Priestly Garments",
        verses: 43,
        run: ch28::run,
    },
    Chapter {
        book: "Exodus",
        number: 29,
        title: "Consecration and Daily Offerings",
        verses: 46,
        run: ch29::run,
    },
    Chapter {
        book: "Exodus",
        number: 30,
        title: "Incense, Basin and Census Offering",
        verses: 38,
        run: ch30::run,
    },
    Chapter {
        book: "Exodus",
        number: 31,
        title: "Artisans, Sabbath and the Tablets",
        verses: 18,
        run: ch31::run,
    },
    Chapter {
        book: "Exodus",
        number: 32,
        title: "The Golden Calf",
        verses: 35,
        run: ch32::run,
    },
    Chapter {
        book: "Exodus",
        number: 33,
        title: "The Tent Outside the Camp",
        verses: 23,
        run: ch33::run,
    },
    Chapter {
        book: "Exodus",
        number: 34,
        title: "The Covenant Renewed",
        verses: 35,
        run: ch34::run,
    },
    Chapter {
        book: "Exodus",
        number: 35,
        title: "Willing Offerings and Skilled Workers",
        verses: 35,
        run: ch35::run,
    },
    Chapter {
        book: "Exodus",
        number: 36,
        title: "The Tent Components Built",
        verses: 38,
        run: ch36::run,
    },
    Chapter {
        book: "Exodus",
        number: 37,
        title: "Ark and Furnishings Built",
        verses: 29,
        run: ch37::run,
    },
    Chapter {
        book: "Exodus",
        number: 38,
        title: "Courtyard and Material Account",
        verses: 31,
        run: ch38::run,
    },
    Chapter {
        book: "Exodus",
        number: 39,
        title: "Garments and Inspection",
        verses: 43,
        run: ch39::run,
    },
    Chapter {
        book: "Exodus",
        number: 40,
        title: "The Sanctuary Raised",
        verses: 38,
        run: ch40::run,
    },
];
