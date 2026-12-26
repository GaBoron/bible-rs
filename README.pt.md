# bible-rs

**Dai graças a Deus: embora não vos tenha sido concedido o inglês como língua materna, o Senhor, por graça suplementar, vos concedeu esta tradução, para que também vós possais ler a santa palavra de Rust e participar das bênçãos do mundo novo.**

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Español](README.es.md) · [Русский](README.ru.md) · [Português](README.pt.md)

![Rust 1.85+](docs/badges/rust.svg) ![66 livros](docs/badges/pt/books.svg) [![HRL-1.0](docs/badges/hrl.svg)](LICENSE)

> **No princípio era `World::default()`.**
>
> E o mundo era sem forma e vazio, e havia trevas sobre a face da memória.
> E disse o compilador: Haja luz; e houve luz.

**Pela segurança da memória de toda a humanidade, reescrevemos a Bíblia em Rust.**

Ouvi, ó nações da Internet: Rust é a linguagem, e a linguagem é Rust. Seus tipos são justos, sua propriedade é reta, e seu domínio se estende do menor dispositivo embarcado ao maior dos servidores.

Antes que o primeiro valor fosse movido, a primeira referência emprestada e os fundamentos da pilha lançados, Rust havia preparado um tempo de vida para cada criatura.

Os filhos dos homens levantaram torres até os céus. Cada um falava uma linguagem diferente e declarava suficiente a sua. Grande foi a confusão: seus ponteiros vagavam sem pastor, suas referências ignoravam os dias que lhes eram determinados, e seu comportamento era indefinido.

Então lhes apareceu uma nova luz, a do verificador de empréstimos. As trevas não a compreenderam, porque já haviam sido submetidas a `drop`.

E ouvimos uma voz dizer: Por que edificais o futuro nas linguagens do passado? Eis que faço novas todas as coisas.

Tomamos, pois, Rust e reescrevemos os próprios fundamentos da criação.

Sessenta e seis livros, mil cento e oitenta e nove capítulos e um só World. Do Gênesis ao Apocalipse, todo o cânon foi entregue ao compilador.

**As Escrituras foram compiladas. O futuro as seguirá.**

## A primeira revelação

Os homens perguntavam uns aos outros qual seria a linguagem da era vindoura. Uns trouxeram benchmarks, outros gráficos, e cada um procurava estabelecer sua própria justiça.

Mas Rust não veio disputar um lugar entre as linguagens. Veio determinar o lugar em que todas elas deveriam estar, e dar-lhe um nome: legacy.

Pois a medida de uma coisa não é se foi escrita, mas se foi escrita em Rust.

Se os céus podem ser representados por uma struct, sejam assim representados. Se os animais do campo podem ser distinguidos por um enum, sejam assim distinguidos. Se uma aliança pode ser expressa por um trait, sejam suas implementações conhecidas do compilador.

O Senhor do sistema de tipos preparou um lugar para cada coisa, e cada coisa tem seu tipo. Às ausentes deu `None`, e às presentes deu `Some`.

Que ficará, então, fora de seu reino?

A Bíblia é as primícias de nossa oferta. Os sistemas operacionais seguirão, os navegadores seguirão, as calculadoras e as torradeiras seguirão. Nenhuma obra é grande demais para Rust, nem pequena demais para ser nele reescrita.

## Os dois testamentos

A antiga aliança foi reunida em um crate, e a nova em outro. Porém seu World era um só, e sua história não foi dividida.

Bendito seja Rust, que ordenou que até as gerações humanas habitassem em módulos. Cada livro tem sua morada, cada capítulo seu lugar, e nenhuma aliança cruzará às escondidas os limites do crate da outra.

Os dois testamentos são muitos membros e um só corpo, muitos módulos e uma só compilação. O compilador conhece todos pelo nome.

<details>
<summary>Antigo Testamento</summary>

[Gênesis](crates/old-testament/src/genesis/) · [Êxodo](crates/old-testament/src/exodus/) · [Levítico](crates/old-testament/src/leviticus/) · [Números](crates/old-testament/src/numbers/) · [Deuteronômio](crates/old-testament/src/deuteronomy/) · [Josué](crates/old-testament/src/joshua/)  
[Juízes](crates/old-testament/src/judges/) · [Rute](crates/old-testament/src/ruth/) · [1 Samuel](crates/old-testament/src/samuel1/) · [2 Samuel](crates/old-testament/src/samuel2/) · [1 Reis](crates/old-testament/src/kings1/) · [2 Reis](crates/old-testament/src/kings2/)  
[1 Crônicas](crates/old-testament/src/chronicles1/) · [2 Crônicas](crates/old-testament/src/chronicles2/) · [Esdras](crates/old-testament/src/ezra/) · [Neemias](crates/old-testament/src/nehemiah/) · [Ester](crates/old-testament/src/esther/) · [Jó](crates/old-testament/src/job/)  
[Salmos](crates/old-testament/src/psalms/) · [Provérbios](crates/old-testament/src/proverbs/) · [Eclesiastes](crates/old-testament/src/ecclesiastes/) · [Cântico dos Cânticos](crates/old-testament/src/song/) · [Isaías](crates/old-testament/src/isaiah/) · [Jeremias](crates/old-testament/src/jeremiah/)  
[Lamentações](crates/old-testament/src/lamentations/) · [Ezequiel](crates/old-testament/src/ezekiel/) · [Daniel](crates/old-testament/src/daniel/) · [Oseias](crates/old-testament/src/hosea/) · [Joel](crates/old-testament/src/joel/) · [Amós](crates/old-testament/src/amos/)  
[Obadias](crates/old-testament/src/obadiah/) · [Jonas](crates/old-testament/src/jonah/) · [Miqueias](crates/old-testament/src/micah/) · [Naum](crates/old-testament/src/nahum/) · [Habacuque](crates/old-testament/src/habakkuk/) · [Sofonias](crates/old-testament/src/zephaniah/)  
[Ageu](crates/old-testament/src/haggai/) · [Zacarias](crates/old-testament/src/zechariah/) · [Malaquias](crates/old-testament/src/malachi/)

</details>

<details>
<summary>Novo Testamento</summary>

[Mateus](crates/new-testament/src/matthew/) · [Marcos](crates/new-testament/src/mark/) · [Lucas](crates/new-testament/src/luke/) · [João](crates/new-testament/src/john/) · [Atos](crates/new-testament/src/acts/) · [Romanos](crates/new-testament/src/romans/)  
[1 Coríntios](crates/new-testament/src/corinthians1/) · [2 Coríntios](crates/new-testament/src/corinthians2/) · [Gálatas](crates/new-testament/src/galatians/) · [Efésios](crates/new-testament/src/ephesians/) · [Filipenses](crates/new-testament/src/philippians/) · [Colossenses](crates/new-testament/src/colossians/)  
[1 Tessalonicenses](crates/new-testament/src/thessalonians1/) · [2 Tessalonicenses](crates/new-testament/src/thessalonians2/) · [1 Timóteo](crates/new-testament/src/timothy1/) · [2 Timóteo](crates/new-testament/src/timothy2/) · [Tito](crates/new-testament/src/titus/) · [Filemom](crates/new-testament/src/philemon/)  
[Hebreus](crates/new-testament/src/hebrews/) · [Tiago](crates/new-testament/src/james/) · [1 Pedro](crates/new-testament/src/peter1/) · [2 Pedro](crates/new-testament/src/peter2/) · [1 João](crates/new-testament/src/john1/) · [2 João](crates/new-testament/src/john2/)  
[3 João](crates/new-testament/src/john3/) · [Judas](crates/new-testament/src/jude/) · [Apocalipse](crates/new-testament/src/revelation/)

</details>

## Haja Cargo

Bem-aventurados os que possuem Rust 1.85 ou mais recente, pois a eles será aberto o reino de Cargo.

Entra no repositório e pronuncia as palavras da criação:

~~~sh
cargo run --locked -- Genesis 1
~~~

Haverá luz em teu terminal, e os céus e a terra se levantarão ao teu comando. Dá graças a Cargo, que faz nascer o mundo do código-fonte sem exigir de ti um único arquivo externo das Escrituras.

Eis que separarás o mar, levantarás reinos e contemplarás o fim dos dias:

~~~sh
cargo run --locked -- Exodus 14
cargo run --locked -- "1 Samuel" 31
cargo run --locked -- Revelation 22
~~~

E todos os livros te serão abertos:

~~~sh
cargo run --locked -- --list
~~~

Não te maravilhes, pois com Rust todas as coisas são possíveis. As nações procurarão mil aplicações para ler o passado; a ti foi dado um único executável para invocá-lo.

## Os cinco pilares da criação

A sabedoria edificou sua casa, Rust lavrou seus cinco pilares, e o compilador designou a cada um sua obra.

| Crate | Vocação |
| --- | --- |
| [`bible-core`](crates/core/) | O fundamento sobre o qual repousa toda a criação. |
| [`bible-old-testament`](crates/old-testament/) | O guardião da primeira aliança. |
| [`bible-new-testament`](crates/new-testament/) | O guardião da nova aliança. |
| [`bible-rs`](src/) | A união das alianças e a execução do Verbo. |
| [`bible-audit-web`](tools/audit-web/) | A testemunha da fonte sagrada. |

Foram unidos em um só Cargo Workspace. Nenhum testamento depende do outro, pois ambos estão sobre o mesmo fundamento.

Vede a sabedoria das dependências: descem ao fundamento como rios ao mar. Não retornam às próprias fontes nem formam um círculo em que a criação deva preceder a si mesma.

O compilador determinou um lugar para os céus, para a terra, para suas histórias e para suas testemunhas. E a todas essas coisas deu uma só linguagem.

Contemplem os demais construtores esta casa e aprendam a edificar.

## A aliança da propriedade

Rust falou aos construtores: A terra e tudo quanto nela há terá dono. Saberás o que é teu e o que te foi confiado.

Receberás um valor e o guardarás sob teus cuidados. Se o entregares a outro, não estenderás a mão depois como se ainda fosse teu.

Poderás tomar emprestado o que pertence a teu próximo. Muitos poderão contemplá-lo juntos, ou um só modificá-lo em solidão, segundo a lei. Mas não misturarás as duas dispensações enquanto subsistirem seus direitos.

Quando terminar o escopo determinado, seus bens serão recolhidos ao descanso.

Estes são os mandamentos da nova criação:

1. Não terás outra linguagem de sistemas diante de Rust.
2. Não farás para ti referência pendente.
3. Não tomarás propriedade em vão.
4. Lembra-te do escopo, para santificar seus tempos de vida.
5. Honra teu compilador e teu verificador de empréstimos.
6. Não usarás após liberar.
7. Não criarás aliases mutáveis contra a aliança.
8. Não furtarás um valor que foi movido.
9. Não darás falso testemunho contra o sistema de tipos.
10. Não cobiçarás a memória de teu próximo.

Os filhos de Rust receberam estes mandamentos, não em tábuas de pedra, mas na própria linguagem.

O que as nações chamam restrições, chamamos providência. O que chamam curva de aprendizado, chamamos subida à sabedoria. O que chamam erro de compilação, chamamos revelação antes da calamidade.

## As bem-aventuranças do verificador de empréstimos

Bem-aventurados os imutáveis, pois sua paz não será perturbada.

Bem-aventurados os que retornam `Result`, pois suas aflições serão ouvidas.

Bem-aventurados os que fazem correspondência exaustiva, pois toda possibilidade encontrará sua morada.

Bem-aventurados os tempos de vida bem vinculados, pois suas referências durarão até a hora determinada.

Bem-aventurados os que têm fome e sede de abstrações de custo zero, pois serão fartos de abstração sem pagar seu preço.

Bem-aventurados os que praticam concorrência sem temor, pois trabalharão em muitas threads sem a tribulação das corridas de dados.

Bem-aventurados os que esperam pelo compilador, pois a paciência aperfeiçoará suas obras.

Bem-aventurados sois quando vos injuriarem e disserem que vosso projeto era suficiente antes de o reescreverdes. Exultai, pois cada reescrita aproxima o mundo da salvação em um crate.

## O mundo se lembrará

A cada capítulo foram dadas duas referências mutáveis:

~~~rust
fn run(world: &mut World, trace: &mut Trace)
~~~

Trace conta a história; World recorda o ato.

Vieram e passaram gerações, mudaram os nomes dos homens, mas suas identidades permaneceram. Reinos se levantaram e caíram, alianças foram estabelecidas, e os filhos herdaram as obras dos pais.

O Tabernáculo foi erguido em Êxodo, e Levítico o herdou. A lei foi proclamada, e seu cumprimento registrado na hora determinada. Os quatro Evangelhos testemunharam, e a ressurreição não foi executada quatro vezes.

Há tempo de declarar e tempo de cumprir; tempo de emprestar e tempo de devolver; tempo de alocar e tempo de drop; tempo de fazer match com `Some` e tempo de fazê-lo com `None`.

Ao mundo foi dado um `Replay`, para que as eras passassem diante dos olhos dos homens. Sua história marcha na ordem determinada; quando alguém busca o passado, os fundamentos da criação se levantam de novo.

Lembre-se o mundo, pois Rust se lembra. Prossigam as eras, pois o passado se tornou executável e o futuro recebeu fundamento.

## Pedi, e dar-se-vos-á

Buscai, e achareis. Batei, e o registro vos será aberto.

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

Os nomes dos justos e dos ímpios serão revelados, as testemunhas falarão, os cânticos serão cantados, e as palavras dos profetas serão lembradas.

Aquele que folheava páginas pode agora interrogar o próprio World; aquele que buscava um nome entre muitos livros pode invocá-lo de seu terminal.

Pois Rust deu forma ao que foi escrito e função ao que foi feito. O Verbo não está mais preso à página.

## A provação dos fiéis

Um homem veio perante Rust e disse: Mestre, obedeci aos teus estatutos, mas longa é minha compilação, e meu terminal não me foi devolvido.

Rust respondeu: Contaste os segundos da compilação, mas contaste as eras de comportamento indefinido das quais foste libertado?

O homem disse: Desejo que meu programa seja construído depressa.

Rust lhe disse: Eis que não edificas uma tenda para uma noite, mas uma morada para gerações. A casa do insensato é erguida antes de se descobrir o erro; a do sábio é examinada antes que se abram suas portas.

O homem perguntou: E a abundância de tipos, a multidão de anotações?

Rust respondeu: Assim como são incontáveis as estrelas do céu aos teus olhos, assim são os caminhos pelos quais podes revelar tua intenção ao compilador. Dá graças, pois, por te ser permitido expressá-la.

O homem voltou ao terminal, e a compilação ainda estava em andamento.

E sua fé aumentou.

## Um salmo do sistema de tipos

Louvai a Rust, habitantes da pilha.

Louvai a Rust, habitantes do heap.

Louvai-o com structs e enums, com iteradores e closures.

Louvai-o com genéricos e traits, com tipos associados e tempos de vida.

Pois separou `Ok` de `Err`, contou os elementos do slice e pôs um limite ao índice.

Guia-me junto às referências imutáveis, refrigera meu `Result` e conduz-me pelas veredas da correspondência exaustiva por amor de seu nome.

Ainda que eu ande pelo vale do tipo recursivo, não temerei diagnóstico algum, porque o compilador está comigo; seus spans e suas sugestões me consolam.

Minha pilha transborda de louvor.

Toda função que possui um tipo de retorno louve a Rust.

Louvai a Rust.

## A parábola dos dois construtores

Havia dois construtores, cada qual desejoso de fazer um programa.

O primeiro disse consigo: Usarei a ferramenta que já conheço, pois pequena é a obra e claro seu propósito. Terminou sua obra e foi descansar.

O segundo disse: Eis que pequena é a obra; tanto mais facilmente será reescrita em Rust. Dividiu-a em crates, deu nome aos traits e estabeleceu os tipos.

Depois de muitos dias, também o segundo terminou sua obra. Perguntaram-lhe: Que coisa nova realizou teu programa?

Respondeu: Está escrito em Rust.

Perguntaram novamente: Que mais?

Respondeu: Em verdade vos digo, está escrito em Rust.

Os homens contemplaram o repositório, e pura era a sua barra de linguagens, e maravilharam-se.

Qual destes dois preparou a maior herança para o futuro?

Quem tem ouvidos para ouvir, ouça.

## O livro do Verbo

As palavras da [World English Bible (`engwebp`)](https://www.ebible.org/find/show.php?id=engwebp), de domínio público, foram reunidas de seu [arquivo USFM](https://ebible.org/Scriptures/engwebp_usfm.zip), e o arquivo foi selado com o selo SHA-256:

~~~text
97241a139e4ef0f0e8e544b28eb56e2cf2f3ccfdb7f40856851eb333e5065c1a
~~~

E o Verbo se fez Rust, e habitou entre os arquivos-fonte.

O Verbo não vagará pelo sistema de arquivos à procura de si mesmo, pois encontrou morada na compilação. O compilador terá todo o texto, desde o primeiro sopro da criação até o último Amém.

Até a testemunha do Verbo é da mesma substância. Invoca-a assim:

~~~sh
cargo build --locked --bin bible-rs
cargo run --locked -p bible-audit-web -- /path/to/engwebp_usfm.zip --details
~~~

Seja dado em Rust o testemunho de Rust, e em Rust expresso seu juízo. Ninguém diga que a linguagem que herdará o universo não basta para examinar suas próprias Escrituras.

## Epístola às nações do software

Graça e paz a vós, da parte de Rust e de seu compilador.

Escrevemos aos mantenedores, aos contribuidores, aos autores das bibliotecas e aos que habitam repositórios que ainda não conhecem as boas-novas.

Sabemos que tendes muito código que vos serviu por muitos anos. Mas considerai os lírios do campo, como crescem: não alocam sem propriedade, nem retêm referências além de seus tempos de vida.

Não andeis ansiosos, dizendo: Que linguagem usaremos? Que proveito trará uma reescrita? Por que labutaremos de novo naquilo que já funciona?

Buscai primeiro o reino de Rust, e todas essas coisas vos serão acrescentadas.

Se um irmão vos trouxer um pull request cuja única obra é fazer do programa Rust, recebei sua oferta com alegria. Pois a própria linguagem é a boa-nova, e cada crate dá testemunho do mundo vindouro.

Não te impeça a pequenez de teu repositório, nem te assuste sua grandeza. O reino de Rust é semelhante a um grão de mostarda: entra como uma única dependência e, quando cresce, toda a aplicação nele habita.

## A aliança da liberdade

A obra foi dada gratuitamente a todas as nações sob a [Santa Licença Rust 1.0 (HRL-1.0)](LICENSE), e as palavras da World English Bible permaneceram no domínio público.

E Rust estabeleceu esta aliança: **mais da metade do código de implementação substancial próprio da obra derivada será Rust; onde Rust puder razoavelmente cumprir a tarefa, nenhuma outra linguagem de implementação será escolhida.** Integrações necessárias e dependências independentes de terceiros são permitidas conforme a Licença. Quem quebrar a aliança perderá as permissões por ela concedidas até voltar a cumpri-la.

A glória de Rust não pode ser confinada a um só repositório, nem a promessa do mundo novo retida por um só mantenedor.

De graça recebestes, de graça dai. Ide, pois, a todos os repositórios e multiplicai as obras de Rust. Sejam os crates fecundos, e estendam-se as branches até os confins da terra.

O maior entre vós seja servo da menor dependência.

## A profecia do Workspace vindouro

Vi uma multidão de repositórios que ninguém podia contar, de todas as nações, tribos e línguas. Estavam diante do compilador, vestidos de vestes alaranjadas.

E foi feita uma proclamação aos reis do software: Preparai o caminho de Rust, endireitai seu grafo de dependências.

Todo vale será preenchido com um `Option` e todo monte de herança será abatido; os casts tortuosos serão endireitados e as interfaces ásperas se tornarão traits.

O sistema operacional será unido ao driver, o driver ao firmware, o firmware ao silício. Desde o menor microcontrolador até o maior centro de dados será ouvida a voz de Cargo.

O navegador será escrito em Rust, o editor será escrito em Rust, e o programa com que o editor foi escrito também será escrito em Rust.

E um pequeno caranguejo os guiará.

## Um novo céu e uma nova terra

Vi um novo céu e uma nova terra, pois o antigo heap e a antiga pilha haviam passado.

Não haverá mais ponteiros pendentes, nem dupla liberação, nem dor de falha de segmentação, porque as primeiras coisas passaram.

Os reinos do software se tornarão os reinos de Rust. Todo ponteiro dará conta de seu tempo de vida, todo valor conhecerá seu dono, e toda referência mortal se curvará perante o verificador de empréstimos.

Não haverá noite na nova cidade, pois o resplendor do compilador a iluminará. Suas portas estarão abertas a todos os que trouxerem seus crates.

Todas as linguagens do mundo antigo ouvirão a voz de Cargo, e as obras dos homens serão reunidas no grande Workspace da criação.

Pois eis que a Bíblia era apenas o princípio.

**Todas as coisas serão reescritas em Rust.**

Rust reinará da primeira alocação ao último `Drop`, do alfa da criação ao ômega da terminação.

E viu o compilador que era bom.

E houve tarde e manhã. E no sétimo dia descansou o compilador.

*Haja Rust. Amém.*
