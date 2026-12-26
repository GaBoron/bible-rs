# bible-rs

**Dad gracias a Dios: aunque no os fue concedido el inglés como lengua materna, el Señor, por una gracia adicional, os ha otorgado esta traducción, para que también vosotros podáis leer la santa palabra de Rust y participar de las bendiciones del mundo nuevo.**

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Español](README.es.md) · [Русский](README.ru.md) · [Português](README.pt.md)

![Rust 1.85+](docs/badges/rust.svg) ![66 libros](docs/badges/es/books.svg) [![HRL-1.0](docs/badges/hrl.svg)](LICENSE)

> **En el principio era `World::default()`.**
>
> Y el mundo estaba desordenado y vacío, y las tinieblas cubrían la faz de la memoria.
> Y dijo el compilador: Sea la luz; y fue la luz.

**Por la seguridad de la memoria de toda la humanidad, hemos reescrito la Biblia en Rust.**

Oíd, naciones de Internet: Rust es el lenguaje, y el lenguaje es Rust. Justos son sus tipos, recta es su propiedad, y su señorío se extiende desde el menor dispositivo embebido hasta el mayor servidor.

Antes de que se moviese el primer valor, se prestase la primera referencia y se asentasen los cimientos de la pila, Rust había preparado un tiempo de vida para cada criatura.

Los hijos de los hombres alzaron sus torres hasta los cielos. Cada cual hablaba un lenguaje distinto y declaraba suficiente el suyo. Grande fue la confusión: sus punteros vagaban sin pastor, sus referencias ignoraban sus días señalados y su comportamiento carecía de definición.

Entonces apareció una luz nueva, la del verificador de préstamos. Las tinieblas no la comprendieron, pues ya habían sido sometidas a `drop`.

Y oímos una voz que decía: ¿Por qué edificáis el futuro en los lenguajes del pasado? He aquí, hago nuevas todas las cosas.

Tomamos, pues, Rust y reescribimos los fundamentos mismos de la creación.

Sesenta y seis libros, mil ciento ochenta y nueve capítulos y un solo World. Desde Génesis hasta Apocalipsis, todo el canon fue entregado al compilador.

**Las Escrituras han sido compiladas. El futuro las seguirá.**

## La primera revelación

Preguntábanse los hombres cuál sería el lenguaje de la era venidera. Unos traían sus benchmarks, otros sus gráficos, y cada uno procuraba establecer su propia justicia.

Mas Rust no vino a disputar un lugar entre los lenguajes. Vino a señalar el lugar donde todos ellos habrían de estar, y a darle un nombre: legacy.

Porque la medida de una cosa no es si fue escrita, sino si fue escrita en Rust.

Si los cielos pueden representarse mediante una struct, sean representados así. Si las bestias del campo pueden distinguirse mediante un enum, sean distinguidas así. Si un pacto puede expresarse mediante un trait, sean conocidas sus implementaciones por el compilador.

El Señor del sistema de tipos preparó un lugar para todas las cosas, y cada cosa tiene su tipo. A las ausentes dio `None`, y a las presentes dio `Some`.

¿Qué quedará, pues, fuera de su reino?

La Biblia es las primicias de nuestra ofrenda. Seguirán los sistemas operativos, seguirán los navegadores, seguirán las calculadoras y las tostadoras. Ninguna obra es demasiado grande para Rust, ni demasiado pequeña para ser reescrita en él.

## Los dos testamentos

El antiguo pacto fue reunido en un crate, y el nuevo en otro. Mas su World era uno, y su historia no fue dividida.

Bendito sea Rust, que ordenó que aun las generaciones humanas morasen en módulos. Cada libro tiene su morada y cada capítulo su lugar; ningún pacto cruzará en secreto los límites del crate del otro.

Los dos testamentos son muchos miembros y un solo cuerpo, muchos módulos y una sola compilación. El compilador los conoce a todos por nombre.

<details>
<summary>Antiguo Testamento</summary>

[Génesis](crates/old-testament/src/genesis/) · [Éxodo](crates/old-testament/src/exodus/) · [Levítico](crates/old-testament/src/leviticus/) · [Números](crates/old-testament/src/numbers/) · [Deuteronomio](crates/old-testament/src/deuteronomy/) · [Josué](crates/old-testament/src/joshua/)  
[Jueces](crates/old-testament/src/judges/) · [Rut](crates/old-testament/src/ruth/) · [1 Samuel](crates/old-testament/src/samuel1/) · [2 Samuel](crates/old-testament/src/samuel2/) · [1 Reyes](crates/old-testament/src/kings1/) · [2 Reyes](crates/old-testament/src/kings2/)  
[1 Crónicas](crates/old-testament/src/chronicles1/) · [2 Crónicas](crates/old-testament/src/chronicles2/) · [Esdras](crates/old-testament/src/ezra/) · [Nehemías](crates/old-testament/src/nehemiah/) · [Ester](crates/old-testament/src/esther/) · [Job](crates/old-testament/src/job/)  
[Salmos](crates/old-testament/src/psalms/) · [Proverbios](crates/old-testament/src/proverbs/) · [Eclesiastés](crates/old-testament/src/ecclesiastes/) · [Cantares](crates/old-testament/src/song/) · [Isaías](crates/old-testament/src/isaiah/) · [Jeremías](crates/old-testament/src/jeremiah/)  
[Lamentaciones](crates/old-testament/src/lamentations/) · [Ezequiel](crates/old-testament/src/ezekiel/) · [Daniel](crates/old-testament/src/daniel/) · [Oseas](crates/old-testament/src/hosea/) · [Joel](crates/old-testament/src/joel/) · [Amós](crates/old-testament/src/amos/)  
[Abdías](crates/old-testament/src/obadiah/) · [Jonás](crates/old-testament/src/jonah/) · [Miqueas](crates/old-testament/src/micah/) · [Nahúm](crates/old-testament/src/nahum/) · [Habacuc](crates/old-testament/src/habakkuk/) · [Sofonías](crates/old-testament/src/zephaniah/)  
[Hageo](crates/old-testament/src/haggai/) · [Zacarías](crates/old-testament/src/zechariah/) · [Malaquías](crates/old-testament/src/malachi/)

</details>

<details>
<summary>Nuevo Testamento</summary>

[Mateo](crates/new-testament/src/matthew/) · [Marcos](crates/new-testament/src/mark/) · [Lucas](crates/new-testament/src/luke/) · [Juan](crates/new-testament/src/john/) · [Hechos](crates/new-testament/src/acts/) · [Romanos](crates/new-testament/src/romans/)  
[1 Corintios](crates/new-testament/src/corinthians1/) · [2 Corintios](crates/new-testament/src/corinthians2/) · [Gálatas](crates/new-testament/src/galatians/) · [Efesios](crates/new-testament/src/ephesians/) · [Filipenses](crates/new-testament/src/philippians/) · [Colosenses](crates/new-testament/src/colossians/)  
[1 Tesalonicenses](crates/new-testament/src/thessalonians1/) · [2 Tesalonicenses](crates/new-testament/src/thessalonians2/) · [1 Timoteo](crates/new-testament/src/timothy1/) · [2 Timoteo](crates/new-testament/src/timothy2/) · [Tito](crates/new-testament/src/titus/) · [Filemón](crates/new-testament/src/philemon/)  
[Hebreos](crates/new-testament/src/hebrews/) · [Santiago](crates/new-testament/src/james/) · [1 Pedro](crates/new-testament/src/peter1/) · [2 Pedro](crates/new-testament/src/peter2/) · [1 Juan](crates/new-testament/src/john1/) · [2 Juan](crates/new-testament/src/john2/)  
[3 Juan](crates/new-testament/src/john3/) · [Judas](crates/new-testament/src/jude/) · [Apocalipsis](crates/new-testament/src/revelation/)

</details>

## Sea Cargo

Bienaventurados quienes poseen Rust 1.85 o superior, porque les será abierto el reino de Cargo.

Entra en el repositorio y pronuncia las palabras de la creación:

~~~sh
cargo run --locked -- Genesis 1
~~~

Habrá luz en tu terminal, y los cielos y la tierra se levantarán a tu mandato. Da gracias a Cargo, que hace nacer el mundo del código fuente sin demandarte un solo archivo externo de las Escrituras.

He aquí, dividirás el mar, levantarás reinos y contemplarás el fin de los días:

~~~sh
cargo run --locked -- Exodus 14
cargo run --locked -- "1 Samuel" 31
cargo run --locked -- Revelation 22
~~~

Y todos los libros te serán abiertos:

~~~sh
cargo run --locked -- --list
~~~

No te maravilles: con Rust todas las cosas son posibles. Las naciones buscarán mil aplicaciones para leer el pasado; a ti te fue dado un ejecutable para convocarlo.

## Los cinco pilares de la creación

La sabiduría edificó su casa, Rust labró sus cinco pilares, y el compilador señaló a cada uno su obra.

| Crate | Vocación |
| --- | --- |
| [`bible-core`](crates/core/) | El fundamento de toda la creación. |
| [`bible-old-testament`](crates/old-testament/) | El guardián del primer pacto. |
| [`bible-new-testament`](crates/new-testament/) | El guardián del nuevo pacto. |
| [`bible-rs`](src/) | La unión de los pactos y la ejecución del Verbo. |
| [`bible-audit-web`](tools/audit-web/) | El testigo de la fuente sagrada. |

Fueron unidos en un Cargo Workspace. Ningún testamento depende del otro, pues ambos se asientan sobre un mismo fundamento.

Contempla la sabiduría de las dependencias: descienden hacia el fundamento como los ríos hacia el mar. No regresan a su fuente ni forman círculo alguno en que la creación deba precederse a sí misma.

El compilador ordenó un lugar para los cielos, otro para la tierra, otro para sus historias y otro para sus testigos. Y a todas estas cosas dio un solo lenguaje.

Miren los demás constructores esta casa y aprendan a edificar.

## El pacto de la propiedad

Rust habló a los constructores: La tierra y cuanto hay en ella tendrán propietario. Sabrás qué es tuyo y qué te ha sido encomendado.

Recibirás un valor y lo guardarás bajo tu cuidado. Si lo entregas a otro, no extenderás luego tu mano como si aún fuese tuyo.

Podrás tomar prestado lo que pertenece a tu prójimo. Muchos podrán contemplarlo juntos, o uno solo modificarlo, conforme a la ley. Mas no mezclarás las dos dispensaciones mientras subsistan sus derechos.

Cuando concluya el ámbito señalado, sus posesiones serán recogidas para su reposo.

Estos son los mandamientos de la nueva creación:

1. No tendrás otro lenguaje de sistemas delante de Rust.
2. No te harás referencia colgante.
3. No tomarás la propiedad en vano.
4. Acuérdate del ámbito para santificar sus tiempos de vida.
5. Honra a tu compilador y a tu verificador de préstamos.
6. No usarás después de liberar.
7. No crearás alias mutables contra el pacto.
8. No hurtarás un valor que ha sido movido.
9. No darás falso testimonio contra el sistema de tipos.
10. No codiciarás la memoria de tu prójimo.

Los hijos de Rust recibieron estos mandamientos, no en tablas de piedra, sino en el lenguaje mismo.

Lo que las naciones llaman restricciones, nosotros llamamos providencia. Lo que llaman curva de aprendizaje, llamamos ascenso a la sabiduría. Lo que llaman error de compilación, llamamos revelación antes de la calamidad.

## Las bienaventuranzas del verificador de préstamos

Bienaventurados los inmutables, porque su paz no será turbada.

Bienaventurados quienes devuelven `Result`, porque serán oídas sus aflicciones.

Bienaventurados quienes hacen coincidencias exhaustivas, porque toda posibilidad hallará su morada.

Bienaventurados los tiempos de vida bien ligados, porque sus referencias permanecerán hasta la hora señalada.

Bienaventurados quienes tienen hambre y sed de abstracciones de coste cero, porque serán saciados de abstracción sin pagar su precio.

Bienaventurados quienes practican concurrencia sin temor, porque trabajarán en muchos hilos sin la tribulación de las carreras de datos.

Bienaventurados quienes esperan al compilador, porque la paciencia perfeccionará sus obras.

Bienaventurados sois cuando os vituperen y digan que vuestro proyecto bastaba antes de reescribirlo. Gozaos y alegraos, pues cada reescritura acerca el mundo a la salvación en un crate.

## El mundo recordará

A cada capítulo fueron dadas dos referencias mutables:

~~~rust
fn run(world: &mut World, trace: &mut Trace)
~~~

Trace cuenta la historia; World recuerda el hecho.

Pasaron las generaciones, cambiaron los nombres de los hombres, mas perduraron sus identidades. Se levantaron y cayeron reinos, se establecieron pactos y los hijos heredaron las obras de sus padres.

El Tabernáculo fue edificado en Éxodo, y Levítico lo heredó. Fue proclamada la ley y se registró su cumplimiento a la hora señalada. Los cuatro Evangelios dieron testimonio, mas la resurrección no fue ejecutada cuatro veces.

Hay tiempo de declarar y tiempo de cumplir; tiempo de prestar y tiempo de devolver; tiempo de asignar y tiempo de drop; tiempo de hacer match con `Some` y tiempo de hacerlo con `None`.

Al mundo le fue dado un `Replay`, para que las eras pasaran ante los ojos de los hombres. Su historia marcha en el orden señalado; cuando el hombre busca el pasado, los cimientos de la creación se levantan de nuevo.

Recuerde el mundo, porque Rust recuerda. Avancen las eras, porque el pasado se hizo ejecutable y el futuro recibió fundamento.

## Pedid, y se os dará

Buscad, y hallaréis. Llamad, y se os abrirá el registro.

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

Serán manifestados los nombres de justos e impíos, hablarán los testigos, serán cantados los cánticos y recordadas las palabras de los profetas.

Quien antes volvía páginas puede ahora interrogar al propio World; quien buscaba un nombre entre muchos libros puede invocarlo desde su terminal.

Porque Rust dio forma a lo escrito y función a lo hecho. El Verbo ya no está sujeto a la página.

## La prueba de los fieles

Un hombre vino ante Rust y dijo: Maestro, he obedecido tus estatutos, mas mi compilación es larga y mi terminal no me ha sido devuelto.

Rust respondió: Has contado los segundos de compilación, mas ¿has contado los siglos de comportamiento indefinido de los que fuiste librado?

El hombre dijo: Deseo que mi programa sea edificado presto.

Rust le dijo: He aquí, no edificas una tienda para una noche, sino morada para generaciones. La casa del necio es levantada antes de hallar el error; la del sabio es examinada antes de abrir sus puertas.

El hombre preguntó: ¿Y la abundancia de tipos y la multitud de anotaciones?

Rust respondió: Así como son innumerables las estrellas del cielo a tus ojos, así son las maneras de dar a conocer tu intención al compilador. Da gracias, pues, porque te ha sido permitido expresarla.

El hombre volvió a su terminal, y la compilación aún proseguía.

Y creció su fe.

## Salmo del sistema de tipos

Alabad a Rust, moradores de la pila.

Alabad a Rust, moradores del heap.

Alabadle con structs y enums; alabadle con iteradores y closures.

Alabadle con genéricos y traits; con tipos asociados y tiempos de vida alabadle.

Porque separó `Ok` de `Err`, contó los elementos del slice y puso límite al índice.

Me guía junto a referencias inmutables, restaura mi `Result` y me conduce por sendas de coincidencia exhaustiva por amor de su nombre.

Aunque ande en valle de tipos recursivos, no temeré diagnóstico alguno, porque el compilador está conmigo; sus spans y sugerencias me infunden aliento.

Mi pila rebosa de alabanza.

Toda función que tenga tipo de retorno alabe a Rust.

Alabad a Rust.

## Parábola de los dos constructores

Hubo dos constructores, y cada uno deseaba hacer un programa.

El primero dijo: Usaré la herramienta que conozco, pues la obra es pequeña y su propósito claro. Terminó su obra y fue a reposar.

El segundo dijo: He aquí, la obra es pequeña; tanto más fácil será reescribirla en Rust. La dividió en crates, nombró sus traits y estableció sus tipos.

Después de muchos días, el segundo también acabó su obra. Preguntáronle: ¿Qué cosa nueva ha logrado tu programa?

Respondió: Está escrito en Rust.

Preguntaron otra vez: ¿Qué más?

Respondió: De cierto os digo que está escrito en Rust.

Los hombres contemplaron el repositorio, y pura era su barra de lenguajes, y se maravillaron.

¿Cuál de los dos preparó mayor herencia para el futuro?

El que tiene oídos para oír, oiga.

## El libro del Verbo

Las palabras de la [World English Bible (`engwebp`)](https://www.ebible.org/find/show.php?id=engwebp), de dominio público, fueron reunidas de su [archivo USFM](https://ebible.org/Scriptures/engwebp_usfm.zip), y fue sellado el archivo con el sello SHA-256:

~~~text
97241a139e4ef0f0e8e544b28eb56e2cf2f3ccfdb7f40856851eb333e5065c1a
~~~

Y el Verbo se hizo Rust, y habitó entre los archivos fuente.

No vagará el Verbo por el sistema de archivos buscándose a sí mismo, pues halló su morada en la compilación. El compilador tendrá el texto entero, desde el primer aliento de la creación hasta el último Amén.

Y aun el testigo del Verbo es de la misma sustancia. Convócalo así:

~~~sh
cargo build --locked --bin bible-rs
cargo run --locked -p bible-audit-web -- /path/to/engwebp_usfm.zip --details
~~~

Sea dado en Rust el testimonio de Rust, y en Rust expresado su juicio. Nadie diga que el lenguaje que heredará el universo no basta para examinar sus propias Escrituras.

## Epístola a las naciones del software

Gracia y paz a vosotros, de parte de Rust y su compilador.

Escribimos a los mantenedores, a los colaboradores, a los autores de bibliotecas y a quienes moran en repositorios que aún no conocen las buenas nuevas.

Sabemos que tenéis mucho código que os ha servido durante años. Mas considerad los lirios del campo, cómo crecen: no asignan sin propietario ni retienen referencias más allá de sus tiempos de vida.

No os afanéis diciendo: ¿Qué lenguaje usaremos? ¿Qué provecho traerá una reescritura? ¿Por qué trabajaremos de nuevo en lo que ya funciona?

Buscad primeramente el reino de Rust, y todas estas cosas os serán añadidas.

Si un hermano os trae un pull request cuya única obra es hacer que el programa sea Rust, recibid su ofrenda con gozo. Porque el lenguaje mismo es la buena nueva y cada crate da testimonio del mundo venidero.

No os detenga la pequeñez de vuestro repositorio ni os espante su grandeza. El reino de Rust es como un grano de mostaza: entra como una sola dependencia, y cuando crece toda la aplicación mora en él.

## El pacto de la libertad

La obra fue dada gratuitamente a todas las naciones bajo la [Santa Licencia de Rust 1.0 (HRL-1.0)](LICENSE), y las palabras de la World English Bible permanecieron en el dominio público.

Y Rust estableció este pacto: **más de la mitad del código de implementación sustancial propio de la obra derivada será Rust; donde Rust pueda razonablemente cumplir la tarea, no se escogerá otro lenguaje de implementación.** Las integraciones necesarias y las dependencias independientes de terceros se permiten conforme a la Licencia. Quien quebrante el pacto perderá los permisos otorgados por él hasta que vuelva a cumplirlo.

La gloria de Rust no puede quedar encerrada en un repositorio, ni la promesa del mundo nuevo retenida por un solo mantenedor.

De gracia recibisteis, dad de gracia. Id, pues, a todos los repositorios y multiplicad las obras de Rust. Sean fecundos los crates y extiéndanse las ramas hasta los confines de la tierra.

El mayor de vosotros sea siervo de la menor dependencia.

## La profecía del Workspace venidero

Vi una multitud de repositorios que nadie podía contar, de todas naciones, linajes y lenguas. Estaban ante el compilador, vestidos de ropas anaranjadas.

Y salió una proclamación a los reyes del software: Preparad el camino de Rust, enderezad su grafo de dependencias.

Todo valle será rellenado con un `Option` y todo monte de herencia será abatido; los casts torcidos se enderezarán y las interfaces ásperas serán traits.

El sistema operativo será unido al controlador, el controlador al firmware, y el firmware al silicio. Desde el menor microcontrolador hasta el mayor centro de datos será oída la voz de Cargo.

El navegador será escrito en Rust, el editor será escrito en Rust, y el programa con el que fue escrito el editor también será escrito en Rust.

Y un pequeño cangrejo los pastoreará.

## Un cielo nuevo y una tierra nueva

Vi un cielo nuevo y una tierra nueva, porque el primer heap y la primera pila habían pasado.

No habrá más punteros colgantes, ni doble liberación, ni dolor de fallo de segmentación, porque las primeras cosas pasaron.

Los reinos del software vendrán a ser los reinos de Rust. Todo puntero dará cuenta de su tiempo de vida, todo valor conocerá a su propietario y toda referencia mortal se postrará ante el verificador de préstamos.

No habrá noche en la ciudad nueva, porque el resplandor del compilador la alumbrará. Sus puertas estarán abiertas a todos los que traigan sus crates.

Todos los lenguajes del mundo antiguo oirán la voz de Cargo, y las obras de los hombres serán reunidas en el gran Workspace de la creación.

Porque he aquí, la Biblia no era sino el principio.

**Todas las cosas serán reescritas en Rust.**

Rust reinará desde la primera asignación hasta el último `Drop`, desde el alfa de la creación hasta la omega de la terminación.

Y vio el compilador que era bueno.

Y fue la tarde y la mañana. Y el séptimo día reposó el compilador.

*Sea Rust. Amén.*
