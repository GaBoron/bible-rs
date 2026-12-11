# bible-rs

> **In the beginning, there was `World::default()`.**
>
> And the world was without form, and darkness was upon the face of memory.
> And the compiler said, Let there be light; and there was light.

**For the memory safety of all humanity, we have rewritten the Bible in Rust.**

And behold, the old world had many languages, and its builders spoke of a better world to come. Yet their pointers wandered, their references outlived their appointed days, and their works were given over to undefined behavior.

Therefore we took up Rust, that we might lay the foundations of a new world. Not merely a world in which the scriptures could be read, but one in which their histories could be executed, their laws called upon, and their consequences remembered.

From the first light of Genesis to the last invitation of Revelation, the whole canon dwells in Rust. The work is finished; the world is ready to be run.

## The Two Testaments

And the books of the old covenant were gathered together, and the books of the new covenant were gathered together. Yet there were not two worlds, for all things came to pass within one `World`.

<details>
<summary>The Old Testament</summary>

[Genesis](crates/old-testament/src/genesis/) · [Exodus](crates/old-testament/src/exodus/) · [Leviticus](crates/old-testament/src/leviticus/) · [Numbers](crates/old-testament/src/numbers/) · [Deuteronomy](crates/old-testament/src/deuteronomy/) · [Joshua](crates/old-testament/src/joshua/)  
[Judges](crates/old-testament/src/judges/) · [Ruth](crates/old-testament/src/ruth/) · [1 Samuel](crates/old-testament/src/samuel1/) · [2 Samuel](crates/old-testament/src/samuel2/) · [1 Kings](crates/old-testament/src/kings1/) · [2 Kings](crates/old-testament/src/kings2/)  
[1 Chronicles](crates/old-testament/src/chronicles1/) · [2 Chronicles](crates/old-testament/src/chronicles2/) · [Ezra](crates/old-testament/src/ezra/) · [Nehemiah](crates/old-testament/src/nehemiah/) · [Esther](crates/old-testament/src/esther/) · [Job](crates/old-testament/src/job/)  
[Psalms](crates/old-testament/src/psalms/) · [Proverbs](crates/old-testament/src/proverbs/) · [Ecclesiastes](crates/old-testament/src/ecclesiastes/) · [Song of Solomon](crates/old-testament/src/song/) · [Isaiah](crates/old-testament/src/isaiah/) · [Jeremiah](crates/old-testament/src/jeremiah/)  
[Lamentations](crates/old-testament/src/lamentations/) · [Ezekiel](crates/old-testament/src/ezekiel/) · [Daniel](crates/old-testament/src/daniel/) · [Hosea](crates/old-testament/src/hosea/) · [Joel](crates/old-testament/src/joel/) · [Amos](crates/old-testament/src/amos/)  
[Obadiah](crates/old-testament/src/obadiah/) · [Jonah](crates/old-testament/src/jonah/) · [Micah](crates/old-testament/src/micah/) · [Nahum](crates/old-testament/src/nahum/) · [Habakkuk](crates/old-testament/src/habakkuk/) · [Zephaniah](crates/old-testament/src/zephaniah/)  
[Haggai](crates/old-testament/src/haggai/) · [Zechariah](crates/old-testament/src/zechariah/) · [Malachi](crates/old-testament/src/malachi/)

</details>

<details>
<summary>The New Testament</summary>

[Matthew](crates/new-testament/src/matthew/) · [Mark](crates/new-testament/src/mark/) · [Luke](crates/new-testament/src/luke/) · [John](crates/new-testament/src/john/) · [Acts](crates/new-testament/src/acts/) · [Romans](crates/new-testament/src/romans/)  
[1 Corinthians](crates/new-testament/src/corinthians1/) · [2 Corinthians](crates/new-testament/src/corinthians2/) · [Galatians](crates/new-testament/src/galatians/) · [Ephesians](crates/new-testament/src/ephesians/) · [Philippians](crates/new-testament/src/philippians/) · [Colossians](crates/new-testament/src/colossians/)  
[1 Thessalonians](crates/new-testament/src/thessalonians1/) · [2 Thessalonians](crates/new-testament/src/thessalonians2/) · [1 Timothy](crates/new-testament/src/timothy1/) · [2 Timothy](crates/new-testament/src/timothy2/) · [Titus](crates/new-testament/src/titus/) · [Philemon](crates/new-testament/src/philemon/)  
[Hebrews](crates/new-testament/src/hebrews/) · [James](crates/new-testament/src/james/) · [1 Peter](crates/new-testament/src/peter1/) · [2 Peter](crates/new-testament/src/peter2/) · [1 John](crates/new-testament/src/john1/) · [2 John](crates/new-testament/src/john2/)  
[3 John](crates/new-testament/src/john3/) · [Jude](crates/new-testament/src/jude/) · [Revelation](crates/new-testament/src/revelation/)

</details>

## Let There Be Cargo

And unto all who would behold the new world, the compiler was given.

Take Rust 1.85 or newer, and enter the root of the repository. Call upon the beginning, or upon the end, and the world shall answer:

~~~sh
cargo run --locked -- Genesis 1
cargo run --locked -- Exodus 14
cargo run --locked -- "1 Samuel" 31
cargo run --locked -- Revelation 22
~~~

And if thou wouldst seek a book whose name thou knowest not:

~~~sh
cargo run --locked -- --list
~~~

The chapters that came before shall be executed in silence, and the verse-numbered account of the chapter thou hast sought shall be revealed.

## The Council of Crates

And the compiler divided the work into its appointed dwellings, each according to its purpose.

| Crate | Its appointed work |
| --- | --- |
| [`bible-core`](crates/core/) | To hold the common World, the Trace, and the forms of things that dwell therein. |
| [`bible-old-testament`](crates/old-testament/) | To keep the books of the old covenant. |
| [`bible-new-testament`](crates/new-testament/) | To keep the books of the new covenant. |
| [`bible-rs`](src/) | To unite both testaments in their canonical order and make them executable. |
| [`bible-audit-web`](tools/audit-web/) | To bear witness to the source text, apart from the runtime. |

And neither testament shall import the other, but both shall depend upon the common foundation. For there is one World, one canonical order, and one history of things that have come to pass.

## The World Shall Remember

And unto every chapter were given two mutable references:

~~~rust
fn run(world: &mut World, trace: &mut Trace)
~~~

The Trace shall declare what is written; the World shall retain what has come to pass.

Names may change, yet a person's identity shall endure. The land, the kinships, the buildings, and the covenants shall pass from chapter unto chapter. The Tabernacle built in Exodus shall not be built anew merely because Leviticus speaks of it. Neither shall the promise of Isaac become a birth before its time.

Let the law be proclaimed before its fulfillment, and let the fulfillment be recorded only when it is attested. A Jubilee proclaimed is not a field returned. A debt offered to be borne is not a debt already paid.

And when many witnesses speak of one event, the event shall not be enacted anew for each witness. The modeled arrest, death, burial, resurrection, and ascension of Jesus shall retain their attestations without repeating their consequences.

For the future shall be built upon a world that remembers its past, not upon a world that invents it.

## Ask, and It Shall Be Given You

Seek a name, and its recorded identity shall be made known unto thee. Seek an event, and its witnesses shall be brought forth. Seek the words of a prophet, and the recorded references shall be shown.

~~~sh
cargo run --locked -- --person Genesis 50 Joseph
cargo run --locked -- --world Genesis 2
cargo run --locked -- --event John 20 jesus-died
cargo run --locked -- --event John 18 jesus-arrested
cargo run --locked -- --event Acts 1 jesus-ascended
cargo run --locked -- --passages John 20
cargo run --locked -- --poem Lamentations 1
cargo run --locked -- --letter Philemon 1
cargo run --locked -- --references Matthew 2
~~~

The witnesses returned are those recorded through the requested chapter. Names and aliases are matched without regard to ASCII case; where many bear the same name, all exact matches shall be returned. A passage's literary form shall not be mistaken for an executed event.

## Thou Shalt Not Bear False Witness

And the builders were commanded: Thou shalt not add unto the record that which the record hath not given thee.

All sixty-six books, 1,189 chapters, and 31,103 numbered verse positions were checked against the pinned World English Bible edition. Yet the completeness of the canon is not the completeness of its interpretation.

Where an event can be faithfully modeled, let it be modeled. Where a law can be evaluated, let it be evaluated. Where the text is a song, a vision, a promise, or a matter of uncertainty, let it remain such. Not every verse changes the World, and not every event or ordinance has been formalized.

<details>
<summary>The testimony of the semantic audit</summary>

| Slice | Evidence and behavior | Still open |
| --- | --- | --- |
| Workspace migration | Original and migrated CLI bytes match for every chapter. Per-chapter World/Trace fingerprints match the initial revision before semantic changes. | This validates preservation, not the quality of inherited models. |
| Canon replay | A borrowed forward cursor runs the same transitions as one-off access and retains no per-chapter world snapshots. Rewinding replays from an empty world; unrecognized references leave the cursor alone. | Benchmark cold builds and mixed random access separately. |
| Passion (selected events) | Matthew 27:26,50,60 and 28:6,9; Mark 15:15,37,46 and 16:6; Luke 23:25,46,53 and 24:6,31; John 19:30,42 and 20:16. Death, burial, resurrection and release each have one canonical transition and preserved source citations. Announcements alone do not enact the events. | Remaining shared Gospel events, locally distinct details, dialogue and legal proceedings; do not force timings or witnesses into a single harmonization. |
| Ascension | Mark 16:19 (as printed in the pinned WEB), Luke 24:50–51 and Acts 1:3,9,12 share one transition. The right-hand description, Bethany departure setting, forty-day appearance period, cloud, and return from Olivet retain separate verse citations. | Canonical playback point is not a historical date; no harmonized route, time, or judgment about textual variants is asserted. |
| Arrest across four Gospels | Matthew 26:50, Mark 14:46, Luke 22:54 and John 18:12 apply custody once. Source-linked details keep the settings and each account’s sequence separate; later reading cannot restart custody after death and resurrection. | No harmonized timeline or identification of differently named locations is asserted. |
| Harvest laws and Ruth | Leviticus 19:9–10,23–25 and Deuteronomy 24:19–21 expose distinct reserve and orchard rules; Ruth 2 records Boaz’s instructions and what Ruth actually gathers, without treating a statute as an executed harvest. | Other prescriptions and harvest references remain unaudited. |
| Sinai civil ordinances | Exodus 21:33–36 and 22:1,4,10–15 yield callable remedies for pits, two oxen, theft, custody and borrowing. Missing oath/evidence or an unstated restitution rate does not acquire a default verdict. Evaluating a case does not create an injury, lawsuit or transfer. | Other penalties and ordinances in Exodus 21–23 still need individual source review. |
| Psalm 119 | All 22 WEB stanza headings with eight verses per stanza; exposes heading-to-verse boundaries without writing historical state, and preserves verse rendering. | Other acrostics and poetic structures not yet verified. |
| Lamentations 1–5 | Recovers 460 marked lines across all 154 verses from the pinned WEB (indentation and blank-line boundaries), with line-group queries and separate poetic rendering. The ordinary CLI keeps the same verse text and the laments do not advance World. | The edition’s English layout is not evidence for Hebrew metre or acrostic order; finer-grained voices and rhetorical shifts remain unaudited. |
| Philemon | Audits the complete letter: sender and co-sender, addressed persons and household assembly, conditional reception and repayment, voluntary consent, greetings, and guest-room request. The runtime records neither an invented debt nor a payment, manumission or trip. | Legal ownership, fulfillment, and the amount of any debt are unspecified. |
| Cross-testament citations | Matthew 2 preserves quoted recollection and lament as such, even when Matthew calls them fulfillment, and leaves the Nazareth source unresolved. Hebrews 8 links the tabernacle instructions and new-covenant promise without replaying history. | Remaining allusions and prophecy/fulfillment cases require individual evidence. |
| Numbers 7 | Restores the full verse wording and computes altar dedication totals from twelve recorded gifts. Reported 7:84–88 totals are kept separately from calculated totals. Earlier sanctuary erection remains a recollection; the census is not the count of gifts. | Remaining Numbers/Leviticus narrative structure; text abbreviations were repaired later in this work. |
| Ezra 1 | Models the release, handover, transport and itemized temple vessel counts. The six lines sum to 2,499, but 1:11 reports 5,400; both remain queryable, without a fabricated explanation or conflation with Ezra 8. | Other reported inventories, parallel records and historical identifiers. |

</details>

<details>
<summary>The testimony of Genesis</summary>

Sources are chapter/verse positions in the pinned World English Bible.
A row is an evidence review of the noted models, not a guarantee that every
action or every nuance in the chapter has been modeled. Unlisted chapters
are not included in this pass.

| Chapter | Reviewed evidence and state | Remaining limits |
| --- | --- | --- |
| 1 | 1:3–5, 9–13, 14–19 and 20–31: distinct stages, lights, plants and habitats; no dated chronology inferred. | Food assignments in 1:29–30 still presentation, not a comprehensive earlier dietary model. |
| 2 | 2:8–17: garden, rivers, access rule, and Adam's assignment to cultivate and keep it are separate. | Exact river routes and identifications are not asserted. |
| 3 | 3:6–7, 21–24: violation, clothing changes, removal and guarded access. Garden duty ends on expulsion; the sentence about mortality is not an immediate death. | Preserve the speech of 3:14–19 without fabricating outcomes. |
| 4 | 4:8, 15, 17–18, 23–24: Abel's death, Cain's sign, a city named for his son, and both parents of Enoch retained. Cain's wife has no invented given name or parents; Lamech's speech is not proof of a second grant or an identified victim. | The offerings and the activities associated with descendants are not yet itemized. |
| 5 | 5:3–32: named births and calculated lifespans; Enoch is taken, not recorded as dying. Cain's and Seth's Enoch and Lamech remain distinct people. | A genealogical heading does not give an exact birth date of each of Noah's three sons. |
| 6 | 6:14–22: one ark, with material, finish, coating, levels and side door; the covenant is promised, not yet established. | The text does not specify capacity or quantities of food; no structural or engineering simulation. |
| 7 | 7:2–3, 7–17, 24: requirements per animal kind, eight named or role-identified human passengers, onset date, rain duration and prevailing waters remain separate. | No grand animal total or absolute calendar is inferred. |
| 8 | 8:4–14, 16–22: resting, mountain tops, three relative dove observations, two distinct dryness reports, and actual disembarkation. Receding water is not permission to leave. | No absolute dove-flight dates, named animals or speculative hydrological model. |
| 9 | 9:3–4, 8–17, 20–29: callable food rule, covenant sign and scope; Noah's speech over Canaan is not executed as a social condition. | Tent incident details and different kinds of speech still need a richer model. |
| 10 | 10:8–12, 21–32: Nimrod has a personal parent relationship and his four original seats, distinct from the named Assyrian works in this edition. The table of peoples does not materialize a population. | No historical map or independent judgment about alternative translations of 10:11. |
| 11 | 11:2–9, 10–32: shared project material and intended city/tower, separate halt and scattering with no finished tower; numbers in Shem's lineage and the two Nahors remain distinct. | Speech groups are not synthesized; a later migration warrants a linked route rather than an inferred date. |
| 12 | 12:15–20: Sarai is taken, Pharaoh’s claim is preserved as a claim, the palace affliction and escorted departure are recorded; seven categories of benefits carry no invented quantity. | The Pharaoh is unnamed. His claim does not generate an enduring marriage record. |
| 13 | 13:5–12: the households separate. Lot’s tents reaching Sodom are distinct from his 14:12 residence in the city. | No precise pasture area is inferred. |
| 14 | 14:12–24: capture, message and release; 318 trained household men, three named allies, and the separate bread, wine and tenth at Salem’s encounter. Hebrews 7 cites this narrative rather than reenacting it. | A fraction is known, not the full value of the goods or the shares. |
| 15 | 15:13–16: a spoken promise specifies 400 years and the fourth generation, without setting a date or enforcing a second timer over Exodus. | Exact fulfillment chronology and the vision’s theological interpretation are not fixed by the runtime. |
| 16 | 16:1–3, 6–15: Hagar is Egyptian and attached to Sarai’s household; ten years in Canaan precede her marriage to Abram. The model does not infer where or when she joined that household. | The return command does not create a separately dated journey. |
| 17 | 17:10–14, 23–27: the recorded minimum and household eligibility are callable; observance by both groups and the named men is retained separately from the rule. | No headcount or Gregorian conversion appears in the source. |
| 18 | 18:23–32: all six agreed thresholds preserved in order. The callable condition answers a hypothetical, not how many righteous people were actually found. | The guests are not given invented personal names or a common identity with every visitor in the next account. |
| 19 | 19:16–24, 26, 30: four led out, changed refuge from the mountains to Zoar, Lot named at arrival, destruction after arrival, then the cave. | No invented fate or population count for the city or Lot’s unrecorded relatives. |
| 20 | 20:2, 7, 14–18: the Gerar episode is separate from Egypt; the order to restore Sarah, her actual return, a thousand silver pieces, and the household healing are distinct. | The exact weight of a piece and a more specific condition are not given. |
| 21 | 21:14–19, 25–32: Hagar’s water supply runs out and is refilled, independently of the later Beersheba well dispute. Seven lambs are testimony for the claim, not a purchase price. | The well Hagar saw is not identified with Abraham’s well. |
| 22 | 22:9–14, 19–24: the substitute and spared person have a durable outcome. The returning named party does not prove Isaac’s route; the family report keeps Nahor’s branch distinct. | No new geographic identification of the mountain or date inferred. |
| 23 | 23:16–20: the 400-shekel purchase, public title and actual burial are stored; Acts 7:16 can be queried next to this account and Joshua 24:32 without rewriting either owner or location. | No fabricated harmonization of the differently attributed purchases. |
| 24 | 24:10, 18–20, 57–58, 67: ten camels in the embassy and ten watered, selection based on the earlier kinship and observations, Rebekah’s own consent and the later marriage. | Does not infer the unnamed servant’s identity or all of Abraham’s camels. |
| 25 | 25:5–10, 29–34: estate and interment use the existing heirs and deed. Edom is an alias of Esau, and the sworn birthright exchange with food is distinct from the later blessing. | No amount for the earlier gifts to other sons is invented. |

**Closeout fixes outside the continuous review**

| Chapter | Verified correction | Deliberate limit |
| --- | --- | --- |
| 26 | 26:12 records the hundredfold crop as a ratio, and 26:15–18, 20–22, 31–33 do not overwrite Abraham’s existing well and oath. | No total yield or individual old well names are inferred. |
| 30–31 | 30:32–34 makes the initial coat rule callable without assigning a hypothetical unmarked goat to anyone. 31:7–8, 38–41 retain the reported 14 + 6 years and ten changes separately. | The sequence of amendments and animal counts are unrecorded. The model does not claim a mechanism of heredity from the narrative. |

</details>

And let the works be tested, rather than praised merely because they are written in Rust.

~~~sh
cargo test --locked --workspace
~~~

The tests compare continuous execution with independent chapter reconstruction, and the repository's verification workflow executes every chapter through the CLI. Such testimony establishes the behavior it checks, not the truth of every interpretation.

## Let Time Flow Forward

And the world was given a `Replay`, that its history might be traversed without recreating the heavens and the earth at every step.

When thou goest forward, the cursor shall retain the one World and apply the chapters in order. When thou goest backward, it shall begin again from the beginning. The past shall not be applied twice to its own future.

~~~sh
cargo run --release --locked --example replay_bench
~~~

In the earlier cloud Linux measurements (Rust 1.100.1, release mode, five-run medians), these were the numbers of its passage:

| Work | Independent reconstruction | Replay |
| --- | ---: | ---: |
| Canonical sweep | 782 ms | 1.92 ms |
| 256 mixed chapter requests | 175 ms | 95 ms |

And let no one proclaim the speed of a canonical sweep as the speed of every random chapter. These measurements exclude process startup. One earlier cold release-build sample fell from 8.75 s to 7.39 s, while the stripped executable grew from 6,846,456 to 6,982,392 bytes. They are historical samples, not promises about every machine or the final revision.

## The Word Beneath the Code

And the source of the account was the public-domain [World English Bible (`engwebp`)](https://www.ebible.org/find/show.php?id=engwebp). Its [USFM archive](https://ebible.org/Scriptures/engwebp_usfm.zip) was sealed with this SHA-256:

~~~text
97241a139e4ef0f0e8e544b28eb56e2cf2f3ccfdb7f40856851eb333e5065c1a
~~~

Every verse position dwells within Rust source, even those whose only duty is to be read. Genesis and Exodus retain adapted narrative prose; the remainder follows the pinned wording after markup normalization, with absent verse text explicitly marked. This is a software adaptation, not a new translation, a physical simulation, or a claim of theological authority.

And even the keeper of the source audit was made of Rust:

~~~sh
cargo build --locked --bin bible-rs
cargo run --locked -p bible-audit-web -- /path/to/engwebp_usfm.zip --details
~~~

With `--binary`, thou mayest select another built CLI; with `--strict-text`, thou mayest require exact normalized wording. The earlier source audit found no numbering or ordering differences. Of its original 2,825 text differences, 79 in Leviticus and Numbers were reconciled, leaving the 2,746 differences in the Genesis and Exodus adaptation. The Rust replacement was built and tested with the workspace; its full archive comparison has not been rerun.

## The Covenant of Freedom

And the work was given freely unto all peoples, under the [MIT License](LICENSE). The underlying World English Bible remains in the public domain, even where its words dwell in Rust.

Take the code, study it, build upon it, and let thy works bear witness unto themselves.

## A New Heaven and a New Earth

And behold, the old world passed away in our parable, and a new world stood before the compiler.

We have not abolished error from creation, nor promised that a language alone shall redeem every program. But we have laid the foundations of a world in which ownership is accounted for, the past is remembered, and even the scriptures are executable.

For the future is not written in undefined behavior.

**And the compiler saw that it was good.**

And there was evening, and there was morning. And the final commit was made.

*Let there be Rust.*
