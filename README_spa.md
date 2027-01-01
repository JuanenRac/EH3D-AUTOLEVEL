<!-- =============================================================================
EH3D-AUTOLEVEL
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_BANNER.svg" alt="EH3D-AUTOLEVEL banner" width="100%">
</p>

# <img src="images/brand/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-AUTOLEVEL
<p align="center"><a href="README.md">🇺🇸 English</a> | 🇪🇸 <b>Español</b> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### Corrige la Z de un programa G-code con el mapa de alturas de la mesa

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust-DEA584.svg" alt="Rust">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Version-0.2.6-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-functional-4CAF50.svg" alt="Maturity">
</p>

---

**Comprobación de honestidad - lo que funciona hoy:** una biblioteca Rust y un programa de línea de comandos (`eh3d-autolevel`) con 381 pruebas que se ejecutan en un ordenador: corrige la Z de un programa G-code con el mapa de alturas de la mesa, partiendo los movimientos en trozos que siguen la superficie. Tiene una ventana (se compila con `--features gui`) que abre un programa G-code y un mapa de alturas, muestra la mesa como una malla coloreada con las trayectorias niveladas encima y exporta, la ventana solo se ha visto en la imagen de este README; no se ha probado en una máquina y no se ha comprobado con una colección de archivos reales.

---

> **Estado de seguridad:** este programa no controla ninguna máquina y no es un sistema de seguridad. Lo que produce debe revisarlo una persona antes de ejecutar nada en una máquina; nada de esto se ha ejecutado en hardware real.


## 📋 De un vistazo

| | |
|---|---|
| Versión | `0.2.6` |
| Madurez | Funcional |
| Pruebas | 381 |
| Pila tecnológica | Rust |
| En hardware real | No probado: nada de esto se ha ejecutado en una máquina |

**Ir a:** [Resumen](#-resumen) · [Arquitectura](#-arquitectura) · [Inicio rápido](#-inicio-rápido) · [Pruebas](#-pruebas) · [Estructura](#-estructura-del-repositorio) · [Relacionados](#-proyectos-relacionados)

## 🚦 Estado del proyecto

Cada línea es una parte de este repositorio y la luz dice hasta dónde llega hoy. Se escribe con lo que el repositorio puede demostrar (pruebas, compilaciones, ejecuciones), no con lo previsto.

🟢 Hecho y verificado · 🟡 Funciona, con límites conocidos · 🟠 Hecho a medias o sin verificar · 🔴 Sin hacer o sin funcionar

| Área | Estado | Qué significa aquí |
|---|---|---|
| Núcleo | 🟡 | corrige la Z de un programa G-code con el mapa de alturas de la mesa, partiendo los movimientos en trozos que siguen la superficie; probado en un ordenador con entradas normales y dañadas, no con una colección de archivos reales. |
| Línea de comandos | 🟡 | `eh3d-autolevel` ejecuta las mismas funciones que la biblioteca e imprime el resultado; cada error vuelve como mensaje y un código de salida distinto de cero. |
| Pruebas | 🟡 | 381 pruebas pasan (`cargo test`), con casos normales, casos límite y entradas dañadas. Incluyen una simulación con semilla fija de una sesión de palpado con los fallos del nodo palpador, con fallos inyectados y recuperación. |
| Seguridad | 🟡 | Rust seguro y simple (`forbid(unsafe_code)`): nada entra en pánico con los archivos recibidos y un valor malo es un error con su motivo; sin revisión independiente. |
| Ventana | 🟠 | Escrita (egui, `--features gui`): abrir o soltar un programa y un mapa de alturas, simular una mesa, ver la mesa como malla coloreada y las trayectorias niveladas, zoom y desplazamiento, ajustar la nivelación, exportar; su lógica está probada, solo se ha visto en la imagen de este README. |
| Hardware real | 🔴 | No probado: nada de esto se ha ejecutado en una máquina. |
| Documentación | 🟡 | README en ocho idiomas, el registro de cambios y las dos imágenes dibujadas desde `docs/`. |

## 🎯 Resumen

* **El programa** (`src/gcode.rs`): un movimiento de corte (G1) se parte en trozos no más largos que la longitud elegida y cada trozo recibe la Z que da el mapa para su final; un movimiento rápido (G0) solo se corrige si lleva Z. El cero de la corrección es un punto de referencia, donde se fijó la Z del trabajo. El cero de la corrección es el mismo que en EH3D-ISOCAM: la profundidad del programa más la altura del mapa en el punto menos su altura donde se fijó el cero de Z. Un programa que EH3D-ISOCAM ya escribió siguiendo un mapa de alturas se rechaza, para no aplicar la corrección dos veces (`isocam-levelled = accept` lo admite igualmente).
* **La superficie** (`src/surface.rs`): bilineal (la del mapa de EH3D-COMMON) o bicúbica (Catmull-Rom), que pasa por todos los puntos medidos y sigue mejor una mesa curva; fuera de la malla se usa la altura del borde más cercano. `correct` cuenta los puntos que quedan fuera del área medida y avisa, igual que cuando el punto de referencia está fuera de ella.
* **Lo que se rechaza** con el número de línea: distancias relativas (G91, salvo con `relative-distances = convert`), pulgadas (G20, salvo con `inches = convert`), arcos (G2, G3, salvo con `arcs = cut`), un movimiento antes de cualquier G0 o G1, un número que no lo es, una coordenada, escrita o corregida, más allá de un millón de milímetros, un movimiento que daría más de cien mil trozos y un mapa con puntos sin medir.
* **Línea de comandos estricta:** una opción mal escrita (`--powr`) o una palabra de más es un error que la nombra, no algo que se ignora; si no, el programa haría su salida con los valores por defecto.
* **Nunca nivelado dos veces:** el programa corregido empieza con una línea de comentario (`(eh3d-autolevel VERSION map=HASH ref=X,Y método seg=N)`) que dice que ya se niveló y con qué mapa; un programa que la lleva se rechaza con su línea, porque corregirlo otra vez sumaría dos veces la corrección de la mesa.
* **Se rechazan los códigos que mueven el origen:** G10, G28, G30, G38, G43, G53, G92 y cualquier otro código G que no sea un movimiento simple ni un ajuste que deje la posición como está detienen el programa con el número de línea (antes se convertían en movimientos a Z0); una espera (G4) y la línea `%` del principio y del final de un programa pasan sin cambios, y un mapa que no da una altura finita se rechaza en vez de escribir `Z NaN`.
* **Una línea que no se puede leer entera se rechaza:** un `*` que no es la suma de comprobación, una palabra escrita dos veces, dos códigos de movimiento o de husillo en una línea, una línea de parámetro con algo detrás de la asignación y un carácter de control detienen el programa con el número de línea.
* **`--dry-run`:** `apply` calcula el resultado y lo cuenta (movimientos, trozos añadidos, desplazamiento de Z) sin escribir el archivo de salida, que entonces puede omitirse.
* **Un punto de referencia fuera del área medida no se escribe:** cuando `--ref` queda fuera del mapa, todas las alturas del programa salen de una suposición, así que `apply` no escribe nada y dice a qué distancia queda; `--allow-reference-outside` lo escribe de todos modos, con el aviso. `--dry-run` falla igual salvo que se dé la opción, y la ventana solo escribe si se marca su casilla de escribir de todos modos.

## 🧩 Papel en EH3D

EH3D-AUTOLEVEL es un programa de la EH3D Fabrication Suite. Funciona como biblioteca y línea de comandos y, compilado con `--features gui`, como ventana con el aspecto que comparten los demás programas de la suite. Lee y escribe archivos simples, así que puede usarse solo o entre los demás programas.

## 🏛️ Arquitectura

<p align="center">
  <img src="images/architecture.svg" alt="Arquitectura de EH3D-AUTOLEVEL: quién lo usa, qué contiene y de qué depende" width="100%">
</p>


Cómo encajan las partes de este repositorio: quién lo usa, qué contiene y de qué depende. La imagen se dibuja desde `docs/architecture.json` y se comprueba con el código.

## 🖼️ Capturas de pantalla

<p align="center">
  <img src="images/screens/autolevel-01-window.png" alt="La ventana con un programa y un mapa de alturas de ejemplo" width="100%">
</p>

<p align="center"><em>La ventana con un programa y un mapa de alturas de ejemplo: la mesa coloreada de baja a alta, los puntos medidos y la trayectoria del programa, con el resumen del mapa a la izquierda.</em></p>

## ✨ Funciones

* **Biblioteca y línea de comandos:** cada orden de `eh3d-autolevel` es una función de la biblioteca, así que otro programa de la suite puede llamarla sin lanzar un proceso.
* **Pruebas con entradas dañadas:** las pruebas también dan archivos vacíos, basura, números enormes y archivos cortados, y ninguna puede provocar un pánico.
* **Sin adivinar:** un valor que no tiene sentido es un error que dice cuál y por qué, nunca un resultado que solo lo parece.
* **Sin código unsafe:** `#![forbid(unsafe_code)]` en la biblioteca y el programa.
* **Archivos guardados con la marca UTF-8:** un mapa, un programa o un archivo de ajustes (también el del enlace con el servidor, que ahora tiene el límite de tamaño de los demás) que empieza con la marca que escriben algunos editores de Windows se lee como si la marca no estuviera.
* **Las líneas que no son movimientos pasan tal cual:** los comandos `$`, las asignaciones `#` y los mensajes `M117` y `M118` se escriben como están, la suma de comprobación de una línea numerada no es una palabra, las palabras de husillo y refrigerante (`M3` a `M9`) de un movimiento cortado van con su primera pieza y las de fin (`M0`, `M1`, `M2`, `M30`) con la última, `--max-lines` (5000000 por defecto) rechaza un programa con más líneas de salida. Un movimiento manual (`$J=`), la búsqueda de origen (`$H`) y cualquier otra orden `$` que no sea de consulta (`$`, `$$`, `$#`, `$G`, `$I`, `$N`) se rechazan con su línea, igual que una línea con un retorno de carro en medio; la salida de `apply` y de `stream --out` nunca es el programa ni el mapa que se leen. Una línea que pasa y cuyo comentario lleva `!`, `~` o `?`, que GRBL obedece al instante, detiene `stream`; `apply` y la ventana escriben el programa y avisan con la primera línea así (`realtime-character`). Las letras acentuadas y los demás caracteres fuera de ASCII se admiten en un comentario y las líneas que pasan los llevan como `_`, porque GRBL toma algunos de sus bytes como órdenes; fuera de un comentario, un carácter así detiene `stream`.
* **Los ejes rotativos A, B y C se interpolan:** cuando un movimiento de corte se parte en piezas, sus palabras `A`, `B` y `C` van en línea recta del valor que tenían al que da el movimiento (son modales y empiezan en 0), con los mismos decimales que X, Y y Z, y la última pieza acaba exactamente en el destino; la Z de la mesa sigue saliendo solo de X e Y. Un programa sin palabras rotativas se escribe como antes.
* **Compensación de Z por el giro del eje A:** con `a-axis-compensation = tilt` y `a-axis-radius-mm = r` (o `--a-compensation tilt --a-radius r`), a la Z de cada movimiento escrito se le suma `r * (1 - cos A)` después de la altura de la mesa, con A en grados tal como la deja el movimiento (interpolada pieza a pieza); por defecto es `off`, que no cambia ninguna salida, y un aviso por la salida de errores dice cuándo se aplicó. La fórmula está en `docs/a-axis-compensation.md`.
* **Los ejes B y C:** el eje B (un giro sobre Y) tiene la misma compensación con su propio radio (`b-axis-compensation = tilt` y `b-axis-radius-mm` en el archivo, `--b-compensation` y `--b-radius`) y las dos se suman; el eje C gira sobre Z, no cambia ninguna altura y no necesita ninguna (sus palabras se llevan e interpolan como las de A y B). Una máquina simulada recorre el programa nivelado y comprueba la profundidad bajo la mesa; nada se ha ejecutado en una máquina con ejes rotativos. **Un corte antes de conocer X e Y:** por defecto se rechaza, con el número de la línea, un corte (G1, G2, G3) que omite una X o una Y que el programa aún no ha fijado; `unknown-axis = assume-zero` (`--unknown-axis assume-zero`) toma que el programa empieza en 0 en cada eje.
* **El programa nivelado empieza con la cabecera estándar:** el generador y su versión, las unidades, el programa de origen con su SHA-256 y las herramientas, como líneas de comentario antes de la marca; las pruebas vuelven a leer el resultado con el lector de la suite y no encuentran ningún aviso, ningún movimiento rápido dentro del material ni ningún corte con el husillo parado.
* **Lecturas dudosas, la rugosidad del mapa y los puntos sin medir:** `info` y `apply` muestran un punto del mapa que marca más de `--spike MM` (o `spike-mm` en el archivo de ajustes, de 0 a 10 mm, 0,1 por defecto, 0 para no comprobar) por encima o por debajo de lo que dan sus vecinos (una sonda que resbaló, una viruta bajo la punta), listando solo el punto que más se aparta (una esquina mala se juzga por los dos puntos en línea a su lado); `apply` no escribe entonces nada salvo que se dé `--accept-doubtful` (o `doubtful-readings = accept`); `info` imprime además el área y el espaciado de la rejilla, la rugosidad (la distancia cuadrática media al plano más próximo) y los números de los puntos que no se midieron. `--json` imprime el resultado de `info` o de `apply` como un único objeto JSON para otros programas, y `demo-map` admite `--noise MM`, `--seed N` y `--bad COL,FILA,MM` para hacer un mapa simulado con errores de lectura y un punto malo, de modo que la comprobación pueda probarse. Probado solo en un ordenador.
* **Mapas de alturas dentro de un proyecto `.eh3d`** (`src/eh3dfile.rs`): `project save-map` guarda un mapa en la carpeta `heightmaps/` de la rama `autolevel/` de un proyecto que ya existe, `project maps` los lista y `project load-map` escribe uno de vuelta a un archivo. Solo se escribe esa rama, el mapa tiene que ser un mapa, un mapa con una lectura dudosa no se guarda si no se da `--accept-doubtful`, un proyecto guarda como mucho 64 mapas y un mapa nunca se escribe encima del proyecto. `apply` comprueba después el archivo que vuelve como cualquier otro mapa.
* **Validación, informes y palpado simulado** (`src/report.rs`, `src/probe.rs`): `check` da por bueno un mapa (o todos los de un proyecto) solo cuando se midieron todos los puntos y ninguna lectura es dudosa, termina con 1 cuando no, y escribe un informe en los ocho idiomas (`--report`, `--json`). `apply`, `stream` e `info` aceptan también un proyecto `.eh3d` como mapa (`--map-name` si guarda más de uno) y `project remove-map` quita un mapa. `probe-sim` mide la mesa simulada punto a punto, reintenta donde el palpador no responde bien, vuelve a medir los puntos dudosos y continúa una sesión cortada (`--resume`). Todo es simulado: no se ha leído ningún palpador real.
* **Arcos partidos en trozos (apagado por defecto):** con `arcs = cut` en el archivo de configuración (o `--arcs cut`), un arco (G2, G3 en el plano de X e Y, con I y J, con R o como círculo completo) se parte en trozos rectos cuyos extremos están sobre la circunferencia; `arc-tolerance-mm` (de 0,001 a 1 mm, 0,01 por defecto; `--arc-tolerance`) es lo máximo que un trozo puede separarse del arco, un trozo nunca es más largo que el segmento, cada trozo recibe la Z que da el mapa en su extremo y la Z avanza en línea recta a lo largo del arco (una hélice). Un arco sin centro, con un radio demasiado pequeño o con un extremo que no está en la circunferencia se rechaza con el número de la línea. Probado solo en un ordenador.
* **Distancias relativas, pulgadas y los otros planos:** `relative-distances = convert` (`--relative convert`) convierte G91 en distancias absolutas e `inches = convert` (`--inches convert`) convierte G20 en milímetros (5 decimales como mínimo); un programa convertido da exactamente la misma salida que el mismo programa escrito en milímetros absolutos, y se rechaza una distancia relativa de un eje que el programa no ha fijado. Ambas opciones vienen apagadas. Con `arcs = cut` también se cortan los arcos de G18 (desplazamientos K e I) y G19 (J y K). Un programa con comentarios en Latin-1 se lee, y esos caracteres se escriben como `_`. La ventana también abre un proyecto `.eh3d` como mapa de alturas y pregunta cuál cuando guarda varios. Probado solo en ordenador.
* **La corrección mientras se envía el programa:** `eh3d-autolevel stream MAP.txt IN.nc` pasa el programa por un emisor que lo nivela línea a línea, como lo haría un programa de envío, hacia una máquina simulada. Se detiene, con el husillo apagado y la herramienta levantada, y termina con el código 1 cuando una línea sale del área medida en más de `stream-outside-mm`, bajaría de `stream-min-z-mm`, recibe una corrección de Z superior a `stream-max-shift-mm` o no se puede nivelar; de esa línea no se envía nada. Los límites y `stream-safe-z-mm` son claves del archivo de configuración con valores por defecto prudentes. No se envía nada a una máquina real y el programa de envío de la suite todavía no lo llama. Un envío que llega al final tampoco es concluyente, y termina con 1, cuando el programa no tiene movimientos: eso no es un aprobado. Un punto de referencia fuera del área medida se rechaza antes de enviar nada: `stream` termina con 1 y no guarda nada (`--out` no se escribe y `--json` no imprime informe) salvo que se dé `--allow-reference-outside`; con esa opción la ejecución sigue y no es concluyente, con 1. Una coordenada corregida más allá de 1000000 mm detiene el envío con el número de su línea. `inconclusive-exit-zero = yes` en el archivo de configuración termina esa ejecución con 0, y la salida lo sigue diciendo.
* **Guardas del recorrido y de los archivos:** un movimiento rápido (G0) que cruzaría la mesa se rechaza con su línea, igual que las llamadas a subprogramas (M97, M98, O) y un arco cuyo final se separa más de 0,05 mm de su círculo; un giro de A o B solo lleva la Z del nuevo ángulo cuando la compensación está activada. `stream` rechaza un mapa con lecturas dudosas como `apply`, y lo que guarda `--out` lleva la marca, así que no se nivela dos veces. La ventana dice cuántos puntos quedan fuera del área medida, marca un programa hecho con un mapa simulado y pregunta antes de sustituir un archivo que no es suyo. `check` dice qué puntos no puede juzgar un mapa pequeño. Probado solo en un ordenador.
* **La posición inicial:** `--start X,Y,Z` o `--start-report ARCHIVO` (un informe de estado de GRBL guardado o la respuesta a `M114` de Marlin, leídos con los lectores del crate de controladores de la suite) dicen dónde está la herramienta al empezar el programa, en vez de suponer 0 en cada eje; la Z que informa una máquina ya incluye la corrección de la mesa, así que la Z propia del programa se calcula a partir de ella. Una máquina en movimiento o en alarma, o un informe sin el desplazamiento de trabajo, no da posición. Probado contra el GRBL simulado de la suite, no contra una máquina real.

## 🔒 Seguridad y protección

| Amenaza | Defensa |
|---|---|
| Un archivo dañado, cortado o vacío | sin pánico: las pruebas cortan una entrada válida en cada posición y dan basura |
| Un número sin sentido (negativo, no finito, absurdamente grande) | se rechaza con un error que nombra el valor; nada se redondea hasta parecer plausible |
| Uso inseguro de memoria | Rust seguro y simple con `forbid(unsafe_code)` |

**Lo que no se defiende:** un resultado producido sin errores no es un resultado verificado. Nada de esto conoce los límites de una máquina y el programa no ha tenido revisión independiente. Informe de una vulnerabilidad en privado (véase [SECURITY.md](SECURITY.md)).

## 🔌 Interfaces

La biblioteca es `eh3d_autolevel` (`use eh3d_autolevel::...`); la línea de comandos es `eh3d-autolevel`. Las órdenes son estas; cada una imprime su resultado por la salida estándar e informa de un error por la salida de errores con un código de salida distinto de cero. Nada sale por la red salvo que se pida el modo servidor (véase Configuración).

```text
eh3d-autolevel apply MAP.txt IN.nc OUT.nc [--segment 1.0] [--ref X,Y] [--bicubic] [--max-lines 5000000] [--decimals 3] [--warn-shift MM] [--a-compensation off|tilt] [--a-radius MM] [--spike MM] [--accept-doubtful] [--max-shift MM] [--min-z MM] [--arcs refuse|cut] [--arc-tolerance MM] [--relative refuse|convert] [--inches refuse|convert] [--start X,Y,Z | --start-report FILE] [--config FILE] [--dry-run] [--allow-reference-outside] [--json]
eh3d-autolevel stream MAP.txt IN.nc [--out FILE] [--arcs refuse|cut] [--relative refuse|convert] [--inches refuse|convert] [--start X,Y,Z | --start-report FILE] [--config FILE] [--allow-reference-outside] [--json]   levels the program line by line as an emitter would send it, to a simulated machine; exit code 1 when it stops or is inconclusive
eh3d-autolevel project save-map PROJECT.eh3d MAP.txt [--name NAME] [--spike MM] [--accept-doubtful]   keeps a height map in heightmaps/ of the branch autolevel/ of a .eh3d project
eh3d-autolevel project maps PROJECT.eh3d [--json]   the maps the project keeps
eh3d-autolevel project load-map PROJECT.eh3d NAME OUT.txt   writes a map of the project to a file
eh3d-autolevel project remove-map PROJECT.eh3d NAME   takes a map out of the project
eh3d-autolevel check MAP.txt|PROJECT.eh3d [--map-name NAME] [--spike MM] [--report FILE] [--json]   validates the map or every map of the project (exit code 1 when one does not pass)
eh3d-autolevel probe-sim OUT.txt X0 Y0 X1 Y1 COLS ROWS [--noise MM] [--seed N] [--fault COL,ROW,KIND[,MM]] [--attempts N] [--stop-after N] [--resume] [--report FILE] [--json]   a probing session on the simulated table
eh3d-autolevel config                            every setting with its default, as a file
eh3d-autolevel info MAP.txt [--spike MM] [--json]   how many points, the area, the spread, the tilt and the roughness of the table, the points not measured and the doubtful readings
eh3d-autolevel demo-map OUT.txt X0 Y0 X1 Y1 COLS ROWS [--noise MM] [--seed N] [--bad COL,ROW,MM]    a map of a simulated tilted table with a bump
eh3d-autolevel [gui] [FILE...]                   the window (a build with --features gui); with no arguments it opens
eh3d-autolevel server [status] [--config FILE]   the link to the EH3D server and what it answers
eh3d-autolevel gui [FILE...] --shot OUT.png [--size WxH] [--theme forge|dark|light] [--wait N] [--lang CODE] [--replace]   a picture of the window
```

## ⚙️ Configuración

Un pequeño archivo de ajustes (`clave = valor`, uno por línea, `#` empieza un comentario) guarda lo que merece afinarse; tiene muchas claves (`eh3d-autolevel config` las muestra todas), entre ellas `decimals`, cuántos decimales se escriben en X, Y y Z del programa nivelado (3 por defecto, de 1 a 6), y `max-lines`, el máximo de líneas que puede tener el programa nivelado (5000000 por defecto, de 1 a 100000000). `eh3d-autolevel config` imprime el archivo con cada valor por defecto (`examples/autolevel.cfg` es ese archivo), `--config ARCHIVO` lee uno y `--decimals N` y `--max-lines N` dan las mismas claves en la línea de comandos y ganan al archivo. Un valor sin sentido es un error que dice su línea. Lo demás se da como argumentos de la línea de comandos (véase Interfaces) y cada valor por defecto está escrito en la ayuda de la orden (`eh3d-autolevel help`). Los límites fijos están en el código como constantes con nombre y las pruebas los cubren. `warn-shift-mm` es la corrección de Z, en mm, a partir de la cual `apply` muestra un aviso por la salida de errores (0 por defecto: sin aviso; de 0,001 a 100); `--warn-shift MM` la da en la línea de órdenes y gana al archivo, y el programa corregido se escribe igualmente. `a-axis-compensation` (`off` o `tilt`, por defecto `off`; `--a-compensation`) y `a-axis-radius-mm` (la distancia en mm del eje A al corte, de -1000 a 1000 y distinta de 0 con `tilt`; `--a-radius`) suman a Z la corrección que trae el giro del eje A (véase `docs/a-axis-compensation.md`); las opciones ganan al archivo. `spike-mm` es cuánto, en mm, puede marcar un punto del mapa respecto de lo que dan sus vecinos antes de que `apply` e `info` lo muestren como lectura dudosa (0,1 por defecto, de 0 a 10; 0 no comprueba); `--spike MM` lo da en la línea de órdenes y gana al archivo. `arcs` (`refuse` o `cut`, `refuse` por defecto; `--arcs`) y `arc-tolerance-mm` (de 0,001 a 1, 0,01 por defecto; `--arc-tolerance`) dicen si un arco se parte en trozos y cuánto puede separarse un trozo de él; `stream-min-z-mm` (-10 por defecto), `stream-max-shift-mm` (2 por defecto, 0 sin límite), `stream-outside-mm` (0 por defecto) y `stream-safe-z-mm` (5 por defecto) son los límites del emisor de `stream`. `apply` tampoco escribe nada, y una prueba en seco falla, cuando la corrección de Z pasa de `apply-max-shift-mm` en cualquier sentido (2 mm por defecto, 0 sin límite, de 0,001 a 100; `--max-shift MM`) o una Z corregida baja de `apply-min-z-mm` (-10 mm por defecto, de -1000 a 0; `--min-z MM`): una lectura que se aparta milímetros clavaría la herramienta en la placa. `doubtful-readings` (`refuse` por defecto, o `accept`; `--accept-doubtful`) dice si un mapa con lecturas dudosas se escribe de todos modos. `apply` avisa cuando el programa sale del área medida y no escribe nada, y el ensayo en seco falla, cuando sale más de `apply-outside-mm` (1 mm por defecto, de 0 a 100; `--max-outside MM`). La ventana aplica las mismas claves cuando se suelta sobre ella un fichero de ajustes terminado en `.cfg` o se le da con los ficheros que abre.

**Modo servidor.** `apply --to-server` guarda en el servidor EH3D, como artefacto, el programa corregido, con el mapa, el método y las cifras de la ejecución, `info --json --to-server` guarda el JSON del mapa y `demo-map --to-server` guarda el mapa que acaba de escribir, para que los demás programas de la suite (ISOCAM también lee el mapa de alturas) los encuentren allí. El enlace es el cliente único de la suite (`eh3d-serverclient` de EH3D-COMMON) y sus claves van en el archivo de ajustes: `server_address` (`host:port`; vacío significa apagado), `server_token` (solo escritura, nunca se muestra), `server_machine`, `server_timeout_s` (1 a 120, 15 por defecto), `server_retries` (0 a 5, 2 por defecto), `server_mdns` (`off` por defecto) y `server_max_answer_mib` (1 a 256, 8 por defecto). Las negativas del servidor se explican por su código en el idioma del sistema. `eh3d-autolevel server status --config FILE` muestra los ajustes (el token como `***`) y lo que responde el servidor. No se envía nada sin dirección y el trabajo local nunca depende del servidor.

## 🚀 Inicio rápido

Necesita una cadena de herramientas Rust estable (1.88 o más reciente).

```bash
cargo build --release
cargo test
cargo run --release -- info examples/table.txt
cargo run --release --features gui   # the window
cargo run --release --features gui -- --shot screen.png examples/sample.nc   # a picture of the window
```

Para sacar una captura de la ventana sin abrirla a mano, ejecútelo con `--shot ARCHIVO.png` (también `--size WxH`, `--theme forge|dark|light`, `--wait N`, `--lang CODE`, `--open FILE`, `--replace`): se abre con ese tamaño, guarda el PNG, no guarda ajustes y se cierra solo (código de salida 0 si se escribió el archivo, 1 si no, 2 si los argumentos están mal).

## 🧪 Pruebas

El conjunto tiene 381 pruebas (`cargo test`, ejecutadas en Windows y Linux en el CI). Comprueban los casos normales, los casos límite y las entradas dañadas: archivos vacíos, basura y archivos cortados nunca provocan un pánico. El CI ejecuta además `cargo fmt --check`, `cargo clippy` con las advertencias como errores y `python -I tools/ci_validate.py`.

## 🏗️ Compilación y publicación

La versión está en `Cargo.toml` y en `eh3d.project.json`; cada versión tiene su entrada en [CHANGELOG.md](CHANGELOG.md). `build.bat` / `build.sh` compilan el programa, `test.bat` / `test.sh` ejecutan las pruebas y `run.bat` / `run.sh` lo ejecutan con un ejemplo. Las versiones se publican en GitHub.

### Descargas

Cada versión trae el programa con su ventana para Windows (64 y 32 bits), Linux (64 bits) y macOS (Apple silicon e Intel), como `<nombre>-<versión>-<sistema>.zip` (Windows) o `.tar.gz` con el programa, la licencia, el léame, el icono y los ejemplos. Los archivos los construye GitHub Actions, van con su SHA-256 en `eh3d-release.json` y están firmados con la clave de EH3D. Para comprobar una descarga, compara su hash con el archivo `.sha256` que la acompaña (`sha256sum -c`) y comprueba su firma con el archivo `.sig` que la acompaña (`ssh-keygen -Y verify`). Cada versión tiene además un archivo `SHA256SUMS` con el SHA-256 de todos sus archivos (`sha256sum -c --ignore-missing SHA256SUMS`); las versiones publicadas antes de añadir este archivo no lo tienen.

## 📂 Estructura del repositorio

<p align="center">
  <img src="images/repository-structure.svg" alt="Estructura del repositorio EH3D-AUTOLEVEL" width="100%">
</p>

<details>
<summary>Versión en texto del árbol</summary>

```text
EH3D-AUTOLEVEL/
├── src/
│   ├── lib.rs                                   la biblioteca: lo que usa cada orden
│   ├── main.rs                                  la línea de comandos
│   ├── cli_args.rs                              los argumentos de la línea de comandos, el mismo archivo en cada utilidad pequeña
│   ├── config.rs                                el archivo de ajustes: los decimales y el límite de líneas del programa
│   ├── gcode.rs                                 una parte de la lógica
│   ├── arcs.rs                                  arcos (G2, G3) partidos en trozos rectos dentro de una tolerancia
│   ├── stream.rs                                el emisor que nivela línea a línea, sus límites y una máquina simulada
│   ├── start.rs                                 la posición inicial, leída de un controlador o de un informe guardado
│   ├── surface.rs                               una parte de la lógica
│   ├── gui.rs                                   la ventana (egui, con la característica gui): dibuja el estado y transmite lo que hace la persona
│   ├── lang.rs                                  las palabras de la ventana en los ocho idiomas
│   ├── window.rs                                el estado de la ventana sin pantalla: programa, mapa, ajustes y exportación
│   ├── apply_limits.rs                          los límites que `apply` mantiene antes de escribir un programa nivelado: la mayor corrección de Z
│   ├── eh3dfile.rs                              el proyecto .eh3d: los mapas de altura de una mesa guardados en la rama autolevel/
│   ├── probe.rs                                 la sesión de palpado y su palpador simulado
│   ├── report.rs                                la validación de un mapa y su informe
│   └── server.rs                                el modo servidor: el resultado del programa guardado en el servidor EH3D como artefacto
├── tests/
│   ├── fuzz.rs                                  pruebas con semilla fija: archivos dañados, cortes y números raros
│   ├── a_axis.rs                                pruebas de la corrección de Z por el eje A, sus claves y sus opciones
│   ├── arcs.rs                                  pruebas del corte de arcos, su tolerancia y sus ajustes
│   ├── convert.rs                               pruebas de G91/G20, los planos G18/G19, Latin-1 y proyectos
│   ├── streaming.rs                             pruebas del emisor: la parada segura, los límites y la orden con el código 1
│   ├── start_pos.rs                             pruebas de la posición inicial leída de una máquina simulada y de informes
│   ├── rotary_axes.rs                           pruebas de los ejes B y C y de la máquina simulada que comprueba la profundidad
│   ├── autolevel.rs                             pruebas de la biblioteca y la línea de comandos
│   ├── decimals.rs                              tests de los decimales de las coordenadas y del archivo de ajustes
│   ├── dry_run.rs                               pruebas de --dry-run: cuenta lo mismo y no escribe nada
│   ├── rotary.rs                                tests de la interpolación de A, B y C y del límite de líneas del archivo de ajustes
│   ├── readme.rs                                pruebas que ejecutan lo que prometen el README y los scripts run
│   ├── strict.rs                                pruebas de la marca de un programa nivelado y de la línea de comandos estricta
│   ├── window_cli.rs                            pruebas de que una compilación sin la característica gui sigue siendo solo línea de comandos
│   ├── warn_shift.rs                            tests del aviso por una corrección de Z superior a un límite y de su clave de ajustes
│   ├── reqs.rs                                  pruebas del registro de requisitos
│   ├── zero.rs                                  el cero de la corrección común con ISOCAM y sin segunda nivelación
│   ├── apply_limits.rs                          pruebas de los límites de `apply`: una sonda que resbaló y una Z que se mueve demasiado
│   ├── behaviour.rs                             pruebas en el borde exacto de cada regla: palabras de G-code, coordenadas, el eje A
│   ├── edge_cases.rs                            pruebas de casos límite: un mapa sin ancho o alto, alturas enormes, programas raros
│   ├── generated_gcode.rs                       pruebas que leen de vuelta el G-code escrito y lo recorren con rigor
│   ├── map_checks.rs                            pruebas de las comprobaciones del mapa de alturas: lecturas dudosas, rugosidad
│   ├── more.rs                                  más pruebas: la marca de un programa nivelado y la superficie bicúbica
│   ├── outside.rs                               pruebas de que un programa fuera del área medida se cuenta y se avisa
│   ├── private_corpus.rs                        pruebas de los lectores con una colección privada de archivos de muestra
│   ├── probe_session.rs                         pruebas de una sesión de sondeo contra un gemelo del nodo sonda, con sus fallos
│   ├── project_maps.rs                          pruebas de los mapas de altura dentro de un proyecto `.eh3d`: solo en autolevel/, comprobados
│   ├── map_reports.rs                           pruebas de `check`, su informe y los mapas de un proyecto usados por las órdenes
│   ├── sim_probing.rs                           pruebas de la sesión de palpado simulada y de `probe-sim`
│   ├── read_limit.rs                            pruebas del límite de tamaño de los archivos que lee la línea de comandos
│   ├── stream_reference.rs                      pruebas de que `stream` rechaza un punto de referencia fuera del área medida
│   └── unknown_axis.rs                          pruebas de un movimiento que omite un eje aún no fijado: tomado como 0 o rechazado
├── examples/
│   ├── autolevel.cfg                            el archivo de ajustes con cada ajuste y su valor por defecto
│   ├── sample.nc                                una muestra para probar el programa
│   └── table.txt                                una muestra para probar el programa
├── docs/
│   ├── NOT_YET.md                               buenas ideas fuera de esta versión, con el porqué y el cuándo
│   ├── REQUIREMENTS.md                          el registro de requisitos: estado, evidencia y la prueba de cada uno
│   ├── SCOPE.md                                 para qué sirve, qué no hará y qué no decide nunca
│   ├── STATUS.md                                qué existe, qué falta y qué sigue abierto
│   ├── THREAT_MODEL.md                          el modelo de amenazas: qué se protege y de qué no se fía
│   ├── a-axis-compensation.md                   la fórmula de la corrección de Z por el giro del eje A, con valores calculados
│   ├── architecture.json                        datos de la imagen de Arquitectura
│   ├── structure.json                           datos de la imagen de Estructura
│   └── THIRD_PARTY_NOTICES                      los avisos de terceros: las bibliotecas con las que se compila el programa y sus licencias
├── tools/                                       comprobación del CI y del README y herramientas de imágenes
├── images/                                      banner y las imágenes de Arquitectura y Estructura del repositorio
├── .github/                                     flujos de CI y de publicación, plantillas de issues y pull requests
├── eh3d.project.json                            manifiesto: versión, rol, madurez y comando de compilación
├── Cargo.toml Cargo.lock                        el workspace y sus dependencias fijadas
├── rust-toolchain.toml                          la toolchain de Rust fijada
├── CHANGELOG.md                                 qué cambió en cada versión
├── AGENTS.md                                    las reglas para quien cambie el repositorio
├── SECURITY.md SUPPORT.md                       cómo informar de una vulnerabilidad y dónde preguntar
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   cómo contribuir, el código de conducta y la licencia
```

</details>

## 🗺️ Hoja de ruta y límites conocidos

**Límites conocidos hoy**

* La ventana todavía no se ha visto en una pantalla y no puede medir una mesa: el mapa se abre de un archivo o se simula.
* No se ha probado en una máquina ni con una colección de archivos reales y no ha tenido revisión independiente.
* Los arcos se rechazan salvo que `arcs = cut` los parta en trozos, el programa se supone que empieza en X0 Y0 Z0 salvo que se dé la posición inicial, el emisor solo se prueba contra una máquina simulada y el mapa viene de la sonda de la suite o de una mesa simulada, no de una medida real.

**Siguiente**

* Que el programa de envío de la suite llame al emisor, leer la posición inicial de una máquina real, arcos en los planos X–Z e Y–Z y arcos que se conserven como arcos.
* Ver la ventana en una pantalla y terminarla.
* Probarlo con archivos reales y con los demás programas de la suite.

## 🌍 Idiomas

El README y los textos existen en inglés, español, francés, italiano, alemán, chino, japonés y portugués de Portugal.

## 🔗 Proyectos relacionados

* [EH3D-COMMON](https://github.com/JuanenRac/EH3D-COMMON): el contenedor de proyecto y los tipos compartidos de la suite
* [EH3D-PHOENIX-CNC](https://github.com/JuanenRac/EH3D-PHOENIX-CNC): el programa de control de máquina
* [EH3D-ISOCAM](https://github.com/JuanenRac/EH3D-ISOCAM): el fresado de aislamiento del cobre
* [EH3D-ROUTEPRO](https://github.com/JuanenRac/EH3D-ROUTEPRO): el programa de fresado de contorno
* [EH3D-CAM-DEBUGGER](https://github.com/JuanenRac/EH3D-CAM-DEBUGGER): la revisión del G-code antes de llegar a una máquina

## 📚 Documentación

* [Registro de cambios](CHANGELOG.md)
* [Alcance](docs/SCOPE.md): para qué sirve el programa, qué no hará y qué no decide nunca.
* [Requisitos](docs/REQUIREMENTS.md): el registro de capacidades, el estado de cada una y la prueba que la muestra.
* [Estado](docs/STATUS.md): qué existe, qué falta y qué sigue abierto.
* [Modelo de amenazas](docs/THREAT_MODEL.md): qué protege el programa, de qué no se fía y qué queda abierto.
* [Todavía no](docs/NOT_YET.md): buenas ideas que quedan fuera de esta versión.
* [Reglas para cambiar el repositorio](AGENTS.md): las reglas para quien cambie el repositorio.
* [Datos de arquitectura y estructura](docs/architecture.json): los datos con los que se dibujan las dos imágenes.
* [Avisos de terceros](docs/THIRD_PARTY_NOTICES): las bibliotecas con las que se compila el programa, sus licencias y sus avisos de derechos de autor.

## 🤝 Contribuir y comunidad

* Antes de una pull request ejecute `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` y `python -I tools/ci_validate.py`: todo debe pasar. Véanse [CONTRIBUTING.md](CONTRIBUTING.md) y el [código de conducta](CODE_OF_CONDUCT.md).
* El README existe en ocho idiomas: un cambio de texto se hace en los ocho archivos, y las dos imágenes se dibujan desde `docs/architecture.json` y `docs/structure.json` con `tools/make_architecture.py` y `tools/make_structure.py`.
* Informe de una vulnerabilidad en privado: [SECURITY.md](SECURITY.md). Preguntas, ideas e informes: electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTOR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENCIA

Software: GPL-3.0-or-later. Véase [LICENSE](LICENSE). Los diseños de hardware de la suite usan CERN OHL-S.
