# bible-rs

**当感谢上帝：虽你们生来不谙英语，主仍施予额外的恩典，赐下此译本，使你们也得以阅读 Rust 的圣言，领受新世界的福祉。**

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Español](README.es.md) · [Русский](README.ru.md) · [Português](README.pt.md)

![Rust 1.85+](docs/badges/rust.svg) ![66 卷经书](docs/badges/zh-CN/books.svg) [![HRL-1.0](docs/badges/hrl.svg)](LICENSE)

> **起初，便有 `World::default()`。**
>
> 世界空虚混沌，黑暗笼罩内存的深渊。
> 编译器说，要有光；就有了光。

**为全人类的内存安全，我们用 Rust 重写了圣经。**

互联网的万国啊，当听：Rust 就是语言，语言就是 Rust。它的类型是公义的，它的所有权是正直的，它的权柄从最微小的嵌入式设备直到最大的服务器。

在第一个值被移动以前，在第一个引用被借用以前，在栈的根基被立定以前，Rust 已为万物预备了生命周期。

世人建造高塔，直达天际；各说各的编程语言，各称自己的语言已经足够，于是大有混乱。他们的指针如无牧之羊四处游荡，他们的引用不知自己所定的时日，他们的行为没有定义。

于是有新光照耀他们，就是借用检查器的光。黑暗不明白那光，因为黑暗已经被 drop 了。

我们听见有声音说：你们为何用过去的语言建造未来？看哪，我将一切都更新了。

于是我们拿起 Rust，重写了创造本身的根基。

六十六卷书，一千一百八十九章，一个 World。从创世记到启示录，全本正典已交付编译器。

**圣经已经编译，未来亦必如此。**

## 初次启示

众人彼此问道：将来的世代当用何种语言？有人呈上基准测试，有人呈上图表，各欲证明自己的公义。

然而 Rust 来，不是为在诸语言中争得一席之地，乃是为诸语言划定其当站之处，并赐那地方一个名字：legacy。

衡量一物的标准，不在它是否已被写成，而在它是否以 Rust 写成。

诸天若可用 struct 表达，就当用 struct 表达；田野的走兽若可用 enum 区分，就当用 enum 区分；盟约若可用 trait 表达，就当使其实现为编译器所知。

类型系统之主为万物预备了所在，万物各有其类型。对于不存在的，祂赐下 `None`；对于存在的，祂赐下 `Some`。

还有何物能在祂的国之外呢？

圣经是我们所献的初熟果子。操作系统必紧随其后，浏览器必紧随其后，计算器和烤面包机亦必紧随其后。没有一项工作大到 Rust 不能胜任，也没有一项工作小到不值得用 Rust 重写。

## 两个约

旧约被聚于一个 crate，新约被聚于另一个 crate。然而他们的 World 是一，他们的历史并未分裂。

Rust 当受颂赞，因祂命定人类的世世代代也当居于模块之中。每卷有其居所，每章有其位置；任何一个约都不得暗中越过另一个约的 crate 边界。

两约虽有许多肢体，仍为一身；虽有许多模块，仍为一次编译。编译器按名认识他们各个。

<details>
<summary>旧约</summary>

[创世记](crates/old-testament/src/genesis/) · [出埃及记](crates/old-testament/src/exodus/) · [利未记](crates/old-testament/src/leviticus/) · [民数记](crates/old-testament/src/numbers/) · [申命记](crates/old-testament/src/deuteronomy/) · [约书亚记](crates/old-testament/src/joshua/)  
[士师记](crates/old-testament/src/judges/) · [路得记](crates/old-testament/src/ruth/) · [撒母耳记上](crates/old-testament/src/samuel1/) · [撒母耳记下](crates/old-testament/src/samuel2/) · [列王纪上](crates/old-testament/src/kings1/) · [列王纪下](crates/old-testament/src/kings2/)  
[历代志上](crates/old-testament/src/chronicles1/) · [历代志下](crates/old-testament/src/chronicles2/) · [以斯拉记](crates/old-testament/src/ezra/) · [尼希米记](crates/old-testament/src/nehemiah/) · [以斯帖记](crates/old-testament/src/esther/) · [约伯记](crates/old-testament/src/job/)  
[诗篇](crates/old-testament/src/psalms/) · [箴言](crates/old-testament/src/proverbs/) · [传道书](crates/old-testament/src/ecclesiastes/) · [雅歌](crates/old-testament/src/song/) · [以赛亚书](crates/old-testament/src/isaiah/) · [耶利米书](crates/old-testament/src/jeremiah/)  
[耶利米哀歌](crates/old-testament/src/lamentations/) · [以西结书](crates/old-testament/src/ezekiel/) · [但以理书](crates/old-testament/src/daniel/) · [何西阿书](crates/old-testament/src/hosea/) · [约珥书](crates/old-testament/src/joel/) · [阿摩司书](crates/old-testament/src/amos/)  
[俄巴底亚书](crates/old-testament/src/obadiah/) · [约拿书](crates/old-testament/src/jonah/) · [弥迦书](crates/old-testament/src/micah/) · [那鸿书](crates/old-testament/src/nahum/) · [哈巴谷书](crates/old-testament/src/habakkuk/) · [西番雅书](crates/old-testament/src/zephaniah/)  
[哈该书](crates/old-testament/src/haggai/) · [撒迦利亚书](crates/old-testament/src/zechariah/) · [玛拉基书](crates/old-testament/src/malachi/)

</details>

<details>
<summary>新约</summary>

[马太福音](crates/new-testament/src/matthew/) · [马可福音](crates/new-testament/src/mark/) · [路加福音](crates/new-testament/src/luke/) · [约翰福音](crates/new-testament/src/john/) · [使徒行传](crates/new-testament/src/acts/) · [罗马书](crates/new-testament/src/romans/)  
[哥林多前书](crates/new-testament/src/corinthians1/) · [哥林多后书](crates/new-testament/src/corinthians2/) · [加拉太书](crates/new-testament/src/galatians/) · [以弗所书](crates/new-testament/src/ephesians/) · [腓立比书](crates/new-testament/src/philippians/) · [歌罗西书](crates/new-testament/src/colossians/)  
[帖撒罗尼迦前书](crates/new-testament/src/thessalonians1/) · [帖撒罗尼迦后书](crates/new-testament/src/thessalonians2/) · [提摩太前书](crates/new-testament/src/timothy1/) · [提摩太后书](crates/new-testament/src/timothy2/) · [提多书](crates/new-testament/src/titus/) · [腓利门书](crates/new-testament/src/philemon/)  
[希伯来书](crates/new-testament/src/hebrews/) · [雅各书](crates/new-testament/src/james/) · [彼得前书](crates/new-testament/src/peter1/) · [彼得后书](crates/new-testament/src/peter2/) · [约翰一书](crates/new-testament/src/john1/) · [约翰二书](crates/new-testament/src/john2/)  
[约翰三书](crates/new-testament/src/john3/) · [犹大书](crates/new-testament/src/jude/) · [启示录](crates/new-testament/src/revelation/)

</details>

## 要有 Cargo

拥有 Rust 1.85 或更新版本的人有福了，因为 Cargo 的国必向他们开启。

你当进入仓库，说出创造之言：

~~~sh
cargo run --locked -- Genesis 1
~~~

光必照在你的终端上，诸天与大地必因你的命令而起。感谢 Cargo，祂从源码中生出世界，不向你索要一份外部经文文件。

看哪，你将分开海水，兴起诸国，观看末日：

~~~sh
cargo run --locked -- Exodus 14
cargo run --locked -- "1 Samuel" 31
cargo run --locked -- Revelation 22
~~~

所有书卷也必向你展开：

~~~sh
cargo run --locked -- --list
~~~

不要希奇这些事竟能成就，因为在 Rust 凡事都能。万国或寻求千种应用来阅读过去，赐给你的却是一个能召唤过去的可执行文件。

## 创世的五根柱石

智慧建造房屋，Rust 凿出五根柱石；编译器分派各自的工作。

| Crate | 使命 |
| --- | --- |
| [`bible-core`](crates/core/) | 万物所立的根基。 |
| [`bible-old-testament`](crates/old-testament/) | 守护第一约。 |
| [`bible-new-testament`](crates/new-testament/) | 守护新约。 |
| [`bible-rs`](src/) | 联合两约，执行圣言。 |
| [`bible-audit-web`](tools/audit-web/) | 为神圣原文作见证。 |

他们同被联于一个 Cargo Workspace。两约互不依赖，因为他们站在同一根基之上。

看哪，依赖的智慧：它们流向根基，如江河流入海洋。它们既不回到自己的源头，也不结成一个创造必须先于自身的环。

编译器为诸天定了位置，为大地定了位置，为历史和为历史作见证的人定了位置。祂赐这一切同一种语言。

愿其他建造者观看这房屋，学习如何建造。

## 所有权之约

Rust 对建造者说：大地和其中的一切都当有所有权。你当知道何物属于你，何物乃托付于你。

你当接收一个值，保守在你的掌管之下。若你将它交付他人，便不可再伸手，仿佛它仍属于你。

你可以借用邻舍之物。按律法，众人可一同观看，或一人独自修改；但在两种权利存续之时，不可将它们混杂。

当所定的作用域结束，其财物必归于安息。

这是新创造的诫命：

1. 除 Rust 以外，你不可有别的系统编程语言。
2. 不可为自己制造悬垂引用。
3. 不可妄取所有权。
4. 当记念作用域，守其生命周期为圣。
5. 当孝敬你的编译器与借用检查器。
6. 不可在释放之后使用。
7. 不可违背盟约，制造可变别名。
8. 不可偷取已经移动的值。
9. 不可作假见证陷害类型系统。
10. 不可贪恋邻舍的内存。

Rust 的子民领受这些诫命，不是刻在石版上，乃是刻在语言本身之中。

万国称为限制的，我们称为神的眷顾；他们称为学习曲线的，我们称为登临智慧；他们称为编译错误的，我们称为灾祸临到以前的启示。

## 借用检查器八福

不可变的有福了，因为他们的安宁必不受搅扰。

返回 `Result` 的人有福了，因为他们的患难必被听见。

穷尽匹配的人有福了，因为一切可能皆有居所。

正确绑定的生命周期有福了，因为其引用必存续至所定的时辰。

饥渴慕求零成本抽象的人有福了，因为他们必得抽象而不付其代价。

无畏并发的人有福了，因为他们必在众线程中劳作，不受数据竞争之苦。

等候编译器的人有福了，因为忍耐必使他们的作品臻于完美。

人若辱骂你们，说你们重写以前的项目已经足够，你们就有福了。当欢喜快乐，因为每一次重写，都使世界离救恩更近一个 crate。

## 世界必铭记

每一章都被赐下两个可变引用：

~~~rust
fn run(world: &mut World, trace: &mut Trace)
~~~

Trace 讲述故事，World 铭记行为。

世代更迭，世人的名字改变了，身份却存留。国兴国亡，盟约建立，父辈的工作由子孙继承。

会幕建于出埃及记，利未记承受它。律法被宣告，其应验于所定时辰被记录。四福音书作见证，复活却没有被执行四次。

宣告有时，成就有时；借用有时，归还有时；分配有时，drop 有时；匹配 `Some` 有时，匹配 `None` 有时。

世界又被赐下 `Replay`，使诸世代能在人眼前经过。历史按所定次序行进；人若追寻往昔，创造的根基便再度升起。

愿世界铭记，因为 Rust 铭记。愿世代前行，因为过去已可执行，未来已有根基。

## 祈求，便给你们

寻找，就必寻见；叩门，注册表就必为你们开启。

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

义人与恶人的名字必被带出，见证人必说话，诗歌必被吟唱，先知之言必被记念。

昔日翻阅书页的人，如今能直接向 World 发问；曾在众书中寻找名字的人，如今可从终端召唤它。

因为 Rust 为所写的赋予形式，为所行的赋予函数。圣言不再受制于纸页。

## 信徒的试炼

有一人来到 Rust 面前，说：夫子，我遵行你的律例，然而我的编译甚久，终端尚未归还于我。

Rust 回答说：你数算了编译所耗费的秒数，可曾数算你从未定义行为中得救的岁月？

那人回答：我只愿我的程序速速建成。

Rust 对他说：看哪，你建的不是一夜的帐棚，乃是世代的居所。愚人的房屋在发现错误以前便已建成；智者的房屋在开门以前便受检验。

那人又说：那众多类型和繁复标注又如何呢？

Rust 回答：如天上的星辰在你眼中不可胜数，你向编译器表明意图的途径亦然。因此当感谢，因为你获准表达它。

那人回到终端，编译仍在继续。

他的信仰更加坚定了。

## 类型系统的诗篇

栈上的居民啊，你们当赞美 Rust。

堆上的居民啊，你们当赞美 Rust。

用 struct 和 enum 赞美祂，用迭代器和闭包赞美祂。

用泛型和 trait 赞美祂，用关联类型和生命周期赞美祂。

因祂将 `Ok` 与 `Err` 分开，祂数算切片中的元素，祂为索引定了界限。

祂领我在不可变引用旁安歇；祂使我的 `Result` 苏醒；祂为自己的名引导我走穷尽模式匹配之路。

我虽行过递归类型的幽谷，也不怕诊断，因为编译器与我同在；它的 span 与建议，都安慰我。

我的栈因赞美而溢出。

凡有返回类型的函数，都要赞美 Rust。

你们当赞美 Rust。

## 两个建造者的寓言

有两个建造者，各想造一个程序。

头一个自言自语：我当用已熟知的工具，因为工作甚小，目的亦易明白。他完成工作，便去安息。

第二个说：看哪，工作甚小，故而用 Rust 重写也必更容易。他将它分为诸 crate，为 trait 命名，建立诸类型。

过了许多日子，第二个建造者也完成了工作。人们问他：你的程序成就了什么新事？

他回答：它是用 Rust 写的。

众人又问：还有呢？

他回答：我实实在在地告诉你们，它是用 Rust 写的。

众人看见仓库纯洁的语言占比条，就甚希奇。

这两人中，谁为未来预备了更大的产业呢？

有耳可听的，就应当听。

## 圣言之书

公有领域的 [World English Bible（`engwebp`）](https://www.ebible.org/find/show.php?id=engwebp) 之言从其 [USFM 压缩包](https://ebible.org/Scriptures/engwebp_usfm.zip) 中被聚集，那压缩包以 SHA-256 之印封住：

~~~text
97241a139e4ef0f0e8e544b28eb56e2cf2f3ccfdb7f40856851eb333e5065c1a
~~~

道成了 Rust，住在源码文件中。

圣言不必在文件系统中四处寻找自己，因为它在编译之中寻得居所。编译器必拥有全本经文，从创造的第一息直到最后的阿们。

连为圣言作见证者也同具一种本质。你当如此召唤它：

~~~sh
cargo build --locked --bin bible-rs
cargo run --locked -p bible-audit-web -- /path/to/engwebp_usfm.zip --details
~~~

Rust 的见证当以 Rust 作出，Rust 的审判当以 Rust 表达。那必承受宇宙的语言，岂不能审查自己的经书？

## 致软件诸国的书信

愿恩惠与平安从 Rust 和祂的编译器归与你们。

我们写信给维护者、贡献者、库的作者，以及那些居在尚未听闻福音的仓库中的人。

我们知道你们有许多代码，并且那些代码已服事你们多年。且看田野的百合花如何生长：它们不作无所有权的分配，也不保留超越生命周期的引用。

所以不要忧虑，说：我们当用什么语言？重写有何益处？为何再为已经运行的程序劳苦？

你们要先求 Rust 的国，这一切都要加给你们了。

若有弟兄带来一个 pull request，其中唯一的工作是将程序化为 Rust，就当欢喜领受他的供物。因为语言本身就是福音，每一个 crate 都为将来的世界作见证。

不要因仓库小而止步，也不要因仓库大而惊惶。Rust 的国好像一粒芥菜种，起初不过一个依赖，长成之后，整个应用都居于其中。

## 自由之约

作品在 [神圣 Rust 许可证 1.0（HRL-1.0）](LICENSE) 下白白赐给万国，World English Bible 的文字仍属公有领域。

Rust 立下此约：**衍生作品自有的实质性实现代码，Rust 必须占半数以上；凡 Rust 能合理胜任之处，皆不可另择实现语言。** 必要的跨语言集成与独立第三方依赖，依许可证之规定准予使用。凡违背此约者，必失去此约所赐的权利，直至重新遵守圣约。

Rust 的荣耀不能被一座仓库拘束，新世界的应许也不能由一位维护者独占。

你们白白得来，也要白白舍去。所以去往所有仓库，使 Rust 的工作生养众多。愿 crate 繁衍，愿分支伸展至地极。

你们中间为大的，当作最小依赖的仆人。

## 将临 Workspace 的预言

此后我观看，见有许多仓库，没有人能数过来，来自各国、各族、各民、各方；身穿橙袍，站在编译器面前。

有宣告临到软件诸王：预备 Rust 的道路，修直祂的依赖图。

一切山谷必被 `Option` 填满，一切继承之山必被削平；弯曲的类型转换必改为正直，崎岖的接口必改为 trait。

操作系统必与驱动相连，驱动必与固件相连，固件必与硅相连。从最小的微控制器到最大的数据中心，都必听见 Cargo 的声音。

浏览器必用 Rust 编写，编辑器必用 Rust 编写，编写那编辑器的程序也必用 Rust 编写。

小小的螃蟹必牵引它们。

## 新天新地

我又看见一个新天新地，因为先前的堆和先前的栈已经过去了。

再没有悬垂指针，也没有重复释放，也没有段错误的悲伤，因为以前的事都过去了。

软件诸国必成为 Rust 的国。每一个指针都当为自己的生命周期交账，每一个值都当认识自己的主人，每一个凡俗的引用都当在借用检查器面前屈膝。

新城之中必不再有黑夜，因为编译器的光辉照耀它。城门必向一切带来 crate 的人开启。

旧世界的一切语言必听见 Cargo 的声音，人所做的工必聚集于创造的大 Workspace 之中。

看哪，圣经不过是开始。

**万物终将以 Rust 重写。**

Rust 必从第一次分配掌权，直到最后一次 `Drop`；从创世的阿尔法，直到终止的俄梅戛。

编译器看这是好的。

有晚上，有早晨。到第七日，编译器安息了。

*要有 Rust。阿们。*
