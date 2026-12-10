use crate::Trace;

#[derive(Default)]
struct World {
    day: u8,
    light: bool,
    sky: bool,
    dry_land: bool,
    plants: Vec<&'static str>,
    lights: Vec<(&'static str, &'static str)>,
    habitats: Vec<(&'static str, &'static str)>,
    humans_in_divine_image: bool,
}

impl World {
    // Genesis 1 closes each day with evening and morning, not a clock time.
    fn end_day(&mut self, trace: &mut Trace, verse: u16, prelude: &str) {
        self.day += 1;
        trace.note(
            verse,
            format!("{prelude}Evening and morning. Day {} complete.", self.day),
        );
    }

    fn seed_land(&mut self, trace: &mut Trace) {
        assert!(
            self.dry_land,
            "the land must appear before it can yield plants"
        );
        self.plants
            .extend(["grass", "seed-bearing herbs", "fruit trees with seed"]);
        trace.note(
            12,
            format!(
                "The land yields {} by their kinds. God sees that it is good.",
                self.plants.join(", ")
            ),
        );
    }

    fn place_lights(&mut self, trace: &mut Trace) {
        assert!(
            self.sky && self.light,
            "the sky and day/night precede the lights"
        );
        self.lights.extend([
            ("greater light", "day"),
            ("lesser light", "night"),
            ("stars", "sky"),
        ]);
        let assigned = self
            .lights
            .iter()
            .map(|(light, role)| format!("{light} → {role}"))
            .collect::<Vec<_>>();
        trace.note(16, assigned.join("; "));
    }

    fn stock_habitat(&mut self, realm: &'static str, kind: &'static str) {
        assert!(match realm {
            "sky" | "sea" => self.sky,
            "earth" => self.dry_land,
            _ => false,
        });
        self.habitats.push((realm, kind));
    }
}

pub fn run() -> Trace {
    let mut world = World::default();
    let mut trace = Trace::default();
    trace.note(1, "God creates the heavens and the earth.");
    trace.note(
        2,
        "Earth has no form; darkness lies over the deep. God's Spirit hovers over the waters.",
    );

    // 1:3–5. Light and the day/night distinction precede the luminaries.
    world.light = true;
    trace.note(3, "God calls for light, and light appears.");
    trace.note(
        4,
        "God sees that the light is good and separates it from darkness.",
    );
    world.end_day(
        &mut trace,
        5,
        "Light is called day; darkness is called night. ",
    );

    trace.note(6, "God calls for an expanse between the waters.");
    world.sky = true;
    trace.note(
        7,
        "The expanse separates the waters below from the waters above.",
    );
    // 1:8 calls the expanse sky; 1:9 only gathers the waters below it.
    world.end_day(&mut trace, 8, "God names it sky. ");
    world.dry_land = true;
    trace.note(
        9,
        "Waters below the sky gather in one place; dry land appears.",
    );
    trace.note(
        10,
        "God names the dry land earth, the waters seas, and sees that it is good.",
    );
    trace.note(11, "God calls for grass, seed-bearing herbs, and trees bearing seeded fruit of their own kinds.");
    world.seed_land(&mut trace);
    world.end_day(&mut trace, 13, "");

    trace.note(14, "God calls for lights in the sky to mark seasons, days, and years, and distinguish day from night.");
    trace.note(15, "Those lights are to illuminate the earth; it is so.");
    world.place_lights(&mut trace);
    trace.note(
        17,
        "God places the lights in the expanse to illuminate the earth.",
    );
    trace.note(
        18,
        "They govern day and night and separate light from darkness. God sees that it is good.",
    );
    world.end_day(&mut trace, 19, "");

    trace.note(
        20,
        "God calls for life in the waters and birds in the open sky.",
    );
    world.stock_habitat("sea", "great sea creatures and all moving water life");
    world.stock_habitat("sky", "winged birds");
    trace.note(
        21,
        format!(
            "God creates {} by their kinds, and sees that it is good.",
            world
                .habitats
                .iter()
                .map(|(_, kind)| *kind)
                .collect::<Vec<_>>()
                .join(" and ")
        ),
    );
    trace.note(
        22,
        "God blesses them to multiply and fill the seas and the earth.",
    );
    world.end_day(&mut trace, 23, "");

    trace.note(
        24,
        "God calls for life on the land: livestock, wild animals, and creeping things.",
    );
    for kind in ["livestock", "wild animals", "creeping things"] {
        world.stock_habitat("earth", kind);
    }
    trace.note(
        25,
        format!(
            "God makes {} by kind and sees that it is good.",
            world
                .habitats
                .iter()
                .filter_map(|(realm, kind)| (*realm == "earth").then_some(*kind))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    );
    trace.note(26, "God wills to make humanity in the divine image, to have dominion over the earth, fish, birds, livestock, and creeping things.");
    world.humans_in_divine_image = true;
    trace.note(
        27,
        "God creates humanity in the divine image, male and female.",
    );
    assert!(world.humans_in_divine_image && !world.habitats.is_empty());
    trace.note(
        28,
        "God blesses them to multiply, fill and subdue the earth, and govern the living creatures.",
    );
    assert!(!world.plants.is_empty());
    trace.note(
        29,
        "God assigns seed-bearing herbs and seeded fruit trees to humans for food.",
    );
    trace.note(
        30,
        "God assigns green plants to the beasts, birds, and creeping creatures for food.",
    );
    world.end_day(&mut trace, 31, "God sees that all of it is very good. ");
    trace
}
