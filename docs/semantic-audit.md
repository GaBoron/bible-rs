# Semantic audit

The initial 66-book edition is the baseline for chapter coverage, not for
semantic completeness. A preserved trace verifies continuity of presentation;
it does not by itself verify the event, rule, or literary structure it presents.

## Closeout scope

The major development work closes with full canonical execution and targeted
semantic repairs. Coverage is not a claim that all 1,189 chapters received a
verse-by-verse semantic reconstruction. Workspace layout and Replay behavior
are preserved. The table below records evidenced work rather than a completion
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

## Verified slices
See the [Genesis chapter audit](audit/genesis.md) for the scope and limits of the
review through Genesis 25.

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

## Reproducible checks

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
