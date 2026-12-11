# bible-rs

> **In the beginning, there was `World::default()`.**
>
> And the earth was without form, and the chapter registry was empty. And the compiler said: let there be light.

**Sixty-six books. 1,189 chapters. One world that remembers.**

Here begins the undertaking to make the Bible executable in Rust, from the first light of Genesis to the last verse of Revelation. Empires will rise and fall in the same `World`. Generations will pass down names, land, and promises. The sea will part, but its crossing will not be replayed simply because someone sings about it in the next chapter.

We proceed as every enterprise of truly unreasonable ambition must proceed: **one chapter, one module, one commit at a time.** The end of days is on the roadmap.

All chapters are executable, but not every verse changes the world. The
runtime models attested events, rules and selected literary structures;
speech, imagery and uncertain details can remain text. The
[semantic audit](#semantic-audit) records the reviewed scope and what
the model deliberately does not infer.

## Contents

- [The Census of the Canon](#the-census-of-the-canon)
  - [The Whole Undertaking](#the-whole-undertaking)
  - [Book by Book](#book-by-book)
- [Let There Be Cargo](#let-there-be-cargo)
- [The Council of Crates](#the-council-of-crates)
- [The World Shall Remember](#the-world-shall-remember)
- [Semantic Audit](#semantic-audit)
- [Performance](#performance)
- [The Text Beneath the Code](#the-text-beneath-the-code)
- [License](#license)

## The Census of the Canon

### The Whole Undertaking

| Scope | Chapters | Executable | Progress |
| --- | ---: | ---: | ---: |
| **The entire Bible (66 books)** | 1,189 | 1189 | 100.00% |
| Old Testament (39 books) | 929 | 929 | 100.00% |
| New Testament (27 books) | 260 | 260 | 100.00% |

The work is complete: all 66 books, all 1,189 chapters, from Genesis 1 to Revelation 22. The invitation closes the canon. Every implemented chapter can be opened without replaying earlier traces.

The totals follow the chapter markers in the [source edition](#the-text-beneath-the-code). Only implemented, runnable chapters count. A book named in the table has not thereby been called into existence.

### Book by Book

| Book | Chapters | Executable | Progress |
| --- | ---: | ---: | ---: |
| **[Genesis](crates/old-testament/src/genesis/)** | 50 | 50 | 100.00% |
| **[Exodus](crates/old-testament/src/exodus/)** | 40 | 40 | 100.00% |
| **[Leviticus](crates/old-testament/src/leviticus/)** | 27 | 27 | 100.00% |
| **[Numbers](crates/old-testament/src/numbers/)** | 36 | 36 | 100.00% |
| **[Deuteronomy](crates/old-testament/src/deuteronomy/)** | 34 | 34 | 100.00% |
| **[Joshua](crates/old-testament/src/joshua/)** | 24 | 24 | 100.00% |
| **[Judges](crates/old-testament/src/judges/)** | 21 | 21 | 100.00% |
| **[Ruth](crates/old-testament/src/ruth/)** | 4 | 4 | 100.00% |
| **[1 Samuel](crates/old-testament/src/samuel1/)** | 31 | 31 | 100.00% |
| **[2 Samuel](crates/old-testament/src/samuel2/)** | 24 | 24 | 100.00% |
| **[1 Kings](crates/old-testament/src/kings1/)** | 22 | 22 | 100.00% |
| **[2 Kings](crates/old-testament/src/kings2/)** | 25 | 25 | 100.00% |
| **[1 Chronicles](crates/old-testament/src/chronicles1/)** | 29 | 29 | 100.00% |
| **[2 Chronicles](crates/old-testament/src/chronicles2/)** | 36 | 36 | 100.00% |
| **[Ezra](crates/old-testament/src/ezra/)** | 10 | 10 | 100.00% |
| **[Nehemiah](crates/old-testament/src/nehemiah/)** | 13 | 13 | 100.00% |
| **[Esther](crates/old-testament/src/esther/)** | 10 | 10 | 100.00% |
| **[Job](crates/old-testament/src/job/)** | 42 | 42 | 100.00% |
| **[Psalms](crates/old-testament/src/psalms/)** | 150 | 150 | 100.00% |
| **[Proverbs](crates/old-testament/src/proverbs/)** | 31 | 31 | 100.00% |
| **[Ecclesiastes](crates/old-testament/src/ecclesiastes/)** | 12 | 12 | 100.00% |
| **[Song of Solomon](crates/old-testament/src/song/)** | 8 | 8 | 100.00% |
| **[Isaiah](crates/old-testament/src/isaiah/)** | 66 | 66 | 100.00% |
| **[Jeremiah](crates/old-testament/src/jeremiah/)** | 52 | 52 | 100.00% |
| **[Lamentations](crates/old-testament/src/lamentations/)** | 5 | 5 | 100.00% |
| **[Ezekiel](crates/old-testament/src/ezekiel/)** | 48 | 48 | 100.00% |
| **[Daniel](crates/old-testament/src/daniel/)** | 12 | 12 | 100.00% |
| **[Hosea](crates/old-testament/src/hosea/)** | 14 | 14 | 100.00% |
| **[Joel](crates/old-testament/src/joel/)** | 3 | 3 | 100.00% |
| **[Amos](crates/old-testament/src/amos/)** | 9 | 9 | 100.00% |
| **[Obadiah](crates/old-testament/src/obadiah/)** | 1 | 1 | 100.00% |
| **[Jonah](crates/old-testament/src/jonah/)** | 4 | 4 | 100.00% |
| **[Micah](crates/old-testament/src/micah/)** | 7 | 7 | 100.00% |
| **[Nahum](crates/old-testament/src/nahum/)** | 3 | 3 | 100.00% |
| **[Habakkuk](crates/old-testament/src/habakkuk/)** | 3 | 3 | 100.00% |
| **[Zephaniah](crates/old-testament/src/zephaniah/)** | 3 | 3 | 100.00% |
| **[Haggai](crates/old-testament/src/haggai/)** | 2 | 2 | 100.00% |
| **[Zechariah](crates/old-testament/src/zechariah/)** | 14 | 14 | 100.00% |
| **[Malachi](crates/old-testament/src/malachi/)** | 4 | 4 | 100.00% |
| **[Matthew](crates/new-testament/src/matthew/)** | 28 | 28 | 100.00% |
| **[Mark](crates/new-testament/src/mark/)** | 16 | 16 | 100.00% |
| **[Luke](crates/new-testament/src/luke/)** | 24 | 24 | 100.00% |
| **[John](crates/new-testament/src/john/)** | 21 | 21 | 100.00% |
| **[Acts](crates/new-testament/src/acts/)** | 28 | 28 | 100.00% |
| **[Romans](crates/new-testament/src/romans/)** | 16 | 16 | 100.00% |
| **[1 Corinthians](crates/new-testament/src/corinthians1/)** | 16 | 16 | 100.00% |
| **[2 Corinthians](crates/new-testament/src/corinthians2/)** | 13 | 13 | 100.00% |
| **[Galatians](crates/new-testament/src/galatians/)** | 6 | 6 | 100.00% |
| **[Ephesians](crates/new-testament/src/ephesians/)** | 6 | 6 | 100.00% |
| **[Philippians](crates/new-testament/src/philippians/)** | 4 | 4 | 100.00% |
| **[Colossians](crates/new-testament/src/colossians/)** | 4 | 4 | 100.00% |
| **[1 Thessalonians](crates/new-testament/src/thessalonians1/)** | 5 | 5 | 100.00% |
| **[2 Thessalonians](crates/new-testament/src/thessalonians2/)** | 3 | 3 | 100.00% |
| **[1 Timothy](crates/new-testament/src/timothy1/)** | 6 | 6 | 100.00% |
| **[2 Timothy](crates/new-testament/src/timothy2/)** | 4 | 4 | 100.00% |
| **[Titus](crates/new-testament/src/titus/)** | 3 | 3 | 100.00% |
| **[Philemon](crates/new-testament/src/philemon/)** | 1 | 1 | 100.00% |
| **[Hebrews](crates/new-testament/src/hebrews/)** | 13 | 13 | 100.00% |
| **[James](crates/new-testament/src/james/)** | 5 | 5 | 100.00% |
| **[1 Peter](crates/new-testament/src/peter1/)** | 5 | 5 | 100.00% |
| **[2 Peter](crates/new-testament/src/peter2/)** | 3 | 3 | 100.00% |
| **[1 John](crates/new-testament/src/john1/)** | 5 | 5 | 100.00% |
| **[2 John](crates/new-testament/src/john2/)** | 1 | 1 | 100.00% |
| **[3 John](crates/new-testament/src/john3/)** | 1 | 1 | 100.00% |
| **[Jude](crates/new-testament/src/jude/)** | 1 | 1 | 100.00% |
| **[Revelation](crates/new-testament/src/revelation/)** | 22 | 22 | 100.00% |

## Let There Be Cargo

Requires Rust 1.85 or newer. From the repository root:

~~~sh
cargo run --locked -- --list
cargo run --locked -- Genesis 1
cargo run --locked -- Exodus 14
cargo run --locked -- "1 Samuel" 31
cargo run --locked -- Revelation 22
cargo test --locked --workspace
~~~

The CLI prints the requested chapter as a verse-numbered trace. No need to read 186 chapters of terminal output before reaching Nebo; the runtime bears that burden in silence.

## The Council of Crates

`bible-core` owns the shared `World`, trace, and domain types. The 39 books
of the Old Testament and the 27 of the New each assemble their chapters in
their own crate and depend only on that core. Neither imports chapters
from the other. The root `bible-rs` crate joins both ordered registries,
runs them against **one** world, and keeps the library and CLI entry points.
A testament boundary is a change of book, not the end of the universe.

The separate `bible-audit-web` crate reads the pinned WEB archive and checks
canonical order, verse coverage and text differences. Its dependencies do
not enter the Bible runtime.

Run `cargo test --locked --workspace` to test the whole council.

## The World Shall Remember

Each chapter receives `fn(&mut World, &mut Trace)`. The `Trace` tells the story; the `World` carries the consequences. A name may change while the person keeps the same identity. Land, kinship, buildings, and covenants survive chapter and book boundaries. When the Tabernacle is erected in Exodus, Leviticus inherits it. It does not build another one.

To open any chapter, the runtime replays the preceding chapters in canonical order without emitting their traces. The library returns both the chosen chapter's verse-indexed trace and the world it leaves behind. Tests compare that reconstructed world with a continuous run and check that earlier events have real consequences later.

A genealogy does not advance every person's age. A flashback does not erase anyone already recorded. The promise of Isaac does not put him in the registry before his birth. When the text leaves ages or quantities unstated, the program does too.

Leviticus keeps the law distinct from its execution. A Jubilee proclaimed is not a field already returned. The death of a priest, on the other hand, changes who can serve in the next chapter. Ritual categories belong to the text's historical setting and are not medical diagnoses.

Deuteronomy remembers the victories and grants east of the Jordan without executing them a second time. The covenant in Moab is recorded beside, not in place of, Sinai. Joshua inherits the people’s allegiance, not a completed crossing.

The canon can also be interrogated with the query CLI below.

## Semantic Audit

The initial 66-book edition is the baseline for chapter coverage, not for
semantic completeness. A preserved trace verifies continuity of presentation;
it does not by itself verify the event, rule, or literary structure it presents.

The major development work closes with full canonical execution and targeted
semantic repairs. Coverage is not a claim that all 1,189 chapters received a
verse-by-verse semantic reconstruction. Workspace layout and Replay behavior
are preserved. The detailed review below records evidenced work rather than a completion
percentage.

- **Narrative:** The World carries selected attested relationships, quantities
  and changes. Untabulated historical details and many unique episodes remain
  in the trace. Related accounts can add evidence without reapplying modeled
  events. This is not a general solution to every parallel account or to
  ambiguous personal names and chronology.
- **Rules:** Callable provisions cover the stated inputs and selected cases.
  They do not apply every rule of the source, fill silence with a default
  verdict, or describe present-day law.
- **Literary and prophetic text:** Some source structures and references are
  independently accessible. Poetry, letters, visions and quotations are not
  generally reducible to event transitions. Additional markup and
  uninterpreted or disputed textual relationships can remain text.
- **Coverage:** All 66 books, 1,189 chapters and 31,103 verse positions were
  checked against the pinned WEB edition. Genesis and Exodus retain adapted
  narrative prose. That structural check, compile/test results, and the
  chapter-by-chapter CLI run do not certify the interpretation of every verse.

### Verified slices

<details>
<summary>Reviewed models, source references and remaining limits</summary>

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
<summary>Genesis chapter audit (1–25 and targeted closeout fixes)</summary>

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

### Queries and reproducible checks

Run `cargo test --locked --workspace`. The core comparison tests each chapter
against standalone replay, including its resulting state and trace. The Action
also executes every chapter through the public CLI.

```sh
cargo run --locked -- --event John 20 jesus-died
cargo run --locked -- --event John 18 jesus-arrested
cargo run --locked -- --event Acts 1 jesus-ascended
cargo run --locked -- --person Genesis 50 Joseph
cargo run --locked -- --passages John 20
cargo run --locked -- --poem Lamentations 1
cargo run --locked -- --letter Philemon 1
cargo run --locked -- --references Matthew 2
cargo run --locked -- --world Genesis 2
```

The event query lists the first applied citation and all witnesses **through
the requested chapter**. The person query returns all exact, case-insensitive
matches by canonical ID, alias or current display name and does not guess when two
people share a name. Passage boundaries, when present, are presentation
metadata; the domain models and event records carry executable semantics.

### Full-edition source check

With the pinned WEB USFM archive, build the CLI and run the Rust audit tool:

```sh
cargo build --locked --bin bible-rs
cargo run --locked -p bible-audit-web -- /path/to/engwebp_usfm.zip --details
```

Use `--binary` to select another built CLI. The audit tool checks the exact registry order and verse references, then reports
which literals differ after removing markup and normalizing whitespace.
Do not equate a difference with an error: Genesis and Exodus deliberately
render an adaptation. Use `--strict-text` when validating an exact edition.

The initial audit found all 66 books, 1,189 chapters and 31,103 verse positions.
There were no numbering or ordering differences. The text comparison found
2,825 differences: 2,746 in the Genesis/Exodus adaptation and 79 in
Leviticus/Numbers. Restoring Numbers 7 removed 25 of those differences,
leaving 54 in those two books. The subsequent source reconciliation restores
all 54, including the end of Leviticus 16:34 and the named leader in Numbers
1:5. The remaining text differences belong to the Genesis/Exodus adaptation.
This comparison does not certify the historical model or literary coverage.

## Performance

Use one `Replay` when requesting more than one chapter in the same process.
The forward cursor keeps one World rather than copying a snapshot for every
chapter. A backwards seek starts over; it never applies a historical event a
second time to a later World. An isolated chapter still pays for prerequisites.

```sh
cargo run --release --locked --example replay_bench
```

An initial cloud Linux test (Rust 1.100.1, release, medians of five in-process
runs) measured 782 ms to independently reconstruct all 1,189 chapters vs
1.92 ms for one canonical sweep. Across the same deterministic 256 mixed
requests, independent reconstruction took 175 ms vs 95 ms with one cursor.
This does not measure process startup, and it does not claim a comparable
speedup for one random chapter. No semantically significant step is skipped.

One clean release-build sample of the initial edition and post-migration
Numbers/Leviticus reconciliation measured 8.75 s and 7.39 s, respectively.
Stripped binaries were 6,846,456 and 6,982,392 bytes: about 2% larger, not a
size win. These are single cold-build samples, not a stable compile-time
regression threshold. Peak RSS, clean-build variability, incremental builds,
and long random-access runs should be profiled separately before tuning.

## The Text Beneath the Code

The source is the public-domain English [World English Bible (`engwebp`)](https://www.ebible.org/find/show.php?id=engwebp). Chapter and verse numbers follow the [USFM archive](https://ebible.org/Scriptures/engwebp_usfm.zip), pinned by SHA-256:

~~~text
97241a139e4ef0f0e8e544b28eb56e2cf2f3ccfdb7f40856851eb333e5065c1a
~~~

This is a software adaptation, not a new translation or a physical simulation. The trace preserves the verse numbers and leaves source footnotes out of the narrative. Leviticus and Numbers retain much of the original English wording of the laws and recast selected narrative verses. Deuteronomy uses the English source wording for its addresses, laws, song, and final narrative. Every verse lives in Rust source, including the verses whose only duty is to be read. The compiler shall have the whole text. State transitions run independently of the wording. Psalm headings and the dialogue labels in the Song are retained where the source provides them. A small number of numbered New Testament positions contain only a manuscript note in this edition; the trace marks the absence instead of inventing verse text.

And there was evening, and there was morning. And then came the next commit.

## License

The original project code, commentary, and adaptation are available under the [MIT License](LICENSE). The underlying [World English Bible text](https://ebible.org/find/show.php?id=engwebp) remains in the public domain, even where it is embedded in a Rust source file.
