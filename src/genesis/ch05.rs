use crate::Trace;

struct Generation {
    verse: u16,
    parent: &'static str,
    child: &'static str,
    before: u16,
    after: u16,
}

impl Generation {
    fn lifespan(&self) -> u16 {
        self.before + self.after
    }

    fn ordinary_record(&self, t: &mut Trace) {
        t.note(
            self.verse,
            format!(
                "At {}, {} fathers {}.",
                self.before, self.parent, self.child
            ),
        );
        t.note(
            self.verse + 1,
            format!(
                "{} lives {} more years and has other sons and daughters.",
                self.parent, self.after
            ),
        );
        t.note(
            self.verse + 2,
            format!(
                "{} lives {} years in all, then dies.",
                self.parent,
                self.lifespan()
            ),
        );
    }
}

pub fn run() -> Trace {
    let mut t = Trace::default();
    t.note(
        1,
        "Adam's genealogy begins with God creating humanity in his likeness.",
    );
    t.note(
        2,
        "God creates male and female, blesses them, and names them Adam on that day.",
    );
    // 5:3–20 repeats a birth / remaining years / total structure. The total is calculated.
    let line = [
        Generation {
            verse: 3,
            parent: "Adam",
            child: "Seth",
            before: 130,
            after: 800,
        },
        Generation {
            verse: 6,
            parent: "Seth",
            child: "Enosh",
            before: 105,
            after: 807,
        },
        Generation {
            verse: 9,
            parent: "Enosh",
            child: "Kenan",
            before: 90,
            after: 815,
        },
        Generation {
            verse: 12,
            parent: "Kenan",
            child: "Mahalalel",
            before: 70,
            after: 840,
        },
        Generation {
            verse: 15,
            parent: "Mahalalel",
            child: "Jared",
            before: 65,
            after: 830,
        },
        Generation {
            verse: 18,
            parent: "Jared",
            child: "Enoch",
            before: 162,
            after: 800,
        },
    ];
    t.note(
        3,
        format!(
            "At {}, Adam fathers Seth in his own likeness and image.",
            line[0].before
        ),
    );
    t.note(
        4,
        format!(
            "After Seth is born, Adam lives {} years and has other sons and daughters.",
            line[0].after
        ),
    );
    t.note(
        5,
        format!("Adam lives {} years and dies.", line[0].lifespan()),
    );
    for g in &line[1..] {
        g.ordinary_record(&mut t);
    }

    // 5:21–24 breaks the formula: the record says that God took Enoch, not that he died.
    let enoch = Generation {
        verse: 21,
        parent: "Enoch",
        child: "Methuselah",
        before: 65,
        after: 300,
    };
    t.note(
        21,
        format!(
            "{} fathers {} at {}.",
            enoch.parent, enoch.child, enoch.before
        ),
    );
    t.note(
        22,
        format!(
            "After the birth, Enoch walks with God for {} years and has more children.",
            enoch.after
        ),
    );
    t.note(23, format!("Enoch's total is {} years.", enoch.lifespan()));
    t.note(
        24,
        "Enoch walks with God and is not found, because God takes him.",
    );
    Generation {
        verse: 25,
        parent: "Methuselah",
        child: "Lamech",
        before: 187,
        after: 782,
    }
    .ordinary_record(&mut t);
    let lamech = Generation {
        verse: 28,
        parent: "Lamech",
        child: "Noah",
        before: 182,
        after: 595,
    };
    t.note(
        28,
        format!("{} fathers a son at {}.", lamech.parent, lamech.before),
    );
    t.note(
        29,
        "He names him Noah, hoping for comfort from the work and toil of the cursed ground.",
    );
    t.note(
        30,
        format!(
            "Lamech lives {} years after Noah is born and has more children.",
            lamech.after
        ),
    );
    t.note(
        31,
        format!(
            "Lamech lives {} years in all, then dies.",
            lamech.lifespan()
        ),
    );
    t.note(
        32,
        "Noah is five hundred years old when the genealogy names his sons: Shem, Ham, and Japheth.",
    );
    t
}
