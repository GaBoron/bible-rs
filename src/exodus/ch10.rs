use crate::world::{DepartureOffer, Plague};
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    t.note(1,"The LORD sends Moses back so that signs will be shown in the face of Pharaoh's hardened household.");
    t.note(
        2,
        "The signs are to be told to children and grandchildren so they know the LORD.",
    );
    t.note(
        3,
        "Moses and Aaron confront Pharaoh's refusal to humble himself and again demand release.",
    );
    t.note(4, "If he refuses, locusts will arrive tomorrow.");
    let prior_survivors = w.exodus.surviving_crops.iter().copied().collect::<Vec<_>>();
    t.note(
        5,
        format!(
            "They will consume what the hail left, including {}, and the field's remaining growth.",
            prior_survivors.join(" and ")
        ),
    );
    t.note(
        6,
        "They will invade houses in numbers never seen before. Moses leaves Pharaoh.",
    );
    t.note(
        7,
        "Pharaoh's servants urge him to let the people go and see how Egypt is being ruined.",
    );
    t.note(
        8,
        "Pharaoh calls Moses and Aaron back and asks who will leave.",
    );
    t.note(
        9,
        "Moses says young and old, sons and daughters, flocks and herds must all go for the feast.",
    );
    t.note(
        10,
        "Pharaoh refuses to let them take their children and accuses them of wrongful intent.",
    );
    w.exodus.departure_offer = Some(DepartureOffer::MenOnly);
    t.note(
        11,
        "He offers to let only the men go, then drives Moses and Aaron away.",
    );
    t.note(
        12,
        "The LORD commands the sign against the vegetation spared by hail.",
    );
    t.note(13, "An east wind brings the locusts by morning.");
    w.exodus.plagues_seen.push(Plague::Locusts);
    t.note(14, "Locusts settle over Egypt in unprecedented numbers.");
    // The new loss acts on the actual survivors from the hail chapter.
    w.exodus.struck_crops.append(&mut w.exodus.surviving_crops);
    t.note(15,"The swarm darkens the ground and eats what the hail left; no green growth remains in the fields.");
    t.note(
        16,
        "Pharaoh calls Moses and Aaron in haste and confesses wrongdoing.",
    );
    t.note(
        17,
        "He asks forgiveness and asks the LORD to remove this mortal threat.",
    );
    t.note(18, "Moses leaves him and prays.");
    t.note(
        19,
        "A strong west wind takes the locusts out of Egypt, leaving none.",
    );
    w.exodus.departure_offer = None;
    t.note(
        20,
        "Pharaoh's heart hardens and he does not release the people.",
    );
    t.note(
        21,
        "The LORD announces darkness over Egypt thick enough to feel.",
    );
    w.exodus.plagues_seen.push(Plague::Darkness);
    t.note(22, "The darkness covers Egypt for three days.");
    t.note(
        23,
        "Egyptians remain where they are in the darkness, but Israel has light at home.",
    );
    w.exodus.departure_offer = Some(DepartureOffer::WithoutLivestock);
    t.note(24,"Pharaoh offers to let the people and children worship, but only if they leave the livestock behind.");
    t.note(
        25,
        "Moses says Pharaoh must allow the offerings needed for worship.",
    );
    t.note(26,"Israel will leave no animal behind, since they do not yet know what the LORD will require of them.");
    w.exodus.departure_offer = None;
    t.note(27, "Pharaoh again refuses to release them.");
    t.note(
        28,
        "He orders Moses out and threatens him with death if he returns.",
    );
    t.note(
        29,
        "Moses answers that he will not see Pharaoh's face again.",
    );
}
