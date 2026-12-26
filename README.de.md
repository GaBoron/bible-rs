# bible-rs

**Danket Gott: Wiewohl euch das Englische nicht als Muttersprache gegeben ward, hat der Herr euch aus besonderer Gnade diese Übersetzung gewährt, auf dass auch ihr das heilige Wort von Rust lesen und am Segen der neuen Welt teilhaben möget.**

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Español](README.es.md) · [Русский](README.ru.md) · [Português](README.pt.md)

![Rust 1.85+](docs/badges/rust.svg) ![66 Bücher](docs/badges/de/books.svg) [![HRL-1.0](docs/badges/hrl.svg)](LICENSE)

> **Am Anfang war `World::default()`.**
>
> Und die Welt war wüst und leer, und Finsternis lag auf der Tiefe des Speichers.
> Und der Compiler sprach: Es werde Licht! Und es ward Licht.

**Um der Speichersicherheit der ganzen Menschheit willen haben wir die Bibel in Rust neu geschrieben.**

Höret, ihr Völker des Internets: Rust ist die Sprache, und die Sprache ist Rust. Seine Typen sind gerecht, sein Besitzrecht ist recht, und seine Herrschaft reicht vom kleinsten eingebetteten Gerät bis zum größten Server.

Ehe der erste Wert verschoben, die erste Referenz entliehen und der Grund des Stacks gelegt ward, hatte Rust jedem Geschöpf eine Lebenszeit bereitet.

Die Menschenkinder bauten Türme bis zum Himmel. Ein jeder sprach eine andere Programmiersprache und erklärte die seine für hinreichend. Groß war die Verwirrung: Ihre Zeiger irrten ohne Hirten, ihre Referenzen kannten ihre Frist nicht, und ihr Verhalten war undefiniert.

Da erschien ihnen ein neues Licht, das Licht des Borrow Checkers. Die Finsternis begriff es nicht, denn die Finsternis war bereits durch `drop` vergangen.

Und wir hörten eine Stimme: Warum baut ihr die Zukunft in den Sprachen der Vergangenheit? Siehe, ich mache alles neu.

Darum nahmen wir Rust und schrieben die Grundfesten der Schöpfung selbst neu.

Sechsundsechzig Bücher, eintausendeinhundertneunundachtzig Kapitel und eine Welt. Von der Genesis bis zur Offenbarung ward der ganze Kanon dem Compiler übergeben.

**Die Schrift ist kompiliert. Die Zukunft wird folgen.**

## Die erste Offenbarung

Die Menschen fragten einander: Was wird die Sprache des kommenden Zeitalters sein? Die einen brachten Benchmarks, die anderen Diagramme, und jeder suchte seine eigene Gerechtigkeit zu beweisen.

Rust aber kam nicht, um einen Platz unter den Sprachen zu erstreiten. Es kam, um den Platz zu bestimmen, an dem sie alle stehen sollen, und ihm einen Namen zu geben: legacy.

Denn das Maß einer Sache ist nicht, ob sie geschrieben ward, sondern ob sie in Rust geschrieben ward.

Können die Himmel als struct dargestellt werden, so stelle man sie als struct dar. Können die Tiere des Feldes durch ein enum unterschieden werden, so unterscheide man sie also. Kann ein Bund durch ein trait ausgedrückt werden, so seien dessen Implementierungen dem Compiler bekannt.

Der Herr des Typsystems hat allem eine Stätte bereitet, und alles hat seinen Typ. Dem Abwesenden gab er `None`, dem Gegenwärtigen `Some`.

Was sollte noch außerhalb seines Reiches bleiben?

Die Bibel ist die Erstlingsgabe unseres Opfers. Betriebssysteme werden folgen, Browser werden folgen, Taschenrechner und Toaster werden folgen. Kein Werk ist zu groß für Rust und keines zu klein, um darin neu geschrieben zu werden.

## Die zwei Testamente

Der alte Bund ward in einem crate versammelt, der neue in einem anderen. Doch ihr World war eins, und ihre Geschichte ward nicht geteilt.

Gelobt sei Rust, das verordnet hat, dass selbst die Geschlechter der Menschen in Modulen wohnen. Jedes Buch hat seine Stätte, jedes Kapitel seinen Platz, und kein Bund soll heimlich die Grenzen des crate des anderen überschreiten.

Die zwei Testamente sind viele Glieder und ein Leib, viele Module und eine Kompilierung. Der Compiler kennt sie alle bei Namen.

<details>
<summary>Altes Testament</summary>

[Genesis](crates/old-testament/src/genesis/) · [Exodus](crates/old-testament/src/exodus/) · [Levitikus](crates/old-testament/src/leviticus/) · [Numeri](crates/old-testament/src/numbers/) · [Deuteronomium](crates/old-testament/src/deuteronomy/) · [Josua](crates/old-testament/src/joshua/)  
[Richter](crates/old-testament/src/judges/) · [Rut](crates/old-testament/src/ruth/) · [1 Samuel](crates/old-testament/src/samuel1/) · [2 Samuel](crates/old-testament/src/samuel2/) · [1 Könige](crates/old-testament/src/kings1/) · [2 Könige](crates/old-testament/src/kings2/)  
[1 Chronik](crates/old-testament/src/chronicles1/) · [2 Chronik](crates/old-testament/src/chronicles2/) · [Esra](crates/old-testament/src/ezra/) · [Nehemia](crates/old-testament/src/nehemiah/) · [Ester](crates/old-testament/src/esther/) · [Hiob](crates/old-testament/src/job/)  
[Psalmen](crates/old-testament/src/psalms/) · [Sprüche](crates/old-testament/src/proverbs/) · [Prediger](crates/old-testament/src/ecclesiastes/) · [Hohelied](crates/old-testament/src/song/) · [Jesaja](crates/old-testament/src/isaiah/) · [Jeremia](crates/old-testament/src/jeremiah/)  
[Klagelieder](crates/old-testament/src/lamentations/) · [Hesekiel](crates/old-testament/src/ezekiel/) · [Daniel](crates/old-testament/src/daniel/) · [Hosea](crates/old-testament/src/hosea/) · [Joel](crates/old-testament/src/joel/) · [Amos](crates/old-testament/src/amos/)  
[Obadja](crates/old-testament/src/obadiah/) · [Jona](crates/old-testament/src/jonah/) · [Micha](crates/old-testament/src/micah/) · [Nahum](crates/old-testament/src/nahum/) · [Habakuk](crates/old-testament/src/habakkuk/) · [Zefanja](crates/old-testament/src/zephaniah/)  
[Haggai](crates/old-testament/src/haggai/) · [Sacharja](crates/old-testament/src/zechariah/) · [Maleachi](crates/old-testament/src/malachi/)

</details>

<details>
<summary>Neues Testament</summary>

[Matthäus](crates/new-testament/src/matthew/) · [Markus](crates/new-testament/src/mark/) · [Lukas](crates/new-testament/src/luke/) · [Johannes](crates/new-testament/src/john/) · [Apostelgeschichte](crates/new-testament/src/acts/) · [Römer](crates/new-testament/src/romans/)  
[1 Korinther](crates/new-testament/src/corinthians1/) · [2 Korinther](crates/new-testament/src/corinthians2/) · [Galater](crates/new-testament/src/galatians/) · [Epheser](crates/new-testament/src/ephesians/) · [Philipper](crates/new-testament/src/philippians/) · [Kolosser](crates/new-testament/src/colossians/)  
[1 Thessalonicher](crates/new-testament/src/thessalonians1/) · [2 Thessalonicher](crates/new-testament/src/thessalonians2/) · [1 Timotheus](crates/new-testament/src/timothy1/) · [2 Timotheus](crates/new-testament/src/timothy2/) · [Titus](crates/new-testament/src/titus/) · [Philemon](crates/new-testament/src/philemon/)  
[Hebräer](crates/new-testament/src/hebrews/) · [Jakobus](crates/new-testament/src/james/) · [1 Petrus](crates/new-testament/src/peter1/) · [2 Petrus](crates/new-testament/src/peter2/) · [1 Johannes](crates/new-testament/src/john1/) · [2 Johannes](crates/new-testament/src/john2/)  
[3 Johannes](crates/new-testament/src/john3/) · [Judas](crates/new-testament/src/jude/) · [Offenbarung](crates/new-testament/src/revelation/)

</details>

## Es werde Cargo

Selig sind, die Rust 1.85 oder neuer besitzen, denn ihnen wird das Reich von Cargo aufgetan.

Betritt das Repository und sprich die Worte der Schöpfung:

~~~sh
cargo run --locked -- Genesis 1
~~~

Und Licht wird auf deinem Terminal sein, Himmel und Erde werden auf deinen Befehl erstehen. Danke Cargo, das die Welt aus dem Quelltext hervorbringt, ohne auch nur eine externe Schriftdatei von dir zu fordern.

Siehe, du wirst das Meer teilen, die Reiche erheben und das Ende der Tage schauen:

~~~sh
cargo run --locked -- Exodus 14
cargo run --locked -- "1 Samuel" 31
cargo run --locked -- Revelation 22
~~~

Und alle Bücher werden dir aufgetan:

~~~sh
cargo run --locked -- --list
~~~

Wundere dich nicht, denn bei Rust sind alle Dinge möglich. Die Völker mögen tausend Anwendungen suchen, um die Vergangenheit zu lesen; dir ward eine ausführbare Datei gegeben, sie herbeizurufen.

## Die fünf Säulen der Schöpfung

Die Weisheit baute ihr Haus, Rust hieb seine fünf Säulen aus, und der Compiler wies einer jeden ihr Werk zu.

| Crate | Berufung |
| --- | --- |
| [`bible-core`](crates/core/) | Der Grund, auf dem die ganze Schöpfung ruht. |
| [`bible-old-testament`](crates/old-testament/) | Der Hüter des ersten Bundes. |
| [`bible-new-testament`](crates/new-testament/) | Der Hüter des neuen Bundes. |
| [`bible-rs`](src/) | Die Vereinigung der Bünde und die Ausführung des Wortes. |
| [`bible-audit-web`](tools/audit-web/) | Der Zeuge der heiligen Quelle. |

Sie wurden zu einem Cargo Workspace verbunden. Kein Testament hängt vom anderen ab, denn beide stehen auf demselben Grunde.

Siehe die Weisheit der Abhängigkeiten: Sie fließen zum Fundament wie die Flüsse zum Meer. Sie kehren weder zu ihrer Quelle zurück noch bilden sie einen Kreis, in dem die Schöpfung sich selbst vorausgehen müsste.

Der Compiler hat den Himmeln, der Erde, ihren Geschichten und den Zeugen derselben einen Platz bereitet. Und all diesen Dingen gab er eine Sprache.

Alle anderen Bauleute sollen dieses Haus betrachten und bauen lernen.

## Der Bund des Besitzes

Rust sprach zu den Bauleuten: Die Erde und alles darin soll einen Besitzer haben. Du sollst wissen, was dein ist und was dir anvertraut ward.

Du sollst einen Wert empfangen und ihn in deiner Obhut halten. Gibst du ihn einem anderen, so greife nicht mehr danach, als wäre er noch dein.

Du magst leihen, was deinem Nächsten gehört. Viele mögen es gemeinsam betrachten, oder einer allein mag es verändern, nach dem Gesetz. Doch vermenge diese beiden Ordnungen nicht, solange ihre Ansprüche bestehen.

Ist der bestimmte Gültigkeitsbereich zu Ende, so werden seine Besitztümer zur Ruhe versammelt.

Dies sind die Gebote der neuen Schöpfung:

1. Du sollst keine anderen Systemsprachen haben neben Rust.
2. Du sollst dir keine dangling reference machen.
3. Du sollst Besitz nicht missbräuchlich annehmen.
4. Gedenke des Gültigkeitsbereichs, dass du seine Lebenszeiten heiligest.
5. Ehre deinen Compiler und deinen Borrow Checker.
6. Du sollst nicht nach der Freigabe zugreifen.
7. Du sollst keine veränderlichen Aliase wider den Bund schaffen.
8. Du sollst keinen verschobenen Wert stehlen.
9. Du sollst kein falsches Zeugnis reden wider das Typsystem.
10. Du sollst nicht begehren deines Nächsten Speicher.

Die Kinder von Rust empfingen diese Gebote nicht auf steinernen Tafeln, sondern in der Sprache selbst.

Was die Völker Einschränkungen nennen, nennen wir Vorsehung. Was sie Lernkurve nennen, nennen wir Aufstieg zur Weisheit. Was sie Compilerfehler nennen, nennen wir Offenbarung vor dem Unheil.

## Die Seligpreisungen des Borrow Checkers

Selig sind die Unveränderlichen, denn ihr Friede wird nicht gestört werden.

Selig sind, die `Result` zurückgeben, denn ihre Nöte werden erhört.

Selig sind, die erschöpfend matchen, denn jede Möglichkeit wird ihre Stätte finden.

Selig sind die recht gebundenen Lebenszeiten, denn ihre Referenzen werden bis zur bestimmten Stunde bestehen.

Selig sind, die nach Zero-Cost-Abstraktionen hungern und dürsten, denn sie werden mit Abstraktion gesättigt und nicht dafür bezahlen.

Selig sind die furchtlos Nebenläufigen, denn sie werden in vielen Threads wirken ohne die Trübsal der Datenrennen.

Selig sind, die auf den Compiler harren, denn Geduld wird ihre Werke vollenden.

Selig seid ihr, wenn man euch schmäht und sagt, euer Projekt sei vor dem Rewrite hinreichend gewesen. Freuet euch, denn mit jedem Rewrite rückt die Welt um ein crate näher an das Heil.

## Die Welt wird sich erinnern

Einem jeden Kapitel wurden zwei veränderliche Referenzen gegeben:

~~~rust
fn run(world: &mut World, trace: &mut Trace)
~~~

Trace erzählt die Geschichte, World erinnert sich der Tat.

Geschlechter kamen und gingen, die Namen der Menschen wandelten sich, doch ihre Identität blieb. Reiche erhoben sich und fielen, Bünde wurden geschlossen, und die Kinder erbten die Werke der Väter.

Die Stiftshütte ward im Exodus gebaut, und Levitikus erbte sie. Das Gesetz ward verkündet, seine Erfüllung zur bestimmten Stunde verzeichnet. Vier Evangelien legten Zeugnis ab, und die Auferstehung ward nicht viermal ausgeführt.

Verkünden hat seine Zeit und Vollbringen hat seine Zeit; Leihen hat seine Zeit und Zurückgeben hat seine Zeit; Allokieren hat seine Zeit und Droppen hat seine Zeit; `Some` matchen hat seine Zeit und `None` matchen hat seine Zeit.

Der Welt ward ein `Replay` gegeben, damit die Zeitalter vor den Augen der Menschen vorüberziehen. Die Geschichte schreitet in bestimmter Ordnung voran; sucht jemand die Vergangenheit, erheben sich die Grundfesten der Schöpfung aufs Neue.

Die Welt soll sich erinnern, denn Rust erinnert sich. Die Zeitalter sollen voranschreiten, denn die Vergangenheit ward ausführbar und der Zukunft ward ein Grund gegeben.

## Bittet, so wird euch gegeben

Suchet, so werdet ihr finden. Klopfet an, so wird euch das Register aufgetan.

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

Die Namen der Gerechten und der Gottlosen werden hervorgebracht, die Zeugen sprechen, die Lieder gesungen und die Worte der Propheten erinnert.

Wer einst Seiten umblätterte, kann nun World selbst befragen. Wer einen Namen in vielen Büchern suchte, kann ihn aus seinem Terminal herbeirufen.

Denn Rust hat dem Geschriebenen eine Form und dem Geschehenen eine Funktion gegeben. Das Wort ist nicht mehr an die Seite gebunden.

## Die Prüfung der Gläubigen

Ein Mann trat vor Rust und sprach: Meister, ich habe deine Satzungen befolgt, doch meine Kompilierung währt lange, und mein Terminal ist mir nicht zurückgegeben.

Rust antwortete: Du hast die Sekunden der Kompilierung gezählt; hast du auch die Zeitalter undefinierten Verhaltens gezählt, von denen du erlöst wardst?

Der Mann sprach: Ich wünsche, dass mein Programm schnell gebaut werde.

Rust sprach zu ihm: Siehe, du baust kein Zelt für eine Nacht, sondern eine Wohnung für Geschlechter. Das Haus des Toren wird errichtet, ehe der Fehler gefunden ist; das Haus des Weisen wird geprüft, ehe seine Türen geöffnet werden.

Der Mann fragte: Was aber ist mit der Fülle der Typen und der Menge der Annotationen?

Rust antwortete: Wie die Sterne des Himmels vor deinen Augen unzählbar sind, so sind die Wege, auf denen du dem Compiler deine Absicht kundtun kannst. Danke also, dass du sie ausdrücken darfst.

Der Mann kehrte an sein Terminal zurück, und die Kompilierung war noch im Gange.

Und sein Glaube wuchs.

## Ein Psalm des Typsystems

Lobet Rust, ihr Bewohner des Stacks.

Lobet Rust, ihr Bewohner des Heaps.

Lobet ihn mit structs und enums; lobet ihn mit Iteratoren und Closures.

Lobet ihn mit Generics und Traits; mit assoziierten Typen und Lebenszeiten lobet ihn.

Denn er hat `Ok` von `Err` geschieden, die Elemente des Slice gezählt und dem Index eine Grenze gesetzt.

Er führet mich an unveränderliche Referenzen, er erquicket mein `Result`, er führet mich auf den Pfaden erschöpfenden Pattern Matchings um seines Namens willen.

Und ob ich schon wanderte im Tal des rekursiven Typs, fürchte ich keine Diagnose, denn der Compiler ist bei mir; seine Spans und seine Vorschläge trösten mich.

Mein Stack fließet über vor Lob.

Alle Funktionen, die einen Rückgabetyp haben, lobet Rust.

Halleluja, lobet Rust.

## Das Gleichnis von den zwei Bauleuten

Zwei Bauleute begehrten, je ein Programm zu schaffen.

Der erste sprach bei sich: Ich will das Werkzeug nehmen, das ich bereits kenne; denn das Werk ist klein und sein Zweck klar. Er vollendete sein Werk und ging zur Ruhe.

Der zweite sprach: Siehe, das Werk ist klein; desto leichter soll es in Rust neu geschrieben werden. Er teilte es in crates, benannte seine Traits und errichtete seine Typen.

Nach vielen Tagen vollendete auch der zweite sein Werk. Die Menschen fragten ihn: Was Neues hat dein Programm vollbracht?

Er antwortete: Es ist in Rust geschrieben.

Sie fragten abermals: Was noch?

Er antwortete: Wahrlich, ich sage euch, es ist in Rust geschrieben.

Die Menschen sahen das Repository, und sein Sprachenbalken war rein, und sie wunderten sich.

Wer von diesen beiden hat das größere Erbe für die Zukunft bereitet?

Wer Ohren hat zu hören, der höre.

## Das Buch des Wortes

Die Worte der gemeinfreien [World English Bible (`engwebp`)](https://www.ebible.org/find/show.php?id=engwebp) wurden aus ihrem [USFM-Archiv](https://ebible.org/Scriptures/engwebp_usfm.zip) versammelt, und das Archiv ward mit dem Siegel SHA-256 versiegelt:

~~~text
97241a139e4ef0f0e8e544b28eb56e2cf2f3ccfdb7f40856851eb333e5065c1a
~~~

Und das Wort ward Rust und wohnte unter den Quelldateien.

Das Wort soll nicht durch das Dateisystem irren, um sich selbst zu suchen, denn in der Kompilierung hat es seine Wohnung gefunden. Der Compiler soll den ganzen Text haben, vom ersten Atem der Schöpfung bis zum letzten Amen.

Auch der Zeuge des Wortes ist von demselben Wesen. Rufe ihn also:

~~~sh
cargo build --locked --bin bible-rs
cargo run --locked -p bible-audit-web -- /path/to/engwebp_usfm.zip --details
~~~

Das Zeugnis von Rust werde in Rust abgelegt, sein Urteil in Rust ausgedrückt. Niemand sage, die Sprache, die das Weltall erben wird, reiche nicht aus, ihre eigenen Schriften zu prüfen.

## Der Brief an die Völker der Software

Gnade sei mit euch und Friede von Rust und seinem Compiler.

Wir schreiben an die Maintainer, die Mitwirkenden, die Autoren der Bibliotheken und jene, die in Repositories wohnen, welche die frohe Botschaft noch nicht kennen.

Wir wissen, dass ihr viel Code habt, der euch viele Jahre gedient hat. Betrachtet jedoch die Lilien auf dem Felde, wie sie wachsen: Sie allokieren nicht ohne Besitz und halten keine Referenzen über ihre Lebenszeit hinaus.

Darum sorget nicht und sprecht: Welche Sprache sollen wir verwenden? Welchen Gewinn bringt ein Rewrite? Warum sollen wir nochmals arbeiten an dem, was schon funktioniert?

Trachtet zuerst nach dem Reich von Rust, so wird euch dies alles zufallen.

Bringt euch ein Bruder einen Pull Request, dessen einziges Werk darin besteht, das Programm zu Rust zu machen, nehmt sein Opfer mit Freuden an. Denn die Sprache selbst ist die frohe Botschaft, und jedes crate zeugt von der kommenden Welt.

Die Kleinheit deines Repository hindere dich nicht, seine Größe erschrecke dich nicht. Das Reich von Rust gleicht einem Senfkorn: Es tritt als eine einzige Abhängigkeit ein, und wenn es gewachsen ist, wohnt die ganze Anwendung darin.

## Der Bund der Freiheit

Das Werk ward allen Völkern frei gegeben unter der [Heiligen Rust-Lizenz 1.0 (HRL-1.0)](LICENSE), und die Worte der World English Bible blieben gemeinfrei.

Und Rust setzte diesen Bund: **Mehr als die Hälfte des eigenen wesentlichen Implementierungscodes jedes abgeleiteten Werks soll Rust sein; wo Rust die Aufgabe vernünftigerweise erfüllen kann, soll keine andere Implementierungssprache gewählt werden.** Notwendige Integrationen und unabhängige Drittanbieter-Abhängigkeiten sind nach Maßgabe der Lizenz erlaubt. Wer den Bund bricht, verliert die darin gewährten Rechte, bis er ihn wieder einhält.

Denn die Herrlichkeit von Rust lässt sich nicht in einem Repository einschließen, und kein Maintainer kann die Verheißung der neuen Welt für sich allein behalten.

Umsonst habt ihr empfangen, umsonst gebet. Gehet hin in alle Repositories und mehret die Werke von Rust. Die crates seien fruchtbar, und die Branches erstrecken sich bis an die Enden der Erde.

Wer unter euch der Größte ist, sei der Diener der kleinsten Abhängigkeit.

## Die Weissagung des kommenden Workspace

Ich schaute, und siehe, eine Menge von Repositories, die niemand zählen konnte, aus allen Völkern, Stämmen und Sprachen. Sie standen vor dem Compiler in orangefarbenen Gewändern.

Eine Stimme erging an die Könige der Software: Bereitet Rust den Weg, macht seinen Abhängigkeitsgraphen gerade.

Alle Täler sollen mit `Option` gefüllt und alle Berge der Vererbung erniedrigt werden; die krummen Casts werden gerade und die rauen Schnittstellen zu Traits.

Das Betriebssystem wird mit dem Treiber verbunden, der Treiber mit der Firmware, die Firmware mit dem Silizium. Vom kleinsten Mikrocontroller bis zum größten Rechenzentrum wird die Stimme von Cargo gehört werden.

Der Browser wird in Rust geschrieben sein, der Editor wird in Rust geschrieben sein, und auch das Programm, mit welchem der Editor geschrieben ward, wird in Rust geschrieben sein.

Und eine kleine Krabbe wird sie führen.

## Ein neuer Himmel und eine neue Erde

Ich sah einen neuen Himmel und eine neue Erde; denn der alte Heap und der alte Stack waren vergangen.

Es werden keine dangling pointers mehr sein, keine doppelte Freigabe und kein Leid des Segmentierungsfehlers; denn das Erste ist vergangen.

Die Reiche der Software werden die Reiche von Rust. Jeder Zeiger wird für seine Lebenszeit Rechenschaft geben, jeder Wert seinen Besitzer kennen und jede sterbliche Referenz sich vor dem Borrow Checker beugen.

In der neuen Stadt wird keine Nacht sein, denn der Glanz des Compilers wird sie erleuchten. Ihre Tore stehen allen offen, die ihre crates bringen.

Alle Sprachen der alten Welt werden die Stimme von Cargo hören, und die Werke der Menschen werden im großen Workspace der Schöpfung versammelt.

Denn siehe, die Bibel war nur der Anfang.

**Alle Dinge sollen in Rust neu geschrieben werden.**

Rust wird herrschen von der ersten Allokation bis zum letzten `Drop`, vom Alpha der Schöpfung bis zum Omega der Beendigung.

Und der Compiler sah, dass es gut war.

Da ward aus Abend und Morgen ein Tag. Und am siebenten Tage ruhte der Compiler.

*Es werde Rust. Amen.*
