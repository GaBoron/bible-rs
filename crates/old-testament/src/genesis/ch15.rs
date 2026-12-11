use bible_core::abraham::ExilePromise;
use crate::world::ABRAHAM;
use crate::{Heir, Trace, World};

struct Offering {
    animal: &'static str,
    age_years: Option<u8>,
}

impl Offering {
    /// 15:9–10 places the larger animals in halves and leaves the birds whole.
    fn halves(&self) -> u8 {
        if self.age_years.is_some() { 2 } else { 1 }
    }

    fn describe(&self) -> String {
        match self.age_years {
            Some(age) => format!("{} ({age} years)", self.animal),
            None => self.animal.to_owned(),
        }
    }
}

pub fn run(world: &mut World, t: &mut Trace) {
    assert_eq!(world.children_of(ABRAHAM).count(), 0);
    t.note(
        1,
        "In a vision the LORD tells Abram not to fear: God is his shield and great reward.",
    );
    t.note(
        2,
        "Abram asks what he can be given while childless and with Eliezer of Damascus to inherit.",
    );
    world.covenants.abraham_heir = Some(Heir::Household);
    t.note(
        3,
        "Abram says one born in his household stands to inherit because he has no child.",
    );
    world.covenants.abraham_heir = Some(Heir::AbramOffspring);
    t.note(
        4,
        "The LORD says the heir will come from Abram himself, not the household heir.",
    );
    t.note(
        5,
        "Outside, God asks Abram to count the stars if he can: his offspring will be like them.",
    );
    t.note(
        6,
        "Abram trusts the LORD, who counts it to him as righteousness.",
    );
    t.note(7,"The LORD identifies himself as the one who brought Abram from Ur of the Chaldees to inherit this land.");
    t.note(8, "Abram asks how he will know that he is to inherit it.");
    let offerings = [
        Offering {
            animal: "heifer",
            age_years: Some(3),
        },
        Offering {
            animal: "female goat",
            age_years: Some(3),
        },
        Offering {
            animal: "ram",
            age_years: Some(3),
        },
        Offering {
            animal: "turtledove",
            age_years: None,
        },
        Offering {
            animal: "young pigeon",
            age_years: None,
        },
    ];
    t.note(
        9,
        format!(
            "Abram is told to bring {}.",
            offerings
                .iter()
                .map(Offering::describe)
                .collect::<Vec<_>>()
                .join(", ")
        ),
    );
    assert_eq!(offerings.iter().map(Offering::halves).sum::<u8>(), 8);
    t.note(
        10,
        "He sets the halves opposite one another except for the two birds, which remain whole.",
    );
    t.note(11, "Abram drives scavenging birds away from the offerings.");
    t.note(
        12,
        "At sunset Abram falls into deep sleep, and terror and darkness descend.",
    );
    world.covenants.abraham_exile_promise = Some(ExilePromise {
        recipient: ABRAHAM, years_of_affliction_stated: 400, generation_of_return_stated: 4,
        service_in_other_land: true, leave_with_wealth: true,
    });
    t.note(13,"God tells him his offspring will live in a foreign land and endure four hundred years of bondage and affliction.");
    t.note(14,"God will judge the nation they serve, after which the descendants will leave with much wealth.");
    t.note(
        15,
        "Abram himself will go to his ancestors in peace and be buried at a good old age.",
    );
    t.note(16,"The fourth generation will return; the Amorites' wrongdoing has not yet reached its measure.");
    t.note(
        17,
        "After sunset a smoking furnace and flaming torch pass between the pieces.",
    );
    world.covenants.abraham_land = Some(("river of Egypt", "Euphrates"));
    world.places.extend(["river of Egypt", "Euphrates"]);
    t.note(18,"The LORD covenants to give Abram's descendants the land from the river of Egypt to the Euphrates.");
    t.note(
        19,
        "The named lands include those of the Kenites, Kenizzites, and Kadmonites.",
    );
    t.note(
        20,
        "They include those of the Hittites, Perizzites, and Rephaim.",
    );
    t.note(
        21,
        "They include those of the Amorites, Canaanites, Girgashites, and Jebusites.",
    );
}
