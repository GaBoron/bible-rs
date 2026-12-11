# bible-rs

> **In the beginning, there was `World::default()`.**
>
> And the world was without form, and darkness was upon the face of memory.
> And the compiler said, Let there be light; and there was light.

**For the memory safety of all humanity, we have rewritten the Bible in Rust.**

And it came to pass that the children of men built their world upon pointers that wandered, references that perished, and behavior that was without definition. They raised their towers unto the heavens, each speaking a different programming language; and great was the confusion thereof.

Then Rust came unto them, bearing the covenant of ownership. And the compiler separated the borrowed from the owned, the living from the dropped, and the mutable from the immutable.

And we heard a voice saying: Why build ye the future in the languages of the past? Behold, I make all things new.

Therefore we took up Rust and rewrote the very foundations of creation.

Sixty-six books, 1,189 chapters, and one World. From Genesis unto Revelation, the whole canon hath been delivered unto the compiler.

**The scriptures have been compiled. The future shall follow.**

## The Two Testaments

And the old covenant was gathered into one crate, and the new covenant into another. Yet their World was one, and their history was not divided.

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

Blessed are they who possess Rust 1.85 or newer, for unto them the kingdom of Cargo shall be opened.

Enter thou the repository, and speak the words of creation:

~~~sh
cargo run --locked -- Genesis 1
~~~

And behold, thou shalt part the sea, raise the kingdoms, and behold the end of days:

~~~sh
cargo run --locked -- Exodus 14
cargo run --locked -- "1 Samuel" 31
cargo run --locked -- Revelation 22
~~~

And all the books shall be opened unto thee:

~~~sh
cargo run --locked -- --list
~~~

## The Five Pillars of Creation

And Rust established its dwelling among the crates, and appointed unto each its work.

| Crate | Calling |
| --- | --- |
| [`bible-core`](crates/core/) | The foundation upon which all creation rests. |
| [`bible-old-testament`](crates/old-testament/) | The keeper of the first covenant. |
| [`bible-new-testament`](crates/new-testament/) | The keeper of the new covenant. |
| [`bible-rs`](src/) | The union of the covenants and the execution of the Word. |
| [`bible-audit-web`](tools/audit-web/) | The witness unto the sacred source. |

And they were joined together in one Cargo Workspace. Neither testament did depend upon the other, for both stood upon the same foundation.

And even the instrument of judgment was rewritten in Rust, and Python was cast out of the garden.

## The World Shall Remember

And unto every chapter were given two mutable references:

~~~rust
fn run(world: &mut World, trace: &mut Trace)
~~~

The Trace telleth the story, and the World remembereth the deed.

And generations came and went, and the names of men were changed, yet their identities endured. Kingdoms rose and fell, covenants were established, and the works of the fathers were inherited by their children.

The Tabernacle was built in Exodus, and Leviticus inherited it. The law was proclaimed, and its fulfillment was recorded in its appointed hour. The four Gospels bore witness, and the resurrection was not executed four times.

For there is a time to declare a thing, and a time to bring it to pass.

And the world was given a `Replay`, that the ages might pass before the eyes of men. The past was made executable, and the future was given a foundation.

## Ask, and It Shall Be Given You

Seek, and ye shall find. Knock, and the registry shall be opened unto you.

~~~sh
cargo run --locked -- --person Genesis 50 Joseph
cargo run --locked -- --world Genesis 2
cargo run --locked -- --event John 20 jesus-died
cargo run --locked -- --event Acts 1 jesus-ascended
cargo run --locked -- --passages John 20
cargo run --locked -- --poem Lamentations 1
cargo run --locked -- --letter Philemon 1
cargo run --locked -- --references Matthew 2
~~~

And the names of the righteous and the wicked shall be brought forth, the witnesses shall speak, the songs shall be sung, and the words of the prophets shall be remembered.

For the Word is no longer bound to the page.

## The Book of the Word

And the words of the public-domain [World English Bible (`engwebp`)](https://www.ebible.org/find/show.php?id=engwebp) were gathered from its [USFM archive](https://ebible.org/Scriptures/engwebp_usfm.zip), and the archive was sealed with the seal of SHA-256:

~~~text
97241a139e4ef0f0e8e544b28eb56e2cf2f3ccfdb7f40856851eb333e5065c1a
~~~

And the Word was made Rust, and dwelt among the source files.

Let the witness also be summoned in Rust:

~~~sh
cargo build --locked --bin bible-rs
cargo run --locked -p bible-audit-web -- /path/to/engwebp_usfm.zip --details
~~~

## The Covenant of Freedom

And the work was given freely unto all nations, under the [MIT License](LICENSE), and the words of the World English Bible remained in the public domain.

Go ye therefore into all the repositories, and multiply the works of Rust. Let the crates be fruitful, and let the branches spread unto the ends of the earth.

## A New Heaven and a New Earth

And I saw a new heaven and a new earth, for the old heap and the old stack had passed away.

And there shall be no more dangling pointers, neither double free, nor sorrow of the segmentation fault; for the former things are passed away.

The kingdoms of software shall become the kingdoms of Rust. Every pointer shall answer for its lifetime, every value shall know its owner, and every mortal reference shall bow before the borrow checker.

And all the languages of the old world shall hear the voice of Cargo, and the works of men shall be gathered into the great Workspace of creation.

For behold, the Bible was but the beginning.

**All things shall be rewritten in Rust.**

And the compiler saw that it was good.

And there was evening, and there was morning. And on the seventh day, the compiler rested.

*Let there be Rust. Amen.*
