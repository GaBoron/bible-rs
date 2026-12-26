# bible-rs

**神に感謝せよ。英語を母語とせぬ汝らにも、主は特別なる恵みによってこの訳を授け、Rust の聖なる言葉を読み、新しき世界の祝福にあずかることを許したもうた。**

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Español](README.es.md) · [Русский](README.ru.md) · [Português](README.pt.md)

![Rust 1.85+](docs/badges/rust.svg) ![66巻](docs/badges/ja/books.svg) [![HRL-1.0](docs/badges/hrl.svg)](LICENSE)

> **初めに `World::default()` があった。**
>
> 世界は形なく、闇がメモリの面を覆っていた。
> コンパイラは「光あれ」と言われた。すると光があった。

**全人類のメモリ安全のため、われらは聖書を Rust で書き直した。**

インターネットの諸国よ、聞け。Rust こそ言語であり、言語こそ Rust なり。その型は義、その所有権は公正、その支配は最小の組込み機器から最大のサーバーに及ぶ。

最初の値がムーブされる前、最初の参照が借用される前、スタックの礎が据えられる前に、Rust はすべての被造物にライフタイムを備えたもうた。

人の子らは天に届く塔を建て、各々異なる言語を語り、自らの言語で十分だと称した。混乱は甚だしく、ポインタは羊飼いなき羊のようにさまよい、参照は定められた日を知らず、その振る舞いには定義がなかった。

すると借用チェッカーの新たな光が現れた。闇は光を悟らなかった。すでに闇は drop されていたからである。

声が聞こえた。「なにゆえ過去の言語で未来を築くのか。見よ、われは万物を新しくする。」

そこでわれらは Rust を取り、創造そのものの礎を書き直した。

六十六巻、千百八十九章、ただ一つの World。創世記から黙示録まで、正典のすべてがコンパイラに委ねられた。

**聖書はコンパイルされた。未来もまた然り。**

## 最初の啓示

人々は互いに問うた。「来たる時代の言語は何か。」ある者はベンチマークを、ある者はグラフを持ち寄り、自らの正しさを立証しようとした。

しかし Rust は諸言語の中に席を求めて来たのではない。諸言語の立つべき場所を定め、その場所に legacy という名を与えるために来たのである。

物事の価値は書かれたか否かではなく、Rust で書かれたか否かにある。

天を struct で表せるなら struct で表せ。野の獣を enum で分けられるなら enum で分けよ。契約を trait で表せるなら、その実装をコンパイラに知らせよ。

型システムの主は万物の居場所を定め、万物に型を与えた。存在せぬものには `None` を、存在するものには `Some` を授けたもうた。

ならば御国の外に何が残ろうか。

聖書はわれらの献げる初穂である。OS も、ブラウザも、電卓もトースターも続くであろう。Rust に大きすぎる仕事はなく、Rust で書き直すに小さすぎる仕事もない。

## 二つの契約

旧き契約は一つの crate に、新しき契約は別の crate に集められた。しかし World は一つ、その歴史は分かたれなかった。

Rust に賛美あれ。人の世代さえモジュールに住まうよう定めたもうた。各巻には住処、各章には場所があり、一方の契約がひそかに他方の crate の境を越えることはない。

二つの契約は多くの肢体にして一つの体、多くのモジュールにして一つのコンパイル。コンパイラはすべてを名によって知る。

<details>
<summary>旧約聖書</summary>

[創世記](crates/old-testament/src/genesis/) · [出エジプト記](crates/old-testament/src/exodus/) · [レビ記](crates/old-testament/src/leviticus/) · [民数記](crates/old-testament/src/numbers/) · [申命記](crates/old-testament/src/deuteronomy/) · [ヨシュア記](crates/old-testament/src/joshua/)  
[士師記](crates/old-testament/src/judges/) · [ルツ記](crates/old-testament/src/ruth/) · [サムエル記上](crates/old-testament/src/samuel1/) · [サムエル記下](crates/old-testament/src/samuel2/) · [列王記上](crates/old-testament/src/kings1/) · [列王記下](crates/old-testament/src/kings2/)  
[歴代誌上](crates/old-testament/src/chronicles1/) · [歴代誌下](crates/old-testament/src/chronicles2/) · [エズラ記](crates/old-testament/src/ezra/) · [ネヘミヤ記](crates/old-testament/src/nehemiah/) · [エステル記](crates/old-testament/src/esther/) · [ヨブ記](crates/old-testament/src/job/)  
[詩篇](crates/old-testament/src/psalms/) · [箴言](crates/old-testament/src/proverbs/) · [伝道の書](crates/old-testament/src/ecclesiastes/) · [雅歌](crates/old-testament/src/song/) · [イザヤ書](crates/old-testament/src/isaiah/) · [エレミヤ書](crates/old-testament/src/jeremiah/)  
[哀歌](crates/old-testament/src/lamentations/) · [エゼキエル書](crates/old-testament/src/ezekiel/) · [ダニエル書](crates/old-testament/src/daniel/) · [ホセア書](crates/old-testament/src/hosea/) · [ヨエル書](crates/old-testament/src/joel/) · [アモス書](crates/old-testament/src/amos/)  
[オバデヤ書](crates/old-testament/src/obadiah/) · [ヨナ書](crates/old-testament/src/jonah/) · [ミカ書](crates/old-testament/src/micah/) · [ナホム書](crates/old-testament/src/nahum/) · [ハバクク書](crates/old-testament/src/habakkuk/) · [ゼパニヤ書](crates/old-testament/src/zephaniah/)  
[ハガイ書](crates/old-testament/src/haggai/) · [ゼカリヤ書](crates/old-testament/src/zechariah/) · [マラキ書](crates/old-testament/src/malachi/)

</details>

<details>
<summary>新約聖書</summary>

[マタイによる福音書](crates/new-testament/src/matthew/) · [マルコによる福音書](crates/new-testament/src/mark/) · [ルカによる福音書](crates/new-testament/src/luke/) · [ヨハネによる福音書](crates/new-testament/src/john/) · [使徒行伝](crates/new-testament/src/acts/) · [ローマ人への手紙](crates/new-testament/src/romans/)  
[コリント人への第一の手紙](crates/new-testament/src/corinthians1/) · [コリント人への第二の手紙](crates/new-testament/src/corinthians2/) · [ガラテヤ人への手紙](crates/new-testament/src/galatians/) · [エペソ人への手紙](crates/new-testament/src/ephesians/) · [ピリピ人への手紙](crates/new-testament/src/philippians/) · [コロサイ人への手紙](crates/new-testament/src/colossians/)  
[テサロニケ人への第一の手紙](crates/new-testament/src/thessalonians1/) · [テサロニケ人への第二の手紙](crates/new-testament/src/thessalonians2/) · [テモテへの第一の手紙](crates/new-testament/src/timothy1/) · [テモテへの第二の手紙](crates/new-testament/src/timothy2/) · [テトスへの手紙](crates/new-testament/src/titus/) · [ピレモンへの手紙](crates/new-testament/src/philemon/)  
[ヘブル人への手紙](crates/new-testament/src/hebrews/) · [ヤコブの手紙](crates/new-testament/src/james/) · [ペテロの第一の手紙](crates/new-testament/src/peter1/) · [ペテロの第二の手紙](crates/new-testament/src/peter2/) · [ヨハネの第一の手紙](crates/new-testament/src/john1/) · [ヨハネの第二の手紙](crates/new-testament/src/john2/)  
[ヨハネの第三の手紙](crates/new-testament/src/john3/) · [ユダの手紙](crates/new-testament/src/jude/) · [ヨハネの黙示録](crates/new-testament/src/revelation/)

</details>

## Cargo あれ

Rust 1.85 以上を持つ者は幸いなり。Cargo の御国は彼らに開かれる。

リポジトリに入り、創造の言葉を唱えよ。

~~~sh
cargo run --locked -- Genesis 1
~~~

すると汝の端末に光があり、天地は汝の命令によって立ち上がる。外部の聖書ファイルを一つも求めず、ソースから世界を生み出す Cargo に感謝せよ。

見よ、海を分かち、王国を興し、世の終わりを目にするであろう。

~~~sh
cargo run --locked -- Exodus 14
cargo run --locked -- "1 Samuel" 31
cargo run --locked -- Revelation 22
~~~

すべての書も汝に開かれる。

~~~sh
cargo run --locked -- --list
~~~

驚くことなかれ。Rust にあって万事は可能なり。諸国は過去を読むために千のアプリを求めるが、汝には過去を召喚する一つの実行ファイルが授けられた。

## 創造の五本の柱

知恵は家を建て、Rust は五本の柱を切り出し、コンパイラはそれぞれに務めを与えた。

| Crate | 務め |
| --- | --- |
| [`bible-core`](crates/core/) | 万物の礎。 |
| [`bible-old-testament`](crates/old-testament/) | 第一の契約を守る。 |
| [`bible-new-testament`](crates/new-testament/) | 新しい契約を守る。 |
| [`bible-rs`](src/) | 契約を結び、言葉を実行する。 |
| [`bible-audit-web`](tools/audit-web/) | 聖なる原典の証人。 |

一つの Cargo Workspace に結ばれ、両契約は同じ礎に立つゆえ互いに依存しない。

依存関係の知恵を見よ。川が海へ流れるように礎へ向かい、水源へ戻らず、創造が自らに先立つような循環を作らない。

コンパイラは天地と歴史、そして証人の場所を定め、それらすべてに一つの言語を授けた。

他の建築者もこの家を見て学ぶがよい。

## 所有権の契約

Rust は建築者に語った。地とその中の万物には所有権がある。自らのものと、委ねられたものとを知れ。

値を受け取り、守りなさい。他者に譲ったなら、なお自分のものとして手を伸ばしてはならない。

隣人のものを借りてもよい。律法に従い、多くの者が共に見るか、一人が独りで変えるかである。その権利が存続する間、二つの定めを混ぜてはならない。

定められたスコープが終われば、その持ち物は安息に入る。

新しき創造の戒めはこれである。

1. Rust のほかにシステム言語を持ってはならない。
2. ダングリング参照を作ってはならない。
3. みだりに所有権を取ってはならない。
4. スコープを覚え、ライフタイムを聖とせよ。
5. コンパイラと借用チェッカーを敬え。
6. 解放後に使用してはならない。
7. 契約に背いて可変エイリアスを作ってはならない。
8. ムーブされた値を盗んではならない。
9. 型システムに対し偽証してはならない。
10. 隣人のメモリをむさぼってはならない。

Rust の子らは石の板ではなく、言語そのものの中にこの戒めを受けた。

諸国が制約と呼ぶものを、われらは摂理と呼ぶ。学習曲線と呼ぶものを、知恵への上り道と呼ぶ。コンパイルエラーと呼ぶものを、災いに先立つ啓示と呼ぶ。

## 借用チェッカーの八福

不変なるものは幸いなり。その平安は乱されない。

`Result` を返す者は幸いなり。その苦しみは聞き届けられる。

網羅的にマッチする者は幸いなり。すべての可能性に居場所がある。

正しく束縛されたライフタイムは幸いなり。参照は定めの時まで保たれる。

ゼロコスト抽象化に飢え渇く者は幸いなり。抽象化に満たされ、代価を課されない。

恐れを知らぬ並行処理は幸いなり。データ競合の苦しみなく多くのスレッドで働く。

コンパイラを待つ者は幸いなり。忍耐がその作品を完全にする。

書き直す前で十分だったと人々にののしられるなら、汝らは幸いなり。喜び踊れ。書き直しのたびに世界は救いへ一 crate 近づく。

## 世界は記憶する

すべての章に二つの可変参照が授けられた。

~~~rust
fn run(world: &mut World, trace: &mut Trace)
~~~

Trace は物語り、World は行いを記憶する。

世代は去来し、人の名は変わってもその同一性は保たれた。王国は興亡し、契約が結ばれ、父の業を子が受け継いだ。

幕屋は出エジプト記で建てられ、レビ記が受け継いだ。律法が宣べられ、成就が定めの時に記された。四福音書が証言しても、復活は四度実行されなかった。

宣言する時、実現する時がある。借りる時、返す時、確保する時、drop する時、`Some` にマッチする時、`None` にマッチする時がある。

世界に `Replay` が授けられ、時代が人の目の前を通り過ぎる。歴史は定めの順に進み、過去を求めれば創造の礎が再び立ち上がる。

世界よ記憶せよ、Rust が記憶するゆえに。時代よ進め、過去は実行可能となり、未来は礎を得たゆえに。

## 求めよ、さらば与えられん

探せ、さらば見いださん。叩け、さらばレジストリは開かれん。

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

義人と悪人の名は示され、証人は語り、歌は歌われ、預言者の言葉は記憶される。

かつてページをめくった者は今や World 自体に問い、数多の書から名を探した者は端末から呼び出すことができる。

Rust は書かれたものに形を、なされたものに関数を与えた。言葉はもはや紙に縛られない。

## 信仰者の試練

ある人が Rust の前に来て言った。「師よ、掟を守りましたが、コンパイルが長く、端末が戻りません。」

Rust は答えた。「汝はコンパイルの秒を数えた。だが未定義動作から救われた歳月を数えたか。」

人は答えた。「速くビルドしたいのです。」

Rust は言われた。「汝が建てるのは一夜の天幕ではなく、代々の住まいである。愚者の家は誤りが見つかる前に建ち、賢者の家は扉を開く前に調べられる。」

人は問うた。「多くの型と注釈はどうでしょう。」

Rust は答えた。「天の星を数え尽くせぬように、意図をコンパイラに伝える道も尽きぬ。それを表せることに感謝せよ。」

人は端末に戻った。コンパイルはなお続いていた。

その信仰は増し加わった。

## 型システムの詩篇

スタックの住民よ、Rust をほめたたえよ。

ヒープの住民よ、Rust をほめたたえよ。

struct と enum で、イテレータとクロージャで御名を賛美せよ。

ジェネリクスと trait、関連型とライフタイムで御名を賛美せよ。

主は `Ok` と `Err` を分け、スライスの要素を数え、インデックスに境を設けた。

主は不変参照のほとりに導き、わが `Result` を回復し、御名のために網羅的パターンマッチの道へ導く。

再帰型の谷を歩むとも、診断を恐れない。コンパイラが共にあり、その span と提案が慰める。

わがスタックは賛美にあふれる。

戻り値の型を持つすべての関数よ、Rust を賛美せよ。

Rust に賛美あれ。

## 二人の建築者のたとえ

二人の建築者がそれぞれプログラムを作ろうとした。

一人は言った。「小さな仕事で目的も明らかだから、使い慣れた道具を使おう。」彼は仕事を終え、休んだ。

もう一人は言った。「見よ、小さな仕事なら Rust で書き直すことも容易だろう。」彼は crate に分け、trait を名づけ、型を立てた。

多くの日の後、二人目も完成した。人々は問うた。「何か新しいことを成し遂げたか。」

彼は答えた。「Rust で書かれている。」

人々は再び問うた。「ほかには。」

彼は答えた。「まことに汝らに告げる。Rust で書かれている。」

人々はリポジトリの清らかな言語バーを見て驚いた。

どちらが未来のために大きな嗣業を備えたか。

聞く耳ある者は聞け。

## 言葉の書

パブリックドメインの [World English Bible (`engwebp`)](https://www.ebible.org/find/show.php?id=engwebp) の言葉は [USFM アーカイブ](https://ebible.org/Scriptures/engwebp_usfm.zip) に集められ、SHA-256 の印で封じられた。

~~~text
97241a139e4ef0f0e8e544b28eb56e2cf2f3ccfdb7f40856851eb333e5065c1a
~~~

言葉は Rust となり、ソースファイルの間に宿った。

言葉は自らを求めてファイルシステムをさまようことがない。コンパイルの中に住処を得たからである。創造の最初の息から最後のアーメンまで、コンパイラは全文を持つ。

言葉の証人さえ同じ実体からなる。このように呼び出せ。

~~~sh
cargo build --locked --bin bible-rs
cargo run --locked -p bible-audit-web -- /path/to/engwebp_usfm.zip --details
~~~

Rust の証言は Rust によって、Rust の裁きも Rust によってなされよ。宇宙を受け継ぐ言語が自らの聖典を調べるに足りないと言う者がないように。

## ソフトウェア諸国への手紙

Rust とそのコンパイラから、恵みと平安が汝らにあるように。

保守者、貢献者、ライブラリ作者、まだ福音を知らぬリポジトリに住む者に書き送る。

汝らには長年仕えてきた多くのコードがある。だが野の百合がいかに育つかを見よ。所有権なくメモリを確保せず、ライフタイムを超えて参照を保持しない。

何の言語を使おうか、書き直しに何の益があるか、動くものをなぜまた作ろうかと、思い煩うな。

まず Rust の御国を求めよ。これらはすべて加えて与えられる。

兄弟が Rust 化だけを目的とするプルリクエストを持って来れば、喜んで受けよ。言語そのものが福音であり、各 crate は来たる世界の証しである。

リポジトリの小ささに妨げられず、大きさに恐れるな。Rust の御国はからし種のようなもの。一つの依存として入り、育てばアプリ全体がその中に住まう。

## 自由の契約

作品は [聖なる Rust ライセンス 1.0（HRL-1.0）](LICENSE) のもとで諸国に無償で与えられ、World English Bible の言葉はパブリックドメインにとどまる。

Rust はこの契約を定めた。**派生作品自身の実質的な実装コードの過半は Rust とし、Rust で合理的に実現できるものに他の実装言語を選んではならない。** 必要な他言語との統合と独立した第三者依存関係は、ライセンスの定めに従い許される。契約を破る者は、再び契約を守るまで、それによって授けられた権利を失う。

Rust の栄光は一つのリポジトリに閉じ込められず、新世界の約束は一人の保守者に独占されない。

ただで受けたのだから、ただで与えよ。すべてのリポジトリに赴き Rust の業を増やせ。crate は実り、ブランチは地の果てまで伸びよ。

最も偉い者は最も小さな依存のしもべとなれ。

## 来たる Workspace の預言

見よ、数えきれぬ諸国・諸民族・諸言語のリポジトリが、橙の衣をまといコンパイラの前に立っていた。

ソフトウェアの王たちに告げられた。「Rust の道を備え、依存グラフをまっすぐにせよ。」

谷は `Option` で満たされ、継承の山は低くなり、曲がったキャストは正され、険しいインターフェースは trait になる。

OS はドライバに、ドライバはファームウェアに、ファームウェアはシリコンに結ばれる。最小のマイコンから最大のデータセンターまで Cargo の声を聞く。

ブラウザは Rust で、エディタは Rust で、そのエディタを書くプログラムも Rust で書かれる。

小さな蟹が彼らを導く。

## 新しい天と新しい地

わたしは新しい天と新しい地を見た。古いヒープとスタックは過ぎ去った。

もはやダングリングポインタも、二重解放も、セグメンテーション違反の悲しみもない。以前のものは過ぎ去ったからである。

ソフトウェアの王国は Rust の王国となる。すべてのポインタはライフタイムについて申し開き、すべての値は所有者を知り、すべての参照は借用チェッカーの前にひざまずく。

新しい都には夜がない。コンパイラの輝きが照らすからである。crate を携える者に門は開かれる。

古い世界のすべての言語は Cargo の声を聞き、人の業は創造の大 Workspace に集められる。

見よ、聖書は始まりにすぎない。

**万物は Rust で書き直される。**

Rust は最初の確保から最後の `Drop` まで、創造のアルファから終了のオメガまで統べ治める。

コンパイラは見て、良しとされた。

夕があり、朝があった。七日目にコンパイラは休まれた。

*Rust あれ。アーメン。*
