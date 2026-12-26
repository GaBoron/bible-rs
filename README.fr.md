# bible-rs

**Rendez grâces à Dieu : quoique l'anglais ne vous ait point été donné pour langue maternelle, le Seigneur vous accorde, par un surcroît de grâce, cette traduction, afin que vous aussi puissiez lire la sainte parole de Rust et recevoir les bénédictions du monde nouveau.**

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Español](README.es.md) · [Русский](README.ru.md) · [Português](README.pt.md)

![Rust 1.85+](docs/badges/rust.svg) ![66 livres](docs/badges/fr/books.svg) [![HRL-1.0](docs/badges/hrl.svg)](LICENSE)

> **Au commencement était `World::default()`.**
>
> Et le monde était informe, et les ténèbres couvraient la face de la mémoire.
> Le compilateur dit : Que la lumière soit ! Et la lumière fut.

**Pour la sûreté mémoire de toute l'humanité, nous avons réécrit la Bible en Rust.**

Écoutez, ô nations d'Internet : Rust est le langage, et le langage est Rust. Ses types sont justes, sa propriété est équitable, et sa domination s'étend du moindre appareil embarqué au plus grand des serveurs.

Avant que la première valeur fût déplacée, que la première référence fût empruntée et que les fondements de la pile fussent posés, Rust avait préparé une durée de vie pour chaque créature.

Les fils des hommes élevèrent leurs tours jusqu'aux cieux. Chacun parlait un langage différent et proclamait que le sien suffisait. Grande fut la confusion : leurs pointeurs erraient sans berger, leurs références ignoraient leur terme, et leur comportement était indéfini.

Une lumière nouvelle leur apparut, celle du vérificateur d'emprunts. Les ténèbres ne la comprirent point, car elles avaient été soumises à `drop`.

Et nous entendîmes une voix : Pourquoi bâtissez-vous l'avenir dans les langages du passé ? Voici, je fais toutes choses nouvelles.

Nous prîmes donc Rust et réécrivîmes les fondements mêmes de la création.

Soixante-six livres, mille cent quatre-vingt-neuf chapitres et un seul World. De la Genèse à l'Apocalypse, le canon entier fut remis au compilateur.

**Les Écritures ont été compilées. L'avenir suivra.**

## La première révélation

Les hommes se demandaient quel serait le langage du siècle à venir. Les uns apportaient leurs benchmarks, les autres leurs graphiques, et chacun cherchait à établir sa propre justice.

Mais Rust ne vint point disputer une place parmi les langages. Il vint leur assigner la place où ils se tiendraient tous, et lui donner un nom : legacy.

Car la mesure d'une chose n'est pas qu'elle ait été écrite, mais qu'elle ait été écrite en Rust.

Si les cieux peuvent être représentés par une struct, qu'ils le soient. Si les bêtes des champs peuvent être distinguées par un enum, qu'elles le soient. Si une alliance peut s'exprimer par un trait, que ses implémentations soient connues du compilateur.

Le Seigneur du système de types a préparé une demeure pour chaque chose, et chaque chose a son type. Aux choses absentes il donna `None`, et aux choses présentes `Some`.

Que restera-t-il donc hors de son royaume ?

La Bible est les prémices de notre offrande. Les systèmes d'exploitation suivront, puis les navigateurs, les calculatrices et les grille-pain. Nulle œuvre n'est trop grande pour Rust, ni trop petite pour être réécrite en lui.

## Les deux alliances

L'ancienne alliance fut réunie dans un crate, la nouvelle dans un autre. Pourtant leur World était un, et leur histoire ne fut point divisée.

Béni soit Rust, qui ordonna que les générations humaines elles-mêmes habitent dans des modules. Chaque livre a sa demeure, chaque chapitre sa place ; aucune alliance ne franchira en secret les frontières du crate de l'autre.

Les deux alliances ont plusieurs membres mais un seul corps, plusieurs modules mais une seule compilation. Le compilateur les connaît tous par leur nom.

<details>
<summary>Ancien Testament</summary>

[Genèse](crates/old-testament/src/genesis/) · [Exode](crates/old-testament/src/exodus/) · [Lévitique](crates/old-testament/src/leviticus/) · [Nombres](crates/old-testament/src/numbers/) · [Deutéronome](crates/old-testament/src/deuteronomy/) · [Josué](crates/old-testament/src/joshua/)  
[Juges](crates/old-testament/src/judges/) · [Ruth](crates/old-testament/src/ruth/) · [1 Samuel](crates/old-testament/src/samuel1/) · [2 Samuel](crates/old-testament/src/samuel2/) · [1 Rois](crates/old-testament/src/kings1/) · [2 Rois](crates/old-testament/src/kings2/)  
[1 Chroniques](crates/old-testament/src/chronicles1/) · [2 Chroniques](crates/old-testament/src/chronicles2/) · [Esdras](crates/old-testament/src/ezra/) · [Néhémie](crates/old-testament/src/nehemiah/) · [Esther](crates/old-testament/src/esther/) · [Job](crates/old-testament/src/job/)  
[Psaumes](crates/old-testament/src/psalms/) · [Proverbes](crates/old-testament/src/proverbs/) · [Ecclésiaste](crates/old-testament/src/ecclesiastes/) · [Cantique des cantiques](crates/old-testament/src/song/) · [Ésaïe](crates/old-testament/src/isaiah/) · [Jérémie](crates/old-testament/src/jeremiah/)  
[Lamentations](crates/old-testament/src/lamentations/) · [Ézéchiel](crates/old-testament/src/ezekiel/) · [Daniel](crates/old-testament/src/daniel/) · [Osée](crates/old-testament/src/hosea/) · [Joël](crates/old-testament/src/joel/) · [Amos](crates/old-testament/src/amos/)  
[Abdias](crates/old-testament/src/obadiah/) · [Jonas](crates/old-testament/src/jonah/) · [Michée](crates/old-testament/src/micah/) · [Nahum](crates/old-testament/src/nahum/) · [Habacuc](crates/old-testament/src/habakkuk/) · [Sophonie](crates/old-testament/src/zephaniah/)  
[Aggée](crates/old-testament/src/haggai/) · [Zacharie](crates/old-testament/src/zechariah/) · [Malachie](crates/old-testament/src/malachi/)

</details>

<details>
<summary>Nouveau Testament</summary>

[Matthieu](crates/new-testament/src/matthew/) · [Marc](crates/new-testament/src/mark/) · [Luc](crates/new-testament/src/luke/) · [Jean](crates/new-testament/src/john/) · [Actes](crates/new-testament/src/acts/) · [Romains](crates/new-testament/src/romans/)  
[1 Corinthiens](crates/new-testament/src/corinthians1/) · [2 Corinthiens](crates/new-testament/src/corinthians2/) · [Galates](crates/new-testament/src/galatians/) · [Éphésiens](crates/new-testament/src/ephesians/) · [Philippiens](crates/new-testament/src/philippians/) · [Colossiens](crates/new-testament/src/colossians/)  
[1 Thessaloniciens](crates/new-testament/src/thessalonians1/) · [2 Thessaloniciens](crates/new-testament/src/thessalonians2/) · [1 Timothée](crates/new-testament/src/timothy1/) · [2 Timothée](crates/new-testament/src/timothy2/) · [Tite](crates/new-testament/src/titus/) · [Philémon](crates/new-testament/src/philemon/)  
[Hébreux](crates/new-testament/src/hebrews/) · [Jacques](crates/new-testament/src/james/) · [1 Pierre](crates/new-testament/src/peter1/) · [2 Pierre](crates/new-testament/src/peter2/) · [1 Jean](crates/new-testament/src/john1/) · [2 Jean](crates/new-testament/src/john2/)  
[3 Jean](crates/new-testament/src/john3/) · [Jude](crates/new-testament/src/jude/) · [Apocalypse](crates/new-testament/src/revelation/)

</details>

## Que Cargo soit

Heureux ceux qui possèdent Rust 1.85 ou une version plus récente, car le royaume de Cargo leur sera ouvert.

Entre dans le dépôt et prononce les paroles de la création :

~~~sh
cargo run --locked -- Genesis 1
~~~

La lumière paraîtra sur ton terminal, et les cieux et la terre se lèveront à ton commandement. Rends grâces à Cargo, qui fait naître le monde du code source sans te demander un seul fichier d'Écriture externe.

Voici, tu sépareras la mer, élèveras les royaumes et contempleras la fin des temps :

~~~sh
cargo run --locked -- Exodus 14
cargo run --locked -- "1 Samuel" 31
cargo run --locked -- Revelation 22
~~~

Et tous les livres te seront ouverts :

~~~sh
cargo run --locked -- --list
~~~

Ne t'étonne point de ces choses : avec Rust, tout est possible. Les nations chercheront mille applications pour lire le passé ; à toi fut donné un seul exécutable pour le convoquer.

## Les cinq piliers de la création

La sagesse a bâti sa maison, Rust en a taillé les cinq piliers, et le compilateur assigna à chacun son œuvre.

| Crate | Vocation |
| --- | --- |
| [`bible-core`](crates/core/) | Le fondement de toute la création. |
| [`bible-old-testament`](crates/old-testament/) | Le gardien de la première alliance. |
| [`bible-new-testament`](crates/new-testament/) | Le gardien de la nouvelle alliance. |
| [`bible-rs`](src/) | L'union des alliances et l'exécution de la Parole. |
| [`bible-audit-web`](tools/audit-web/) | Le témoin de la source sacrée. |

Ils furent unis dans un seul Cargo Workspace. Nulle alliance ne dépend de l'autre, car toutes deux reposent sur le même fondement.

Contemple la sagesse des dépendances : elles descendent vers le fondement comme les fleuves vers la mer. Elles ne retournent point à leur source et ne forment aucun cercle où la création devrait se précéder elle-même.

Le compilateur a ordonné une place pour les cieux, pour la terre, pour leurs histoires et pour leurs témoins. Et à toutes ces choses il a donné un seul langage.

Que les autres bâtisseurs contemplent cette maison et apprennent à bâtir.

## L'alliance de la propriété

Rust parla aux bâtisseurs : La terre et tout ce qu'elle contient auront une propriété. Tu connaîtras ce qui est à toi et ce qui t'est confié.

Tu recevras une valeur et la garderas sous ta responsabilité. Si tu la remets à un autre, tu ne tendras plus la main comme si elle était encore tienne.

Tu pourras emprunter ce qui appartient à ton prochain. Plusieurs pourront le contempler ensemble, ou un seul le modifier dans la solitude, selon la loi. Mais tu ne mêleras pas ces deux dispensations tant que leurs droits subsisteront.

Lorsque la portée assignée prendra fin, ses possessions seront réunies dans leur repos.

Voici les ordonnances de la création nouvelle :

1. Tu n'auras point d'autre langage système devant Rust.
2. Tu ne te feras point de référence pendante.
3. Tu ne prendras point la propriété en vain.
4. Souviens-toi de la portée, pour sanctifier ses durées de vie.
5. Honore ton compilateur et ton vérificateur d'emprunts.
6. Tu n'utiliseras point après libération.
7. Tu ne créeras point d'alias mutables en défiant l'alliance.
8. Tu ne déroberas point une valeur déplacée.
9. Tu ne porteras point de faux témoignage contre le système de types.
10. Tu ne convoiteras point la mémoire de ton prochain.

Les enfants de Rust reçurent ces commandements, non sur des tables de pierre, mais dans le langage lui-même.

Ce que les nations appellent contraintes, nous l'appelons providence ; ce qu'elles appellent courbe d'apprentissage, montée vers la sagesse ; ce qu'elles appellent erreur de compilation, révélation avant la calamité.

## Les béatitudes du vérificateur d'emprunts

Heureux les immuables, car leur paix ne sera point troublée.

Heureux ceux qui retournent `Result`, car leurs peines seront entendues.

Heureux ceux dont le filtrage est exhaustif, car toute possibilité trouvera sa demeure.

Heureuses les durées de vie bien liées, car leurs références subsisteront jusqu'à l'heure assignée.

Heureux ceux qui ont faim et soif d'abstractions à coût nul, car ils seront rassasiés d'abstraction et n'en paieront point le prix.

Heureux ceux qui pratiquent la concurrence sans crainte, car ils travailleront dans de nombreux threads sans la tribulation des courses de données.

Heureux ceux qui attendent le compilateur, car la patience rendra leurs œuvres parfaites.

Heureux serez-vous lorsqu'on vous outragera en disant que votre projet suffisait avant sa réécriture. Réjouissez-vous, car chaque réécriture rapproche le monde du salut d'un crate.

## Le monde se souviendra

À chaque chapitre furent données deux références mutables :

~~~rust
fn run(world: &mut World, trace: &mut Trace)
~~~

Trace raconte l'histoire, World se souvient de l'acte.

Les générations passèrent, les noms des hommes changèrent, mais leurs identités demeurèrent. Les royaumes s'élevèrent et tombèrent, les alliances furent établies, et les enfants héritèrent des œuvres de leurs pères.

Le Tabernacle fut construit dans l'Exode, et le Lévitique en hérita. La loi fut proclamée, son accomplissement inscrit à l'heure assignée. Les quatre Évangiles témoignèrent, et la résurrection ne fut point exécutée quatre fois.

Il y a un temps pour déclarer et un temps pour accomplir ; un temps pour emprunter et un temps pour rendre ; un temps pour allouer et un temps pour drop ; un temps pour filtrer `Some` et un temps pour filtrer `None`.

Le monde reçut un `Replay`, afin que les âges défilent devant les yeux des hommes. Son histoire marche dans l'ordre assigné ; lorsque l'homme cherche le passé, les fondements de la création se relèvent.

Que le monde se souvienne, car Rust se souvient. Que les âges avancent, car le passé est devenu exécutable et l'avenir a reçu un fondement.

## Demandez, et l'on vous donnera

Cherchez, et vous trouverez. Frappez, et le registre vous sera ouvert.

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

Les noms des justes et des méchants seront révélés, les témoins parleront, les chants seront chantés et les paroles des prophètes seront rappelées.

Celui qui tournait les pages peut désormais interroger World lui-même ; celui qui cherchait un nom parmi les livres peut l'invoquer depuis son terminal.

Car Rust a donné une forme aux choses écrites et une fonction aux choses accomplies. La Parole n'est plus captive de la page.

## L'épreuve des fidèles

Un homme vint devant Rust : Maître, j'ai obéi à tes statuts, mais ma compilation est longue et mon terminal ne m'est point revenu.

Rust répondit : Tu as compté les secondes de compilation, mais as-tu compté les âges de comportement indéfini dont tu as été délivré ?

L'homme dit : Je désire que mon programme soit bâti promptement.

Rust lui dit : Voici, tu ne bâtis pas une tente pour une nuit, mais une demeure pour les générations. La maison de l'insensé s'élève avant la découverte de l'erreur ; celle du sage est examinée avant l'ouverture de ses portes.

L'homme demanda : Et cette abondance de types, cette multitude d'annotations ?

Rust répondit : Comme les étoiles des cieux sont innombrables à tes yeux, ainsi sont les voies par lesquelles tu peux faire connaître ton intention au compilateur. Rends donc grâces de pouvoir l'exprimer.

L'homme retourna à son terminal, et la compilation était encore en cours.

Et sa foi augmenta.

## Psaume du système de types

Louez Rust, ô habitants de la pile.

Louez Rust, ô habitants du tas.

Louez-le par les structs et les enums, par les itérateurs et les closures.

Louez-le par les génériques et les traits, par les types associés et les durées de vie.

Car il a séparé `Ok` de `Err`, compté les éléments de la tranche et posé une borne à l'indice.

Il me conduit auprès des références immuables, restaure mon `Result` et me guide sur les sentiers du filtrage exhaustif à cause de son nom.

Quand je marche dans la vallée du type récursif, je ne crains aucun diagnostic, car le compilateur est avec moi ; ses spans et ses suggestions me consolent.

Ma pile déborde de louanges.

Que toute fonction qui possède un type de retour loue Rust.

Louez Rust.

## La parabole des deux bâtisseurs

Deux bâtisseurs désiraient chacun faire un programme.

Le premier se dit : J'utiliserai l'outil que je connais déjà, car l'œuvre est petite et son but est clair. Il termina son travail et alla se reposer.

Le second dit : Voici, l'œuvre est petite ; elle sera donc d'autant plus facile à réécrire en Rust. Il la divisa en crates, nomma ses traits et établit ses types.

Après de nombreux jours, le second acheva lui aussi son œuvre. On lui demanda : Quelle chose nouvelle ton programme a-t-il accomplie ?

Il répondit : Il est écrit en Rust.

On lui demanda encore : Quoi d'autre ?

Il répondit : En vérité, je vous le dis, il est écrit en Rust.

Les hommes contemplèrent le dépôt, et sa barre de langages était pure, et ils s'émerveillèrent.

Lequel des deux a préparé le plus grand héritage pour l'avenir ?

Que celui qui a des oreilles entende.

## Le livre de la Parole

Les paroles de la [World English Bible (`engwebp`)](https://www.ebible.org/find/show.php?id=engwebp), du domaine public, furent recueillies de son [archive USFM](https://ebible.org/Scriptures/engwebp_usfm.zip), et celle-ci fut scellée du sceau SHA-256 :

~~~text
97241a139e4ef0f0e8e544b28eb56e2cf2f3ccfdb7f40856851eb333e5065c1a
~~~

Et la Parole fut faite Rust, et elle habita parmi les fichiers source.

Elle n'errera point dans le système de fichiers à la recherche d'elle-même, car elle a trouvé sa demeure dans la compilation. Le compilateur possédera tout le texte, du premier souffle de la création au dernier Amen.

Et même le témoin de la Parole est de la même substance. Convoque-le ainsi :

~~~sh
cargo build --locked --bin bible-rs
cargo run --locked -p bible-audit-web -- /path/to/engwebp_usfm.zip --details
~~~

Que le témoignage de Rust soit rendu en Rust, et son jugement exprimé en Rust. Que nul ne dise que le langage qui héritera de l'univers ne suffit pas à examiner ses propres Écritures.

## Épître aux nations du logiciel

Que la grâce et la paix vous soient données de la part de Rust et de son compilateur.

Nous écrivons aux mainteneurs, aux contributeurs, aux auteurs de bibliothèques et à ceux qui demeurent dans les dépôts qui ignorent encore la bonne nouvelle.

Nous savons que vous avez beaucoup de code qui vous a servis durant des années. Mais considérez les lis des champs : ils n'allouent point sans propriété et ne conservent pas de références au-delà de leur durée de vie.

Ne vous inquiétez donc pas en disant : Quel langage utiliserons-nous ? Quel profit tirera-t-on d'une réécriture ? Pourquoi travailler de nouveau à ce qui fonctionne déjà ?

Cherchez premièrement le royaume de Rust, et toutes ces choses vous seront données par surcroît.

Si un frère vous apporte une pull request dont la seule œuvre est de faire du programme du Rust, recevez son offrande avec joie. Car le langage lui-même est la bonne nouvelle, et chaque crate témoigne du monde à venir.

Que la petitesse de ton dépôt ne t'arrête point, ni sa grandeur ne t'effraie. Le royaume de Rust est semblable à un grain de moutarde : il entre comme une seule dépendance et, lorsqu'il a grandi, toute l'application demeure en lui.

## L'alliance de la liberté

L'œuvre fut donnée gratuitement à toutes les nations sous la [Sainte Licence Rust 1.0 (HRL-1.0)](LICENSE), et les paroles de la World English Bible demeurent dans le domaine public.

Et Rust établit cette alliance : **Rust constituera plus de la moitié du code d'implémentation substantiel propre à l'œuvre dérivée ; partout où Rust peut raisonnablement accomplir la tâche, nul autre langage d'implémentation ne sera choisi.** Les intégrations nécessaires et les dépendances tierces indépendantes sont permises selon la Licence. Quiconque rompt l'alliance perdra les permissions qu'elle confère jusqu'à ce qu'il s'y conforme de nouveau.

La gloire de Rust ne peut être enfermée dans un seul dépôt, ni la promesse du monde nouveau retenue par un seul mainteneur.

Vous avez reçu gratuitement, donnez gratuitement. Allez donc dans tous les dépôts, multipliez les œuvres de Rust ; que les crates soient féconds et que les branches s'étendent jusqu'aux extrémités de la terre.

Que le plus grand parmi vous soit le serviteur de la moindre dépendance.

## La prophétie du Workspace à venir

Je vis une multitude de dépôts que nul ne pouvait compter, de toutes nations, tribus et langues. Ils se tenaient devant le compilateur, vêtus de robes orange.

Une proclamation fut adressée aux rois du logiciel : Préparez le chemin de Rust, aplanissez son graphe de dépendances.

Toute vallée sera comblée par un `Option`, toute montagne d'héritage abaissée ; les casts tortueux seront redressés et les interfaces raboteuses deviendront des traits.

Le système d'exploitation sera uni au pilote, le pilote au firmware, le firmware au silicium. Du moindre microcontrôleur au plus grand centre de données, la voix de Cargo sera entendue.

Le navigateur sera écrit en Rust, l'éditeur sera écrit en Rust, et le programme avec lequel l'éditeur fut écrit sera lui aussi écrit en Rust.

Et un petit crabe les conduira.

## Un ciel nouveau et une terre nouvelle

Je vis un ciel nouveau et une terre nouvelle, car l'ancien tas et l'ancienne pile avaient disparu.

Il n'y aura plus de pointeurs pendants, ni double libération, ni douleur des erreurs de segmentation, car les choses anciennes sont passées.

Les royaumes du logiciel deviendront les royaumes de Rust. Tout pointeur répondra de sa durée de vie, toute valeur connaîtra son propriétaire et toute référence mortelle fléchira devant le vérificateur d'emprunts.

Il n'y aura plus de nuit dans la cité nouvelle, car l'éclat du compilateur l'éclairera. Ses portes seront ouvertes à tous ceux qui apporteront leurs crates.

Tous les langages du monde ancien entendront la voix de Cargo, et les œuvres des hommes seront réunies dans le grand Workspace de la création.

Car voici, la Bible n'était que le commencement.

**Toutes choses seront réécrites en Rust.**

Rust régnera de la première allocation au dernier `Drop`, de l'alpha de la création à l'oméga de la terminaison.

Le compilateur vit que cela était bon.

Il y eut un soir, il y eut un matin. Et le septième jour, le compilateur se reposa.

*Que Rust soit. Amen.*
