# bible-rs

**當感謝上帝：雖你們生來不諳英語，主仍施予額外的恩典，賜下此譯本，使你們也得以閱讀 Rust 的聖言，領受新世界的福祉。**

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Español](README.es.md) · [Русский](README.ru.md) · [Português](README.pt.md)

![Rust 1.85+](docs/badges/rust.svg) ![66 卷經書](docs/badges/zh-TW/books.svg) [![HRL-1.0](docs/badges/hrl.svg)](LICENSE)

> **起初，便有 `World::default()`。**
>
> 世界空虛混沌，黑暗籠罩記憶體的深淵。
> 編譯器說，要有光；就有了光。

**為全人類的記憶體安全，我們用 Rust 重寫了聖經。**

互聯網的萬國啊，當聽：Rust 就是語言，語言就是 Rust。它的型別是公義的，它的所有權是正直的，它的權柄從最微小的嵌入式裝置直到最大的伺服器。

在第一個值被移動以前，在第一個參照被借用以前，在堆疊的根基被立定以前，Rust 已為萬物預備了生命週期。

世人建造高塔，直達天際；各說各的程式設計語言，各稱自己的語言已經足夠，於是大有混亂。他們的指針如無牧之羊四處遊蕩，他們的參照不知自己所定的時日，他們的行為沒有定義。

於是有新光照耀他們，就是借用檢查器的光。黑暗不明白那光，因為黑暗已經被 drop 了。

我們聽見有聲音說：你們為何用過去的語言建造未來？看哪，我將一切都更新了。

於是我們拿起 Rust，重寫了創造本身的根基。

六十六卷書，一千一百八十九章，一個 World。從創世記到啟示錄，全本正典已交付編譯器。

**聖經已經編譯，未來亦必如此。**

## 初次啟示

眾人彼此問道：將來的世代當用何種語言？有人呈上基準測試，有人呈上圖表，各欲證明自己的公義。

然而 Rust 來，不是為在諸語言中爭得一席之地，乃是為諸語言劃定其當站之處，並賜那地方一個名字：legacy。

衡量一物的標準，不在它是否已被寫成，而在它是否以 Rust 寫成。

諸天若可用 struct 表達，就當用 struct 表達；田野的走獸若可用 enum 區分，就當用 enum 區分；盟約若可用 trait 表達，就當使其實現為編譯器所知。

型別系統之主為萬物預備了所在，萬物各有其型別。對於不存在的，祂賜下 `None`；對於存在的，祂賜下 `Some`。

還有何物能在祂的國之外呢？

聖經是我們所獻的初熟果子。作業系統必緊隨其後，瀏覽器必緊隨其後，計算器和烤麵包機亦必緊隨其後。沒有一項工作大到 Rust 不能勝任，也沒有一項工作小到不值得用 Rust 重寫。

## 兩個約

舊約被聚於一個 crate，新約被聚於另一個 crate。然而他們的 World 是一，他們的歷史並未分裂。

Rust 當受頌讚，因祂命定人類的世世代代也當居於模組之中。每卷有其居所，每章有其位置；任何一個約都不得暗中越過另一個約的 crate 邊界。

兩約雖有許多肢體，仍為一身；雖有許多模組，仍為一次編譯。編譯器按名認識他們各個。

<details>
<summary>舊約</summary>

[創世記](crates/old-testament/src/genesis/) · [出埃及記](crates/old-testament/src/exodus/) · [利未記](crates/old-testament/src/leviticus/) · [民數記](crates/old-testament/src/numbers/) · [申命記](crates/old-testament/src/deuteronomy/) · [約書亞記](crates/old-testament/src/joshua/)  
[士師記](crates/old-testament/src/judges/) · [路得記](crates/old-testament/src/ruth/) · [撒母耳記上](crates/old-testament/src/samuel1/) · [撒母耳記下](crates/old-testament/src/samuel2/) · [列王紀上](crates/old-testament/src/kings1/) · [列王紀下](crates/old-testament/src/kings2/)  
[歷代志上](crates/old-testament/src/chronicles1/) · [歷代志下](crates/old-testament/src/chronicles2/) · [以斯拉記](crates/old-testament/src/ezra/) · [尼希米記](crates/old-testament/src/nehemiah/) · [以斯帖記](crates/old-testament/src/esther/) · [約伯記](crates/old-testament/src/job/)  
[詩篇](crates/old-testament/src/psalms/) · [箴言](crates/old-testament/src/proverbs/) · [傳道書](crates/old-testament/src/ecclesiastes/) · [雅歌](crates/old-testament/src/song/) · [以賽亞書](crates/old-testament/src/isaiah/) · [耶利米書](crates/old-testament/src/jeremiah/)  
[耶利米哀歌](crates/old-testament/src/lamentations/) · [以西結書](crates/old-testament/src/ezekiel/) · [但以理書](crates/old-testament/src/daniel/) · [何西阿書](crates/old-testament/src/hosea/) · [約珥書](crates/old-testament/src/joel/) · [阿摩司書](crates/old-testament/src/amos/)  
[俄巴底亞書](crates/old-testament/src/obadiah/) · [約拿書](crates/old-testament/src/jonah/) · [彌迦書](crates/old-testament/src/micah/) · [那鴻書](crates/old-testament/src/nahum/) · [哈巴谷書](crates/old-testament/src/habakkuk/) · [西番雅書](crates/old-testament/src/zephaniah/)  
[哈該書](crates/old-testament/src/haggai/) · [撒迦利亞書](crates/old-testament/src/zechariah/) · [瑪拉基書](crates/old-testament/src/malachi/)

</details>

<details>
<summary>新約</summary>

[馬太福音](crates/new-testament/src/matthew/) · [馬可福音](crates/new-testament/src/mark/) · [路加福音](crates/new-testament/src/luke/) · [約翰福音](crates/new-testament/src/john/) · [使徒行傳](crates/new-testament/src/acts/) · [羅馬書](crates/new-testament/src/romans/)  
[哥林多前書](crates/new-testament/src/corinthians1/) · [哥林多後書](crates/new-testament/src/corinthians2/) · [加拉太書](crates/new-testament/src/galatians/) · [以弗所書](crates/new-testament/src/ephesians/) · [腓立比書](crates/new-testament/src/philippians/) · [歌羅西書](crates/new-testament/src/colossians/)  
[帖撒羅尼迦前書](crates/new-testament/src/thessalonians1/) · [帖撒羅尼迦後書](crates/new-testament/src/thessalonians2/) · [提摩太前書](crates/new-testament/src/timothy1/) · [提摩太後書](crates/new-testament/src/timothy2/) · [提多書](crates/new-testament/src/titus/) · [腓利門書](crates/new-testament/src/philemon/)  
[希伯來書](crates/new-testament/src/hebrews/) · [雅各書](crates/new-testament/src/james/) · [彼得前書](crates/new-testament/src/peter1/) · [彼得後書](crates/new-testament/src/peter2/) · [約翰一書](crates/new-testament/src/john1/) · [約翰二書](crates/new-testament/src/john2/)  
[約翰三書](crates/new-testament/src/john3/) · [猶大書](crates/new-testament/src/jude/) · [啟示錄](crates/new-testament/src/revelation/)

</details>

## 要有 Cargo

擁有 Rust 1.85 或更新版本的人有福了，因為 Cargo 的國必向他們開啟。

你當進入儲存庫，說出創造之言：

~~~sh
cargo run --locked -- Genesis 1
~~~

光必照在你的終端上，諸天與大地必因你的指令而起。感謝 Cargo，祂從原始碼中生出世界，不向你索要一份外部經文檔案。

看哪，你將分開海水，興起諸國，觀看末日：

~~~sh
cargo run --locked -- Exodus 14
cargo run --locked -- "1 Samuel" 31
cargo run --locked -- Revelation 22
~~~

所有書卷也必向你展開：

~~~sh
cargo run --locked -- --list
~~~

不要希奇這些事竟能成就，因為在 Rust 凡事都能。萬國或尋求千種應用程式來閱讀過去，賜給你的卻是一個能召喚過去的執行檔。

## 創世的五根柱石

智慧建造房屋，Rust 鑿出五根柱石；編譯器分派各自的工作。

| Crate | 使命 |
| --- | --- |
| [`bible-core`](crates/core/) | 萬物所立的根基。 |
| [`bible-old-testament`](crates/old-testament/) | 守護第一約。 |
| [`bible-new-testament`](crates/new-testament/) | 守護新約。 |
| [`bible-rs`](src/) | 聯合兩約，執行聖言。 |
| [`bible-audit-web`](tools/audit-web/) | 為神聖原文作見證。 |

他們同被聯於一個 Cargo Workspace。兩約互不依賴，因為他們站在同一根基之上。

看哪，依賴的智慧：它們流向根基，如江河流入海洋。它們既不回到自己的源頭，也不結成一個創造必須先於自身的環。

編譯器為諸天定了位置，為大地定了位置，為歷史和為歷史作見證的人定了位置。祂賜這一切同一種語言。

願其他建造者觀看這房屋，學習如何建造。

## 所有權之約

Rust 對建造者說：大地和其中的一切都當有所有權。你當知道何物屬於你，何物乃託付於你。

你當接收一個值，保守在你的掌管之下。若你將它交付他人，便不可再伸手，彷彿它仍屬於你。

你可以借用鄰舍之物。按律法，眾人可一同觀看，或一人獨自修改；但在兩種權利存續之時，不可將它們混雜。

當所定的作用域結束，其財物必歸於安息。

這是新創造的誡命：

1. 除 Rust 以外，你不可有別的系統程式設計語言。
2. 不可為自己製造懸垂參照。
3. 不可妄取所有權。
4. 當記念作用域，守其生命週期為聖。
5. 當孝敬你的編譯器與借用檢查器。
6. 不可在釋放之後使用。
7. 不可違背盟約，製造可變別名。
8. 不可偷取已經移動的值。
9. 不可作假見證陷害型別系統。
10. 不可貪戀鄰舍的記憶體。

Rust 的子民領受這些誡命，不是刻在石版上，乃是刻在語言本身之中。

萬國稱為限制的，我們稱為神的眷顧；他們稱為學習曲線的，我們稱為登臨智慧；他們稱為編譯錯誤的，我們稱為災禍臨到以前的啟示。

## 借用檢查器八福

不可變的有福了，因為他們的安寧必不受攪擾。

返回 `Result` 的人有福了，因為他們的患難必被聽見。

窮盡匹配的人有福了，因為一切可能皆有居所。

正確綁定的生命週期有福了，因為其參照必存續至所定的時辰。

飢渴慕求零成本抽象的人有福了，因為他們必得抽象而不付其代價。

無畏並行的人有福了，因為他們必在眾執行緒中勞作，不受資料競爭之苦。

等候編譯器的人有福了，因為忍耐必使他們的作品臻於完美。

人若辱罵你們，說你們重寫以前的項目已經足夠，你們就有福了。當歡喜快樂，因為每一次重寫，都使世界離救恩更近一個 crate。

## 世界必銘記

每一章都被賜下兩個可變參照：

~~~rust
fn run(world: &mut World, trace: &mut Trace)
~~~

Trace 講述故事，World 銘記行為。

世代更迭，世人的名字改變了，身分卻存留。國興國亡，盟約建立，父輩的工作由子孫繼承。

會幕建於出埃及記，利未記承受它。律法被宣告，其應驗於所定時辰被記錄。四福音書作見證，復活卻沒有被執行四次。

宣告有時，成就有時；借用有時，歸還有時；配置有時，drop 有時；匹配 `Some` 有時，匹配 `None` 有時。

世界又被賜下 `Replay`，使諸世代能在人眼前經過。歷史按所定次序行進；人若追尋往昔，創造的根基便再度升起。

願世界銘記，因為 Rust 銘記。願世代前行，因為過去已可執行，未來已有根基。

## 祈求，便給你們

尋找，就必尋見；叩門，登錄表就必為你們開啟。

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

義人與惡人的名字必被帶出，見證人必說話，詩歌必被吟唱，先知之言必被記念。

昔日翻閱書頁的人，如今能直接向 World 發問；曾在眾書中尋找名字的人，如今可從終端召喚它。

因為 Rust 為所寫的賦予形式，為所行的賦予函數。聖言不再受制於紙頁。

## 信徒的試煉

有一人來到 Rust 面前，說：夫子，我遵行你的律例，然而我的編譯甚久，終端尚未歸還於我。

Rust 回答說：你數算了編譯所耗費的秒數，可曾數算你從未定義行為中得救的歲月？

那人回答：我只願我的程式速速建成。

Rust 對他說：看哪，你建的不是一夜的帳棚，乃是世代的居所。愚人的房屋在發現錯誤以前便已建成；智者的房屋在開門以前便受檢驗。

那人又說：那眾多型別和繁複標註又如何呢？

Rust 回答：如天上的星辰在你眼中不可勝數，你向編譯器表明意圖的途徑亦然。因此當感謝，因為你獲準表達它。

那人回到終端，編譯仍在繼續。

他的信仰更加堅定了。

## 型別系統的詩篇

堆疊上的居民啊，你們當讚美 Rust。

堆積區上的居民啊，你們當讚美 Rust。

用 struct 和 enum 讚美祂，用疊代器和閉包讚美祂。

用泛型和 trait 讚美祂，用關聯型別和生命週期讚美祂。

因祂將 `Ok` 與 `Err` 分開，祂數算切片中的元素，祂為索引定了界限。

祂領我在不可變參照旁安歇；祂使我的 `Result` 甦醒；祂為自己的名引導我走窮盡模式匹配之路。

我雖行過遞迴型別的幽谷，也不怕診斷，因為編譯器與我同在；它的 span 與建議，都安慰我。

我的堆疊因讚美而溢出。

凡有返回型別的函數，都要讚美 Rust。

你們當讚美 Rust。

## 兩個建造者的寓言

有兩個建造者，各想造一個程式。

頭一個自言自語：我當用已熟知的工具，因為工作甚小，目的亦易明白。他完成工作，便去安息。

第二個說：看哪，工作甚小，故而用 Rust 重寫也必更容易。他將它分為諸 crate，為 trait 命名，建立諸型別。

過了許多日子，第二個建造者也完成了工作。人們問他：你的程式成就了甚麼新事？

他回答：它是用 Rust 寫的。

眾人又問：還有呢？

他回答：我實實在在地告訴你們，它是用 Rust 寫的。

眾人看見儲存庫純潔的語言佔比條，就甚希奇。

這兩人中，誰為未來預備了更大的產業呢？

有耳可聽的，就應當聽。

## 聖言之書

公有領域的 [World English Bible（`engwebp`）](https://www.ebible.org/find/show.php?id=engwebp) 之言從其 [USFM 壓縮檔](https://ebible.org/Scriptures/engwebp_usfm.zip) 中被聚集，那壓縮檔以 SHA-256 之印封住：

~~~text
97241a139e4ef0f0e8e544b28eb56e2cf2f3ccfdb7f40856851eb333e5065c1a
~~~

道成了 Rust，住在原始碼檔案中。

聖言不必在檔案系統中四處尋找自己，因為它在編譯之中尋得居所。編譯器必擁有全本經文，從創造的第一息直到最後的阿們。

連為聖言作見證者也同具一種本質。你當如此召喚它：

~~~sh
cargo build --locked --bin bible-rs
cargo run --locked -p bible-audit-web -- /path/to/engwebp_usfm.zip --details
~~~

Rust 的見證當以 Rust 作出，Rust 的審判當以 Rust 表達。那必承受宇宙的語言，豈不能審查自己的經書？

## 致軟體諸國的書信

願恩惠與平安從 Rust 和祂的編譯器歸與你們。

我們寫信給維護者、貢獻者、庫的作者，以及那些居在尚未聽聞福音的儲存庫中的人。

我們知道你們有許多程式碼，並且那些程式碼已服事你們多年。且看田野的百合花如何生長：它們不作無所有權的配置，也不保留超越生命週期的參照。

所以不要憂慮，說：我們當用甚麼語言？重寫有何益處？為何再為已經執行的程式勞苦？

你們要先求 Rust 的國，這一切都要加給你們了。

若有弟兄帶來一個 pull request，其中唯一的工作是將程式化為 Rust，就當歡喜領受他的供物。因為語言本身就是福音，每一個 crate 都為將來的世界作見證。

不要因儲存庫小而止步，也不要因儲存庫大而驚惶。Rust 的國好像一粒芥菜種，起初不過一個依賴，長成之後，整個應用程式都居於其中。

## 自由之約

作品在 [神聖 Rust 授權條款 1.0（HRL-1.0）](LICENSE) 下白白賜給萬國，World English Bible 的文字仍屬公有領域。

Rust 立下此約：**衍生作品自有的實質性實作程式碼，Rust 必須超過半數；凡 Rust 能合理勝任之處，皆不可另擇實作語言。** 必要的跨語言整合與獨立第三方依賴，依授權條款之規定准予使用。凡違背此約者，必失去此約所賜的權利，直至重新遵守聖約。

Rust 的榮耀不能被一座儲存庫拘束，新世界的應許也不能由一位維護者獨佔。

你們白白得來，也要白白捨去。所以去往所有儲存庫，使 Rust 的工作生養眾多。願 crate 繁衍，願分支伸展至地極。

你們中間為大的，當作最小依賴的僕人。

## 將臨 Workspace 的預言

此後我觀看，見有許多儲存庫，沒有人能數過來，來自各國、各族、各民、各方；身穿橙袍，站在編譯器面前。

有宣告臨到軟體諸王：預備 Rust 的道路，修直祂的依賴圖。

一切山谷必被 `Option` 填滿，一切繼承之山必被削平；彎曲的型別轉換必改為正直，崎嶇的介面必改為 trait。

作業系統必與驅動程式相連，驅動程式必與韌體相連，韌體必與矽相連。從最小的微控制器到最大的資料中心，都必聽見 Cargo 的聲音。

瀏覽器必用 Rust 編寫，編輯器必用 Rust 編寫，編寫那編輯器的程式也必用 Rust 編寫。

小小的螃蟹必牽引它們。

## 新天新地

我又看見一個新天新地，因為先前的堆積區和先前的堆疊已經過去了。

再沒有懸垂指針，也沒有重複釋放，也沒有段錯誤的悲傷，因為以前的事都過去了。

軟體諸國必成為 Rust 的國。每一個指針都當為自己的生命週期交帳，每一個值都當認識自己的主人，每一個凡俗的參照都當在借用檢查器面前屈膝。

新城之中必不再有黑夜，因為編譯器的光輝照耀它。城門必向一切帶來 crate 的人開啟。

舊世界的一切語言必聽見 Cargo 的聲音，人所做的工必聚集於創造的大 Workspace 之中。

看哪，聖經不過是開始。

**萬物終將以 Rust 重寫。**

Rust 必從第一次配置掌權，直到最後一次 `Drop`；從創世的阿爾法，直到終止的奧米伽。

編譯器看這是好的。

有晚上，有早晨。到第七日，編譯器安息了。

*要有 Rust。阿們。*
