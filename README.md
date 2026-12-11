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
[semantic audit](docs/semantic-audit.md) records the reviewed scope and what
the model deliberately does not infer.

## Contents

- [The Census of the Canon](#the-census-of-the-canon)
  - [The Whole Undertaking](#the-whole-undertaking)
  - [Book by Book](#book-by-book)
- [Let There Be Cargo](#let-there-be-cargo)
- [The Council of Crates](#the-council-of-crates)
- [The World Shall Remember](#the-world-shall-remember)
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
cargo run -- --list
cargo run -- Genesis 1
cargo run -- Exodus 14
cargo run -- Leviticus 27
cargo run -- Numbers 36
cargo run -- Deuteronomy 34
cargo run -- "Joshua" 24
cargo run -- "Judges" 21
cargo run -- "Ruth" 4
cargo run -- "1 Samuel" 31
cargo run -- "2 Samuel" 24
cargo run -- "1 Kings" 22
cargo run -- "2 Kings" 25
cargo run -- "1 Chronicles" 29
cargo run -- "2 Chronicles" 36
cargo run -- "Ezra" 10
cargo run -- "Nehemiah" 13
cargo run -- "Esther" 10
cargo run -- "Job" 42
cargo run -- "Psalms" 150
cargo run -- "Proverbs" 31
cargo run -- "Ecclesiastes" 12
cargo run -- "Song of Solomon" 8
cargo run -- "Isaiah" 66
cargo run -- "Jeremiah" 52
cargo run -- "Lamentations" 5
cargo run -- "Ezekiel" 48
cargo run -- "Daniel" 12
cargo run -- "Hosea" 14
cargo run -- "Joel" 3
cargo run -- "Amos" 9
cargo run -- "Obadiah" 1
cargo run -- "Jonah" 4
cargo run -- "Micah" 7
cargo run -- "Nahum" 3
cargo run -- "Habakkuk" 3
cargo run -- "Zephaniah" 3
cargo run -- "Haggai" 2
cargo run -- "Zechariah" 14
cargo run -- "Malachi" 4
cargo run -- "Matthew" 28
cargo run -- "Mark" 16
cargo run -- "Luke" 24
cargo run -- "John" 21
cargo run -- "Acts" 28
cargo run -- "Romans" 16
cargo run -- "1 Corinthians" 16
cargo run -- "2 Corinthians" 13
cargo run -- "Galatians" 6
cargo run -- "Ephesians" 6
cargo run -- "Philippians" 4
cargo run -- "Colossians" 4
cargo run -- "1 Thessalonians" 5
cargo run -- "2 Thessalonians" 3
cargo run -- "1 Timothy" 6
cargo run -- "2 Timothy" 4
cargo run -- "Titus" 3
cargo run -- "Philemon" 1
cargo run -- "Hebrews" 13
cargo run -- "James" 5
cargo run -- "1 Peter" 5
cargo run -- "2 Peter" 3
cargo run -- "1 John" 5
cargo run -- "2 John" 1
cargo run -- "3 John" 1
cargo run -- "Jude" 1
cargo run -- "Revelation" 22
cargo test --locked
~~~

The CLI prints the requested chapter as a verse-numbered trace. No need to read 186 chapters of terminal output before reaching Nebo; the runtime bears that burden in silence.

## The Council of Crates

`bible-core` owns the shared `World`, trace, and domain types. The 39 books
of the Old Testament and the 27 of the New each assemble their chapters in
their own crate and depend only on that core. Neither imports chapters
from the other. The root `bible-rs` crate joins both ordered registries,
runs them against **one** world, and keeps the library and CLI entry points.
A testament boundary is a change of book, not the end of the universe.

Run `cargo test --locked --workspace` to test the whole council.

## The World Shall Remember

Each chapter receives `fn(&mut World, &mut Trace)`. The `Trace` tells the story; the `World` carries the consequences. A name may change while the person keeps the same identity. Land, kinship, buildings, and covenants survive chapter and book boundaries. When the Tabernacle is erected in Exodus, Leviticus inherits it. It does not build another one.

To open any chapter, the runtime replays the preceding chapters in canonical order without emitting their traces. The library returns both the chosen chapter's verse-indexed trace and the world it leaves behind. Tests compare that reconstructed world with a continuous run and check that earlier events have real consequences later.

A genealogy does not advance every person's age. A flashback does not erase anyone already recorded. The promise of Isaac does not put him in the registry before his birth. When the text leaves ages or quantities unstated, the program does too.

Leviticus keeps the law distinct from its execution. A Jubilee proclaimed is not a field already returned. The death of a priest, on the other hand, changes who can serve in the next chapter. Ritual categories belong to the text's historical setting and are not medical diagnoses.

Deuteronomy remembers the victories and grants east of the Jordan without executing them a second time. The covenant in Moab is recorded beside, not in place of, Sinai. Joshua inherits the people’s allegiance, not a completed crossing.

The canon can also be interrogated: see the [semantic audit](docs/semantic-audit.md)
for the query CLI and the Rust-based source audit, or the [performance notes](docs/performance.md) for replay benchmarks.

## The Text Beneath the Code

The source is the public-domain English [World English Bible (`engwebp`)](https://www.ebible.org/find/show.php?id=engwebp). Chapter and verse numbers follow the [USFM archive](https://ebible.org/Scriptures/engwebp_usfm.zip), pinned by SHA-256:

~~~text
97241a139e4ef0f0e8e544b28eb56e2cf2f3ccfdb7f40856851eb333e5065c1a
~~~

This is a software adaptation, not a new translation or a physical simulation. The trace preserves the verse numbers and leaves source footnotes out of the narrative. Leviticus and Numbers retain much of the original English wording of the laws and recast selected narrative verses. Deuteronomy uses the English source wording for its addresses, laws, song, and final narrative. Every verse lives in Rust source, including the verses whose only duty is to be read. The compiler shall have the whole text. State transitions run independently of the wording. Psalm headings and the dialogue labels in the Song are retained where the source provides them. A small number of numbered New Testament positions contain only a manuscript note in this edition; the trace marks the absence instead of inventing verse text.

And there was evening, and there was morning. And then came the next commit.

## License

The original project code, commentary, and adaptation are available under the [MIT License](LICENSE). The underlying [World English Bible text](https://ebible.org/find/show.php?id=engwebp) remains in the public domain, even where it is embedded in a Rust source file.
