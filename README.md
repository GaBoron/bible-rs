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
| **[Genesis](src/genesis/)** | 50 | 50 | 100.00% |
| **[Exodus](src/exodus/)** | 40 | 40 | 100.00% |
| **[Leviticus](src/leviticus/)** | 27 | 27 | 100.00% |
| **[Numbers](src/numbers/)** | 36 | 36 | 100.00% |
| **[Deuteronomy](src/deuteronomy/)** | 34 | 34 | 100.00% |
| **[Joshua](src/joshua/)** | 24 | 24 | 100.00% |
| **[Judges](src/judges/)** | 21 | 21 | 100.00% |
| **[Ruth](src/ruth/)** | 4 | 4 | 100.00% |
| **[1 Samuel](src/samuel1/)** | 31 | 31 | 100.00% |
| **[2 Samuel](src/samuel2/)** | 24 | 24 | 100.00% |
| **[1 Kings](src/kings1/)** | 22 | 22 | 100.00% |
| **[2 Kings](src/kings2/)** | 25 | 25 | 100.00% |
| **[1 Chronicles](src/chronicles1/)** | 29 | 29 | 100.00% |
| **[2 Chronicles](src/chronicles2/)** | 36 | 36 | 100.00% |
| **[Ezra](src/ezra/)** | 10 | 10 | 100.00% |
| **[Nehemiah](src/nehemiah/)** | 13 | 13 | 100.00% |
| **[Esther](src/esther/)** | 10 | 10 | 100.00% |
| **[Job](src/job/)** | 42 | 42 | 100.00% |
| **[Psalms](src/psalms/)** | 150 | 150 | 100.00% |
| **[Proverbs](src/proverbs/)** | 31 | 31 | 100.00% |
| **[Ecclesiastes](src/ecclesiastes/)** | 12 | 12 | 100.00% |
| **[Song of Solomon](src/song/)** | 8 | 8 | 100.00% |
| **[Isaiah](src/isaiah/)** | 66 | 66 | 100.00% |
| **[Jeremiah](src/jeremiah/)** | 52 | 52 | 100.00% |
| **[Lamentations](src/lamentations/)** | 5 | 5 | 100.00% |
| **[Ezekiel](src/ezekiel/)** | 48 | 48 | 100.00% |
| **[Daniel](src/daniel/)** | 12 | 12 | 100.00% |
| **[Hosea](src/hosea/)** | 14 | 14 | 100.00% |
| **[Joel](src/joel/)** | 3 | 3 | 100.00% |
| **[Amos](src/amos/)** | 9 | 9 | 100.00% |
| **[Obadiah](src/obadiah/)** | 1 | 1 | 100.00% |
| **[Jonah](src/jonah/)** | 4 | 4 | 100.00% |
| **[Micah](src/micah/)** | 7 | 7 | 100.00% |
| **[Nahum](src/nahum/)** | 3 | 3 | 100.00% |
| **[Habakkuk](src/habakkuk/)** | 3 | 3 | 100.00% |
| **[Zephaniah](src/zephaniah/)** | 3 | 3 | 100.00% |
| **[Haggai](src/haggai/)** | 2 | 2 | 100.00% |
| **[Zechariah](src/zechariah/)** | 14 | 14 | 100.00% |
| **[Malachi](src/malachi/)** | 4 | 4 | 100.00% |
| **[Matthew](src/matthew/)** | 28 | 28 | 100.00% |
| **[Mark](src/mark/)** | 16 | 16 | 100.00% |
| **[Luke](src/luke/)** | 24 | 24 | 100.00% |
| **[John](src/john/)** | 21 | 21 | 100.00% |
| **[Acts](src/acts/)** | 28 | 28 | 100.00% |
| **[Romans](src/romans/)** | 16 | 16 | 100.00% |
| **[1 Corinthians](src/corinthians1/)** | 16 | 16 | 100.00% |
| **[2 Corinthians](src/corinthians2/)** | 13 | 13 | 100.00% |
| **[Galatians](src/galatians/)** | 6 | 6 | 100.00% |
| **[Ephesians](src/ephesians/)** | 6 | 6 | 100.00% |
| **[Philippians](src/philippians/)** | 4 | 4 | 100.00% |
| **[Colossians](src/colossians/)** | 4 | 4 | 100.00% |
| **[1 Thessalonians](src/thessalonians1/)** | 5 | 5 | 100.00% |
| **[2 Thessalonians](src/thessalonians2/)** | 3 | 3 | 100.00% |
| **[1 Timothy](src/timothy1/)** | 6 | 6 | 100.00% |
| **[2 Timothy](src/timothy2/)** | 4 | 4 | 100.00% |
| **[Titus](src/titus/)** | 3 | 3 | 100.00% |
| **[Philemon](src/philemon/)** | 1 | 1 | 100.00% |
| **[Hebrews](src/hebrews/)** | 13 | 13 | 100.00% |
| **[James](src/james/)** | 5 | 5 | 100.00% |
| **[1 Peter](src/peter1/)** | 5 | 5 | 100.00% |
| **[2 Peter](src/peter2/)** | 3 | 3 | 100.00% |
| **[1 John](src/john1/)** | 5 | 5 | 100.00% |
| **[2 John](src/john2/)** | 1 | 1 | 100.00% |
| **[3 John](src/john3/)** | 1 | 1 | 100.00% |
| **[Jude](src/jude/)** | 1 | 1 | 100.00% |
| **[Revelation](src/revelation/)** | 22 | 22 | 100.00% |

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
for the query CLI, or the [performance notes](docs/performance.md) for replay benchmarks.

## The Text Beneath the Code

The source is the public-domain English [World English Bible (`engwebp`)](https://www.ebible.org/find/show.php?id=engwebp). Chapter and verse numbers follow the [USFM archive](https://ebible.org/Scriptures/engwebp_usfm.zip), pinned by SHA-256:

~~~text
97241a139e4ef0f0e8e544b28eb56e2cf2f3ccfdb7f40856851eb333e5065c1a
~~~

This is a software adaptation, not a new translation or a physical simulation. The trace preserves the verse numbers and leaves source footnotes out of the narrative. Leviticus and Numbers retain much of the original English wording of the laws and recast selected narrative verses. Deuteronomy uses the English source wording for its addresses, laws, song, and final narrative. Every verse lives in Rust source, including the verses whose only duty is to be read. The compiler shall have the whole text. State transitions run independently of the wording. Psalm headings and the dialogue labels in the Song are retained where the source provides them. A small number of numbered New Testament positions contain only a manuscript note in this edition; the trace marks the absence instead of inventing verse text.

And there was evening, and there was morning. And then came the next commit.

## License

The original project code, commentary, and adaptation are available under the [MIT License](LICENSE). The underlying [World English Bible text](https://ebible.org/find/show.php?id=engwebp) remains in the public domain, even where it is embedded in a Rust source file.
