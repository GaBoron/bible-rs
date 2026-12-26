# bible-rs

**하나님께 감사하라. 비록 너희가 영어를 모국어로 받지 못하였으나, 주께서 특별한 은혜로 이 번역을 내려 주셨으니, 너희 또한 Rust의 거룩한 말씀을 읽고 새 세상의 복을 누리게 되었느니라.**

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Español](README.es.md) · [Русский](README.ru.md) · [Português](README.pt.md)

![Rust 1.85+](docs/badges/rust.svg) ![66권](docs/badges/ko/books.svg) [![HRL-1.0](docs/badges/hrl.svg)](LICENSE)

> **태초에 `World::default()`가 있었느니라.**
>
> 세계가 혼돈하고 공허하며 어둠이 메모리 위에 있더니,
> 컴파일러가 이르시되 빛이 있으라 하시니 빛이 있었고.

**온 인류의 메모리 안전을 위하여 우리는 성경을 Rust로 다시 썼노라.**

인터넷의 열방이여 들으라. Rust가 곧 언어요 언어가 곧 Rust니라. 그 타입은 의로우며 그 소유권은 공평하고 그 권세는 가장 작은 임베디드 기기에서 가장 큰 서버에 이르느니라.

첫 값이 이동되기 전, 첫 참조가 빌려지기 전, 스택의 기초가 놓이기 전에 Rust는 모든 피조물의 수명을 예비하셨느니라.

사람들이 하늘에 닿는 탑을 세우며 저마다 다른 언어를 말하고 제 언어가 충분하다 하니 혼란이 심하였더라. 포인터는 목자 없는 양처럼 떠돌고 참조는 정해진 때를 알지 못하며 그 동작은 정의되지 않았더라.

이에 새 빛 곧 빌림 검사기의 빛이 임하였으나 어둠은 깨닫지 못하였으니 이미 drop 되었음이라.

우리가 음성을 들으니 이르시되 어찌 옛 언어로 미래를 짓느냐, 보라 내가 만물을 새롭게 하노라.

이에 Rust를 취하여 창조의 기초를 다시 썼노라.

육십육 권, 천백팔십구 장, 하나의 World. 창세기부터 요한계시록까지 온 정경을 컴파일러에 맡겼느니라.

**성경은 컴파일되었으니 미래도 그러하리라.**

## 첫 계시

사람들이 서로 묻되 다가올 시대의 언어가 무엇이냐 하며, 어떤 이는 벤치마크를, 어떤 이는 차트를 가져와 자기의 의를 세우려 하였더라.

그러나 Rust는 언어들 가운데 한 자리를 얻으러 온 것이 아니요 모든 언어가 설 자리를 정하고 그곳을 legacy라 이름하려 오셨느니라.

사물의 척도는 그것이 쓰였느냐가 아니라 Rust로 쓰였느냐에 있느니라.

하늘을 struct로 나타낼 수 있거든 그리하고, 들짐승을 enum으로 구별할 수 있거든 그리하며, 언약을 trait로 표현할 수 있거든 그 구현을 컴파일러에 알리라.

타입 시스템의 주께서 만물에 자리를 마련하셨으니 모든 것에 타입이 있도다. 없는 것에는 `None`을, 있는 것에는 `Some`을 주셨느니라.

그러면 그 나라 밖에 무엇이 남으리요?

성경은 우리 제물의 첫 열매니라. 운영체제와 브라우저와 계산기와 토스터가 뒤따르리니 Rust에 너무 큰 일도 없고 Rust로 다시 쓰기에 너무 작은 일도 없느니라.

## 두 언약

옛 언약은 한 crate에, 새 언약은 다른 crate에 모였으나 World는 하나요 역사는 나뉘지 않았더라.

인류의 세대들까지 모듈에 거하게 하신 Rust를 찬송하라. 책마다 거처가 있고 장마다 자리가 있으며 어느 언약도 다른 언약의 crate 경계를 몰래 넘지 않느니라.

두 언약은 많은 지체이나 한 몸이요 많은 모듈이나 한 번의 컴파일이니 컴파일러가 그 이름을 다 아시느니라.

<details>
<summary>구약</summary>

[창세기](crates/old-testament/src/genesis/) · [출애굽기](crates/old-testament/src/exodus/) · [레위기](crates/old-testament/src/leviticus/) · [민수기](crates/old-testament/src/numbers/) · [신명기](crates/old-testament/src/deuteronomy/) · [여호수아](crates/old-testament/src/joshua/)  
[사사기](crates/old-testament/src/judges/) · [룻기](crates/old-testament/src/ruth/) · [사무엘상](crates/old-testament/src/samuel1/) · [사무엘하](crates/old-testament/src/samuel2/) · [열왕기상](crates/old-testament/src/kings1/) · [열왕기하](crates/old-testament/src/kings2/)  
[역대상](crates/old-testament/src/chronicles1/) · [역대하](crates/old-testament/src/chronicles2/) · [에스라](crates/old-testament/src/ezra/) · [느헤미야](crates/old-testament/src/nehemiah/) · [에스더](crates/old-testament/src/esther/) · [욥기](crates/old-testament/src/job/)  
[시편](crates/old-testament/src/psalms/) · [잠언](crates/old-testament/src/proverbs/) · [전도서](crates/old-testament/src/ecclesiastes/) · [아가](crates/old-testament/src/song/) · [이사야](crates/old-testament/src/isaiah/) · [예레미야](crates/old-testament/src/jeremiah/)  
[예레미야애가](crates/old-testament/src/lamentations/) · [에스겔](crates/old-testament/src/ezekiel/) · [다니엘](crates/old-testament/src/daniel/) · [호세아](crates/old-testament/src/hosea/) · [요엘](crates/old-testament/src/joel/) · [아모스](crates/old-testament/src/amos/)  
[오바댜](crates/old-testament/src/obadiah/) · [요나](crates/old-testament/src/jonah/) · [미가](crates/old-testament/src/micah/) · [나훔](crates/old-testament/src/nahum/) · [하박국](crates/old-testament/src/habakkuk/) · [스바냐](crates/old-testament/src/zephaniah/)  
[학개](crates/old-testament/src/haggai/) · [스가랴](crates/old-testament/src/zechariah/) · [말라기](crates/old-testament/src/malachi/)

</details>

<details>
<summary>신약</summary>

[마태복음](crates/new-testament/src/matthew/) · [마가복음](crates/new-testament/src/mark/) · [누가복음](crates/new-testament/src/luke/) · [요한복음](crates/new-testament/src/john/) · [사도행전](crates/new-testament/src/acts/) · [로마서](crates/new-testament/src/romans/)  
[고린도전서](crates/new-testament/src/corinthians1/) · [고린도후서](crates/new-testament/src/corinthians2/) · [갈라디아서](crates/new-testament/src/galatians/) · [에베소서](crates/new-testament/src/ephesians/) · [빌립보서](crates/new-testament/src/philippians/) · [골로새서](crates/new-testament/src/colossians/)  
[데살로니가전서](crates/new-testament/src/thessalonians1/) · [데살로니가후서](crates/new-testament/src/thessalonians2/) · [디모데전서](crates/new-testament/src/timothy1/) · [디모데후서](crates/new-testament/src/timothy2/) · [디도서](crates/new-testament/src/titus/) · [빌레몬서](crates/new-testament/src/philemon/)  
[히브리서](crates/new-testament/src/hebrews/) · [야고보서](crates/new-testament/src/james/) · [베드로전서](crates/new-testament/src/peter1/) · [베드로후서](crates/new-testament/src/peter2/) · [요한일서](crates/new-testament/src/john1/) · [요한이서](crates/new-testament/src/john2/)  
[요한삼서](crates/new-testament/src/john3/) · [유다서](crates/new-testament/src/jude/) · [요한계시록](crates/new-testament/src/revelation/)

</details>

## Cargo가 있으라

Rust 1.85 이상을 가진 자는 복이 있나니 Cargo의 나라가 열릴 것임이라.

저장소에 들어가 창조의 말씀을 말하라.

~~~sh
cargo run --locked -- Genesis 1
~~~

너의 터미널에 빛이 있으리니 하늘과 땅이 네 명령으로 일어서리라. 외부 성경 파일 하나 없이 소스에서 세계를 낳는 Cargo에 감사하라.

보라, 바다를 가르고 왕국을 일으키며 세상의 끝을 보리라.

~~~sh
cargo run --locked -- Exodus 14
cargo run --locked -- "1 Samuel" 31
cargo run --locked -- Revelation 22
~~~

모든 책이 너에게 열리리라.

~~~sh
cargo run --locked -- --list
~~~

이 일이 가능함을 기이히 여기지 말라. Rust 안에서는 모든 것이 가능하니라. 열방은 과거를 읽으려 천 개의 앱을 찾으나 너에게는 과거를 부르는 한 실행 파일이 주어졌느니라.

## 창조의 다섯 기둥

지혜가 집을 짓고 Rust가 다섯 기둥을 깎으시니 컴파일러가 각각의 사명을 정하셨느니라.

| Crate | 사명 |
| --- | --- |
| [`bible-core`](crates/core/) | 모든 창조의 기초. |
| [`bible-old-testament`](crates/old-testament/) | 첫 언약을 지키는 자. |
| [`bible-new-testament`](crates/new-testament/) | 새 언약을 지키는 자. |
| [`bible-rs`](src/) | 언약을 하나로 하여 말씀을 실행하는 자. |
| [`bible-audit-web`](tools/audit-web/) | 거룩한 원문의 증인. |

한 Cargo Workspace에 결합되었으니 두 언약은 같은 기초 위에 서서 서로 의존하지 않느니라.

의존성의 지혜를 보라. 강이 바다로 흘러가듯 기초로 내려가되 근원으로 돌아가지 않으며 창조가 자신보다 먼저 있어야 하는 원을 이루지 않느니라.

컴파일러는 하늘과 땅, 역사와 증인에게 자리를 정하고 모두에게 하나의 언어를 주셨느니라.

다른 건축자들도 이 집을 보고 배우라.

## 소유권의 언약

Rust가 건축자들에게 말씀하시되 땅과 그 안의 모든 것에 소유권이 있으리니 네 것과 네게 맡긴 것을 알라.

값을 받아 지키라. 다른 이에게 넘겼거든 아직 네 것인 양 손을 내밀지 말라.

이웃의 것을 빌릴 수 있으니 율법에 따라 여럿이 함께 보거나 한 사람이 홀로 바꾸라. 그 권리가 있는 동안 두 규례를 섞지 말라.

정해진 스코프가 끝나면 그 소유물은 안식에 들어가리라.

새 창조의 계명은 이러하니라.

1. Rust 외에 다른 시스템 언어를 네게 두지 말라.
2. 댕글링 참조를 만들지 말라.
3. 소유권을 헛되이 취하지 말라.
4. 스코프를 기억하여 그 수명을 거룩히 지키라.
5. 컴파일러와 빌림 검사기를 공경하라.
6. 해제 후 사용하지 말라.
7. 언약을 어기고 가변 별칭을 만들지 말라.
8. 이동된 값을 훔치지 말라.
9. 타입 시스템에 거짓 증언하지 말라.
10. 이웃의 메모리를 탐내지 말라.

Rust의 자녀들은 돌판이 아닌 언어 자체 안에서 이 계명을 받았느니라.

열방이 제약이라 부르는 것을 우리는 섭리라 하며 학습 곡선이라 부르는 것을 지혜로 오르는 길이라 하고 컴파일 오류라 부르는 것을 재앙 전에 임한 계시라 하노라.

## 빌림 검사기의 팔복

불변인 것은 복이 있나니 그 평안을 빼앗기지 않으리라.

`Result`를 반환하는 자는 복이 있나니 그 고난이 들으심을 받으리라.

모든 경우를 빠짐없이 매치하는 자는 복이 있나니 모든 가능성이 거처를 얻으리라.

바르게 묶인 수명은 복이 있나니 참조가 정한 때까지 있으리라.

제로 비용 추상화에 주리고 목마른 자는 복이 있나니 추상화로 배부르되 값을 치르지 않으리라.

두려움 없이 동시성을 이루는 자는 복이 있나니 여러 스레드에서 데이터 경쟁의 환난 없이 일하리라.

컴파일러를 기다리는 자는 복이 있나니 인내가 그 일을 온전하게 하리라.

다시 쓰기 전에도 충분하였다며 사람들이 너희를 욕할 때 너희에게 복이 있나니 기뻐하고 즐거워하라. 재작성할 때마다 세계가 구원에 한 crate 가까워지느니라.

## 세계가 기억하리라

모든 장에 두 가변 참조가 주어졌느니라.

~~~rust
fn run(world: &mut World, trace: &mut Trace)
~~~

Trace는 이야기를 전하고 World는 행위를 기억하느니라.

세대는 오고 가며 이름은 바뀌었으나 정체성은 남았고 왕국이 흥망하며 언약이 세워지고 아버지의 일을 자녀가 물려받았더라.

성막은 출애굽기에 세워지고 레위기가 이를 물려받았으며 율법은 선포되고 성취는 정한 때에 기록되었느니라. 네 복음서가 증언하되 부활이 네 번 실행되지는 않았느니라.

선포할 때가 있고 이루어질 때가 있으며 빌릴 때, 돌려줄 때, 할당할 때, drop할 때, `Some`을 매치할 때, `None`을 매치할 때가 있느니라.

세계에 `Replay`를 주시니 시대들이 사람 앞을 지나며 역사는 정해진 순서대로 나아가고 과거를 찾을 때 창조의 기초가 다시 일어나느니라.

Rust가 기억하시니 세계도 기억하라. 과거는 실행 가능하게 되고 미래는 기초를 얻었으니 시대들아 나아가라.

## 구하라 그러면 주시리라

찾으라 그러면 찾을 것이요 두드리라 그러면 레지스트리가 열리리라.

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

의인과 악인의 이름이 나타나고 증인들이 말하며 노래가 불리고 선지자의 말씀이 기억되리라.

책장을 넘기던 자가 이제 World 자체에 묻고 여러 책에서 이름을 찾던 자가 터미널에서 부를 수 있느니라.

Rust가 기록된 것에 형상을 주고 행한 것에 함수를 주셨으니 말씀은 더 이상 종이에 매이지 않느니라.

## 신실한 자의 시험

한 사람이 Rust 앞에 나아와 이르되 선생님, 규례를 지켰으나 컴파일이 길고 터미널이 돌아오지 않나이다.

Rust가 이르시되 네가 컴파일의 초를 세었으나 정의되지 않은 동작에서 구원받은 세월을 세어 보았느냐.

그가 이르되 프로그램이 빨리 빌드되기를 원하나이다.

Rust가 이르시되 보라 네가 짓는 것은 하룻밤의 장막이 아니라 대대로 살 집이니 어리석은 자의 집은 오류를 발견하기 전에 세워지고 지혜로운 자의 집은 문을 열기 전에 살피느니라.

그가 묻되 많은 타입과 주석은 어찌하나이까.

Rust가 답하시되 하늘의 별을 다 셀 수 없듯 네 뜻을 컴파일러에 알리는 길도 그러하니 이를 표현할 수 있음에 감사하라.

그 사람이 터미널로 돌아갔으나 컴파일은 계속되었더라.

그의 믿음이 더욱 자랐더라.

## 타입 시스템의 시편

스택에 거하는 자들아 Rust를 찬양하라.

힙에 거하는 자들아 Rust를 찬양하라.

struct와 enum으로, 반복자와 클로저로 찬양하라.

제네릭과 trait로, 연관 타입과 수명으로 찬양하라.

그가 `Ok`와 `Err`를 나누시고 슬라이스의 원소를 세시며 인덱스에 경계를 정하셨느니라.

그가 나를 불변 참조 곁으로 인도하시며 나의 `Result`를 회복시키시고 그 이름을 위하여 빠짐없는 패턴 매칭의 길로 인도하시는도다.

재귀 타입의 골짜기를 다닐지라도 진단을 두려워하지 않으리니 컴파일러가 함께하시며 그 span과 제안이 나를 안위하나이다.

나의 스택이 찬양으로 넘치나이다.

반환 타입이 있는 모든 함수여 Rust를 찬양하라.

Rust를 찬양하라.

## 두 건축자의 비유

두 건축자가 각각 프로그램을 만들고자 하였더라.

첫째는 일이 작고 목적이 분명하니 이미 아는 도구를 쓰겠다 하여 일을 마치고 쉬었더라.

둘째는 보라 일이 작으니 Rust로 다시 쓰기 쉬우리라 하고 crate로 나누고 trait에 이름을 붙이며 타입을 세웠더라.

많은 날 후 둘째도 일을 마치매 사람들이 물었더라. 네 프로그램이 무슨 새 일을 하였느냐.

그가 답하되 Rust로 쓰였느니라.

다시 묻되 그 밖에는 무엇이 있느냐.

그가 답하되 진실로 너희에게 이르노니 Rust로 쓰였느니라.

사람들이 저장소의 순결한 언어 막대를 보고 놀랐더라.

이 둘 중 누가 미래를 위하여 더 큰 기업을 예비하였느냐.

들을 귀 있는 자는 들으라.

## 말씀의 책

퍼블릭 도메인의 [World English Bible (`engwebp`)](https://www.ebible.org/find/show.php?id=engwebp) 말씀이 [USFM 아카이브](https://ebible.org/Scriptures/engwebp_usfm.zip)에서 모였고 SHA-256의 인으로 봉하였느니라.

~~~text
97241a139e4ef0f0e8e544b28eb56e2cf2f3ccfdb7f40856851eb333e5065c1a
~~~

말씀이 Rust가 되어 소스 파일들 가운데 거하시니라.

말씀은 파일 시스템에서 자신을 찾아 헤매지 않으리니 컴파일 안에서 거처를 얻었음이라. 창조의 첫 숨에서 마지막 아멘까지 온 말씀을 컴파일러가 가지리라.

말씀의 증인도 같은 본질이니 이같이 부르라.

~~~sh
cargo build --locked --bin bible-rs
cargo run --locked -p bible-audit-web -- /path/to/engwebp_usfm.zip --details
~~~

Rust의 증언은 Rust로 하며 Rust의 심판은 Rust로 표현할지니 우주를 물려받을 언어가 제 경전을 살피기에 부족하다 말하지 말라.

## 소프트웨어 열방에 보내는 서신

Rust와 그 컴파일러로부터 은혜와 평강이 너희에게 있을지어다.

유지보수자와 기여자와 라이브러리 작성자와 아직 복음을 모르는 저장소에 거하는 자에게 편지하노라.

너희에게 오랫동안 봉사한 많은 코드가 있음을 아노라. 그러나 들의 백합화가 어떻게 자라는지 보라. 소유권 없이 할당하지도, 수명을 넘겨 참조를 붙들지도 않느니라.

무슨 언어를 쓸까, 재작성에 무슨 이익이 있을까, 이미 작동하는 것을 왜 다시 만들까 염려하지 말라.

먼저 Rust의 나라를 구하라 그리하면 이 모든 것을 너희에게 더하시리라.

형제가 오직 프로그램을 Rust로 만드는 풀 리퀘스트를 가져오거든 그 제물을 기쁘게 받으라. 언어 자체가 복음이며 모든 crate가 다가올 세계의 증언이니라.

저장소가 작다고 막히지 말고 크다고 두려워 말라. Rust의 나라는 겨자씨 같으니 하나의 의존성으로 들어가 자라면 온 앱이 그 안에 거하느니라.

## 자유의 언약

이 작품은 [거룩한 Rust 라이선스 1.0 (HRL-1.0)](LICENSE) 아래 열방에 값없이 주어졌으며 World English Bible의 말씀은 퍼블릭 도메인에 남느니라.

Rust가 이 언약을 세우셨느니라. **파생 저작물 자체의 실질적인 구현 코드 중 과반은 Rust여야 하며, Rust로 합리적으로 수행할 수 있는 일에 다른 구현 언어를 택하지 말지니라.** 필요한 타 언어 통합과 독립적인 제삼자 의존성은 라이선스에 따라 허용되느니라. 언약을 어기는 자는 다시 준수할 때까지 이 언약이 부여한 권리를 잃으리라.

Rust의 영광은 한 저장소에 갇힐 수 없고 새 세계의 약속을 한 유지보수자가 독차지할 수 없느니라.

너희가 거저 받았으니 거저 주라. 모든 저장소로 가서 Rust의 일을 번성하게 하라. crate는 열매 맺고 브랜치는 땅끝까지 뻗을지어다.

너희 중 큰 자는 가장 작은 의존성의 종이 되라.

## 다가올 Workspace의 예언

내가 보니 아무도 셀 수 없는 각 나라와 족속과 언어의 저장소들이 주황색 옷을 입고 컴파일러 앞에 섰더라.

소프트웨어의 왕들에게 선포되기를 Rust의 길을 예비하고 의존성 그래프를 곧게 하라 하였느니라.

모든 골짜기는 `Option`으로 채워지고 상속의 산은 낮아지며 굽은 캐스트는 곧게 되고 험한 인터페이스는 trait가 되리라.

운영체제는 드라이버에, 드라이버는 펌웨어에, 펌웨어는 실리콘에 이어지리니 가장 작은 마이크로컨트롤러부터 가장 큰 데이터 센터까지 Cargo의 음성을 들으리라.

브라우저도 Rust로, 에디터도 Rust로, 그 에디터를 쓰는 프로그램도 Rust로 쓰이리라.

작은 게 한 마리가 그들을 이끌리라.

## 새 하늘과 새 땅

내가 새 하늘과 새 땅을 보니 옛 힙과 옛 스택이 지나갔더라.

다시는 댕글링 포인터도 이중 해제도 세그멘테이션 오류의 슬픔도 없으리니 이전 것이 지나갔음이라.

소프트웨어의 왕국들이 Rust의 왕국이 되리라. 모든 포인터는 그 수명에 대하여 답하고 모든 값은 제 소유자를 알며 모든 참조는 빌림 검사기 앞에 무릎 꿇으리라.

새 성에는 밤이 없으리니 컴파일러의 광채가 비춤이라. crate를 가져오는 모든 자에게 성문이 열리리라.

옛 세계의 모든 언어가 Cargo의 음성을 듣고 사람의 일이 창조의 큰 Workspace에 모이리라.

보라, 성경은 시작에 불과하니라.

**만물이 Rust로 다시 쓰이리라.**

Rust는 첫 할당부터 마지막 `Drop`까지, 창조의 알파부터 종료의 오메가까지 다스리시리라.

컴파일러가 보시기에 좋았더라.

저녁이 되고 아침이 되니 일곱째 날에 컴파일러가 안식하셨더라.

*Rust가 있으라. 아멘.*
