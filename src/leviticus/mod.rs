use crate::{Chapter, Trace};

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
pub mod state;

/// Preserve the speech of the lawgiver while running distinct state transitions.
/// Each line is indexed by its original verse; it is not parsed as an instruction.
pub(crate) fn trace_verses(source: &[&str], t: &mut Trace, mut act: impl FnMut(u16)) {
    for (index, line) in source.iter().copied().enumerate() {
        let verse = (index + 1) as u16;
        act(verse);
        t.note(verse, line);
    }
}

pub const CHAPTERS: &[Chapter] = &[
    Chapter {
        book: "Leviticus",
        number: 1,
        title: "Burnt offerings are prescribed at the Tent of Meeting",
        verses: 17,
        run: ch01::run,
    },
    Chapter {
        book: "Leviticus",
        number: 2,
        title: "Grain offerings and the salt of the covenant",
        verses: 16,
        run: ch02::run,
    },
    Chapter {
        book: "Leviticus",
        number: 3,
        title: "Peace offerings distinguish the altar portion from food",
        verses: 17,
        run: ch03::run,
    },
    Chapter {
        book: "Leviticus",
        number: 4,
        title: "Sin offerings vary by the responsible party",
        verses: 35,
        run: ch04::run,
    },
    Chapter {
        book: "Leviticus",
        number: 5,
        title: "Confession, means-based offerings, and repayment of holy property",
        verses: 19,
        run: ch05::run,
    },
    Chapter {
        book: "Leviticus",
        number: 6,
        title: "Restitution, altar fire, and rules for priests",
        verses: 30,
        run: ch06::run,
    },
    Chapter {
        book: "Leviticus",
        number: 7,
        title: "Offering portions and when peace-offering meat may be eaten",
        verses: 38,
        run: ch07::run,
    },
    Chapter {
        book: "Leviticus",
        number: 8,
        title: "Moses consecrates Aaron and his sons at the sanctuary",
        verses: 36,
        run: ch08::run,
    },
    Chapter {
        book: "Leviticus",
        number: 9,
        title: "Aaron begins service on the eighth day; the glory appears",
        verses: 24,
        run: ch09::run,
    },
    Chapter {
        book: "Leviticus",
        number: 10,
        title: "Nadab and Abihu die; Aaron answers for the congregation's goat",
        verses: 20,
        run: ch10::run,
    },
    Chapter {
        book: "Leviticus",
        number: 11,
        title: "Ritual distinctions among animals and their carcasses",
        verses: 47,
        run: ch11::run,
    },
    Chapter {
        book: "Leviticus",
        number: 12,
        title: "Two postpartum periods and an affordable offering",
        verses: 8,
        run: ch12::run,
    },
    Chapter {
        book: "Leviticus",
        number: 13,
        title: "Priestly inspection and time-limited re-examination",
        verses: 59,
        run: ch13::run,
    },
    Chapter {
        book: "Leviticus",
        number: 14,
        title: "Return to camp and the procedure for affected houses in Canaan",
        verses: 57,
        run: ch14::run,
    },
    Chapter {
        book: "Leviticus",
        number: 15,
        title: "Bodily discharges and ritual washing",
        verses: 33,
        run: ch15::run,
    },
    Chapter {
        book: "Leviticus",
        number: 16,
        title: "After the deaths, atonement and limits on entry within the veil",
        verses: 34,
        run: ch16::run,
    },
    Chapter {
        book: "Leviticus",
        number: 17,
        title: "Sacrificial access at the Tent and the prohibition on blood",
        verses: 16,
        run: ch17::run,
    },
    Chapter {
        book: "Leviticus",
        number: 18,
        title: "Canaan's future inhabitants receive obligations, not an enacted judgment",
        verses: 30,
        run: ch18::run,
    },
    Chapter {
        book: "Leviticus",
        number: 19,
        title: "Gleaning, neighbourly duties, and honest measures",
        verses: 37,
        run: ch19::run,
    },
    Chapter {
        book: "Leviticus",
        number: 20,
        title: "Sanctions and renewed distinctions for Israel",
        verses: 27,
        run: ch20::run,
    },
    Chapter {
        book: "Leviticus",
        number: 21,
        title: "The priests' holy food and access to the altar are distinct",
        verses: 24,
        run: ch21::run,
    },
    Chapter {
        book: "Leviticus",
        number: 22,
        title: "Eligibility for holy food and acceptable offerings",
        verses: 33,
        run: ch22::run,
    },
    Chapter {
        book: "Leviticus",
        number: 23,
        title: "The feasts are ordered without advancing the Sinai calendar",
        verses: 44,
        run: ch23::run,
    },
    Chapter {
        book: "Leviticus",
        number: 24,
        title: "Lamps, bread, and the case held for judgment",
        verses: 23,
        run: ch24::run,
    },
    Chapter {
        book: "Leviticus",
        number: 25,
        title: "Land Sabbath, Jubilee, and redemption rules from Sinai",
        verses: 55,
        run: ch25::run,
    },
    Chapter {
        book: "Leviticus",
        number: 26,
        title: "Conditional blessings, warnings, and remembrance of the covenant",
        verses: 46,
        run: ch26::run,
    },
    Chapter {
        book: "Leviticus",
        number: 27,
        title: "Vow valuations, Jubilee adjustments, and tithes close the book",
        verses: 34,
        run: ch27::run,
    },
];
