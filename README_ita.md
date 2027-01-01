<!-- =============================================================================
EH3D-AUTOLEVEL
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_BANNER.svg" alt="EH3D-AUTOLEVEL banner" width="100%">
</p>

# <img src="images/brand/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-AUTOLEVEL
<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | 🇮🇹 <b>Italiano</b> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### Corregge la Z di un programma G-code con la mappa delle altezze del piano

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust-DEA584.svg" alt="Rust">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Version-0.2.6-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-functional-4CAF50.svg" alt="Maturity">
</p>

---

**Verifica di onestà - cosa funziona oggi:** una libreria Rust e un programma a riga di comando (`eh3d-autolevel`) con 381 test eseguiti su un computer: corregge la Z di un programma G-code con la mappa delle altezze del piano, spezzando i movimenti in tratti che seguono la superficie. Ha una finestra (compilata con `--features gui`) che apre un programma G-code e una mappa delle altezze, mostra il piano come maglia colorata con i percorsi livellati sopra ed esporta, la finestra è stata vista solo nell'immagine di questo README; non è stato provato su una macchina e non è stato verificato su una raccolta di file reali.

---

> **Stato di sicurezza:** questo programma non controlla alcuna macchina e non è un sistema di sicurezza. Ciò che produce deve essere controllato da una persona prima di eseguire qualsiasi cosa su una macchina; nulla di questo ha girato su hardware reale.


## 📋 In breve

| | |
|---|---|
| Versione | `0.2.6` |
| Maturità | Funzionale |
| Test | 381 |
| Stack tecnologico | Rust |
| Su hardware reale | Non provato: nulla di questo ha girato su una macchina |

**Vai a:** [Panoramica](#-panoramica) · [Architettura](#-architettura) · [Avvio rapido](#-avvio-rapido) · [Test](#-test) · [Struttura](#-struttura-del-repository) · [Correlati](#-progetti-correlati)

## 🚦 Stato del progetto

Ogni riga è una parte di questo repository e il semaforo dice a che punto è oggi. È scritta in base a ciò che il repository può mostrare (test, compilazioni, esecuzioni), non a ciò che è previsto.

🟢 Fatto e verificato · 🟡 Funziona, con limiti noti · 🟠 Fatto a metà o non ancora verificato · 🔴 Non fatto o non funzionante

| Area | Stato | Cosa significa qui |
|---|---|---|
| Nucleo | 🟡 | corregge la Z di un programma G-code con la mappa delle altezze del piano, spezzando i movimenti in tratti che seguono la superficie; provato su un computer con input normali e danneggiati, non con una raccolta di file reali. |
| Riga di comando | 🟡 | `eh3d-autolevel` esegue le stesse funzioni della libreria e stampa il risultato; ogni errore torna come messaggio e codice di uscita diverso da zero. |
| Test | 🟡 | 381 test passano (`cargo test`), con casi normali, casi limite e input danneggiati. Includono una simulazione a seme fisso di una sessione di tastatura con i guasti del nodo tastatore, con guasti iniettati e ripristino. |
| Sicurezza | 🟡 | Rust sicuro e semplice (`forbid(unsafe_code)`): nulla va in panico con i file ricevuti e un valore errato è un errore con il suo motivo; nessuna revisione indipendente. |
| Finestra | 🟠 | Scritta (egui, `--features gui`): aprire o trascinare un programma e una mappa delle altezze, simulare un piano, vedere il piano come maglia colorata e i percorsi livellati, zoom e spostamento, regolare il livellamento, esportare; la sua logica è testata, è stata vista solo nell'immagine di questo README. |
| Hardware reale | 🔴 | Non provato: nulla di questo è stato eseguito su una macchina. |
| Documentazione | 🟡 | README in otto lingue, il changelog e le due immagini disegnate da `docs/`. |

## 🎯 Panoramica

* **Il programma** (`src/gcode.rs`): un movimento di taglio (G1) è spezzato in tratti non più lunghi della lunghezza scelta e ogni tratto riceve la Z che la mappa dà per la sua fine; un movimento rapido (G0) è corretto solo se ha una Z. Lo zero della correzione è un punto di riferimento, dove è stata fissata la Z del lavoro. Lo zero della correzione è lo stesso di EH3D-ISOCAM: la profondità del programma più l'altezza della mappa nel punto meno la sua altezza dove è stato fissato lo zero di Z. Un programma che EH3D-ISOCAM ha già scritto seguendo una mappa di altezze è rifiutato, per non applicare la correzione due volte (`isocam-levelled = accept` lo accetta comunque).
* **La superficie** (`src/surface.rs`): bilineare (quella della mappa di EH3D-COMMON) o bicubica (Catmull-Rom), che passa per ogni punto misurato e segue meglio un piano curvo; fuori dalla griglia si usa l'altezza del bordo più vicino. `correct` conta i punti fuori dall'area misurata e avvisa, come quando il punto di riferimento è fuori da essa.
* **Ciò che è rifiutato**, con il numero di riga: distanze relative (G91, salvo con `relative-distances = convert`), pollici (G20, salvo con `inches = convert`), archi (G2, G3, salvo con `arcs = cut`), un movimento prima di qualsiasi G0 o G1, un numero che non lo è, una coordinata, scritta o corretta, oltre un milione di millimetri, un movimento che darebbe più di centomila tratti e una mappa con punti non misurati.
* **Riga di comando rigorosa:** un'opzione scritta male (`--powr`) o una parola in più è un errore che la nomina, non qualcosa da ignorare; altrimenti il programma farebbe la sua uscita con i valori predefiniti.
* **Mai livellato due volte:** il programma corretto inizia con una riga di commento (`(eh3d-autolevel VERSIONE map=HASH ref=X,Y metodo seg=N)`) che dice che è stato livellato e con quale mappa; un programma che la porta viene rifiutato con la sua riga, perché correggerlo di nuovo sommerebbe due volte la correzione del tavolo.
* **I codici che spostano l'origine sono rifiutati:** G10, G28, G30, G38, G43, G53, G92 e ogni altro codice G che non sia un semplice movimento né un'impostazione che lascia la posizione com'è fermano il programma con il numero di riga (prima diventavano movimenti verso Z0); una pausa (G4) e la riga `%` di inizio e fine programma passano invariate, e una mappa senza altezza finita viene rifiutata invece di scrivere `Z NaN`.
* **Una riga che non si può leggere per intero viene rifiutata:** un `*` che non è il checksum, una parola scritta due volte, due codici di movimento o del mandrino su una riga, una riga di parametro con altro dopo l'assegnazione e un carattere di controllo fermano il programma con il numero della riga.
* **`--dry-run`:** `apply` calcola il risultato e lo conta (movimenti, pezzi aggiunti, spostamento di Z) senza scrivere il file di uscita, che allora può essere omesso.
* **Un punto di riferimento fuori dall'area misurata non viene scritto:** quando `--ref` è fuori dalla mappa, ogni altezza del programma viene da una supposizione; `apply` non scrive nulla e dice a che distanza è; `--allow-reference-outside` scrive comunque, con l'avviso. `--dry-run` fallisce allo stesso modo senza l'opzione, e la finestra scrive solo se la sua casella per scrivere comunque è spuntata.

## 🧩 Ruolo in EH3D

EH3D-AUTOLEVEL è un programma della EH3D Fabrication Suite. Funziona come libreria e riga di comando e, compilato con `--features gui`, come finestra con l'aspetto comune agli altri programmi della suite. Legge e scrive file semplici, quindi può essere usato da solo o tra gli altri programmi.

## 🏛️ Architettura

<p align="center">
  <img src="images/architecture.svg" alt="Architettura di EH3D-AUTOLEVEL: chi lo usa, che cosa contiene e da che cosa dipende" width="100%">
</p>


Come si incastrano le parti di questo repository: chi lo usa, cosa contiene e da cosa dipende. L'immagine è disegnata da `docs/architecture.json` e verificata con il codice.

## 🖼️ Schermate

<p align="center">
  <img src="images/screens/autolevel-01-window.png" alt="La finestra con un programma e una mappa di altezze di esempio" width="100%">
</p>

<p align="center"><em>La finestra con un programma e una mappa di altezze di esempio: il piano colorato da basso ad alto, i punti misurati e il percorso del programma, con il riepilogo della mappa a sinistra.</em></p>

## ✨ Funzionalità

* **Libreria e riga di comando:** ogni comando di `eh3d-autolevel` è una funzione della libreria, così un altro programma della suite può chiamarla senza avviare un processo.
* **Test con input danneggiati:** i test forniscono anche file vuoti, spazzatura, numeri enormi e file tagliati, e nessuno può andare in panico.
* **Nessuna ipotesi:** un valore privo di senso è un errore che dice quale e perché, mai un risultato che sembra solo giusto.
* **Nessun codice unsafe:** `#![forbid(unsafe_code)]` nella libreria e nel programma.
* **File salvati con il segno UTF-8:** una mappa, un programma o un file di impostazioni (anche quello del collegamento al server, che ora ha il limite di dimensione degli altri) che inizia con il segno che alcuni editor di Windows scrivono viene letto come se il segno non ci fosse.
* **Le righe che non sono movimenti passano così come sono:** i comandi `$`, le assegnazioni `#` e i messaggi `M117` e `M118` sono scritti com'erano, il checksum di una riga numerata non è una parola, le parole di mandrino e refrigerante (`M3`-`M9`) di un movimento suddiviso vanno con il primo pezzo e quelle di fine (`M0`, `M1`, `M2`, `M30`) con l'ultimo, `--max-lines` (5000000 per impostazione predefinita) rifiuta un programma con più righe di uscita. Un movimento manuale (`$J=`), la ricerca dello zero macchina (`$H`) e ogni altro comando `$` che non sia di sola interrogazione (`$`, `$$`, `$#`, `$G`, `$I`, `$N`) vengono rifiutati con la loro riga, come una riga con un ritorno a capo nel mezzo; l'uscita di `apply` e di `stream --out` non è mai il programma né la mappa che vengono letti. Una riga che passa e il cui commento contiene `!`, `~` o `?`, che GRBL esegue subito, ferma `stream`; `apply` e la finestra scrivono il programma e avvisano con la prima riga di questo tipo (`realtime-character`). Le lettere accentate e gli altri caratteri fuori dall'ASCII sono ammessi in un commento e nelle righe che passano sono scritti come `_`, perché GRBL prende alcuni dei loro byte per comandi; fuori da un commento un carattere di questo tipo ferma `stream`.
* **Gli assi rotanti A, B e C sono interpolati:** quando un movimento di taglio è diviso in pezzi, le sue parole `A`, `B` e `C` vanno in linea retta dal valore che avevano a quello del movimento (sono modali e partono da 0), con gli stessi decimali di X, Y e Z; l'ultimo pezzo finisce esattamente sulla destinazione e la Z del piano viene ancora solo da X e Y. Un programma senza parole rotanti è scritto come prima.
* **Compensazione di Z per la rotazione dell'asse A:** con `a-axis-compensation = tilt` e `a-axis-radius-mm = r` (o `--a-compensation tilt --a-radius r`), allo Z di ogni movimento scritto si aggiunge `r * (1 - cos A)` dopo l'altezza del piano, con A in gradi come la lascia il movimento (interpolata pezzo per pezzo); il valore predefinito è `off`, che non cambia alcuna uscita, e un avviso sull'uscita degli errori dice quando è stata applicata. La formula è in `docs/a-axis-compensation.md`.
* **Gli assi B e C:** l'asse B (una rotazione attorno a Y) ha la stessa compensazione con il proprio raggio (`b-axis-compensation = tilt` e `b-axis-radius-mm` nel file, `--b-compensation` e `--b-radius`) e le due si sommano; l'asse C ruota attorno a Z, non cambia nessuna altezza e non ne ha bisogno (le sue parole sono riportate e interpolate come quelle di A e B). Una macchina simulata percorre il programma livellato e verifica la profondità sotto il piano; nulla è stato eseguito su una macchina con assi rotanti. **Un taglio prima di conoscere X e Y:** per impostazione predefinita un taglio (G1, G2, G3) che omette una X o una Y non ancora impostata dal programma è rifiutato, con il numero della riga; `unknown-axis = assume-zero` (`--unknown-axis assume-zero`) suppone che il programma parta da 0 su ogni asse.
* **Il programma livellato inizia con l'intestazione standard:** il generatore e la sua versione, le unità, il programma di origine con il suo SHA-256 e gli utensili, come righe di commento prima del segno; i test rileggono il risultato con il lettore della suite e non trovano alcun avviso, alcun movimento rapido nel materiale e alcun taglio con il mandrino fermo.
* **Letture dubbie, rugosità della mappa e punti non misurati:** `info` e `apply` mostrano un punto della mappa che legge più di `--spike MM` (o `spike-mm` nel file delle impostazioni, da 0 a 10 mm, 0,1 per impostazione predefinita, 0 per non controllare) sopra o sotto quanto danno i suoi vicini (una sonda che è scivolata, un truciolo sotto la punta), elencando solo il punto più lontano (un angolo sbagliato è giudicato dai due punti in linea accanto a esso); `apply` allora non scrive nulla a meno che si dia `--accept-doubtful` (o `doubtful-readings = accept`); `info` stampa inoltre l'area e la spaziatura della griglia, la rugosità (la distanza quadratica media dal piano più vicino) e i numeri dei punti non misurati. `--json` stampa il risultato di `info` o di `apply` come un unico oggetto JSON per altri programmi, e `demo-map` accetta `--noise MM`, `--seed N` e `--bad COL,RIGA,MM` per creare una mappa simulata con errori di lettura e un punto sbagliato, così da poter provare il controllo. Provato solo su un computer.
* **Mappe delle altezze dentro un progetto `.eh3d`** (`src/eh3dfile.rs`): `project save-map` conserva una mappa nella cartella `heightmaps/` del ramo `autolevel/` di un progetto già esistente, `project maps` le elenca e `project load-map` ne riscrive una in un file. Si scrive solo quel ramo, il file deve essere una mappa, una mappa con una lettura dubbia non viene conservata senza `--accept-doubtful`, un progetto conserva al massimo 64 mappe e una mappa non viene mai scritta sopra il progetto. `apply` controlla poi il file recuperato come ogni altra mappa.
* **Validazione, rapporti e tastatura simulata** (`src/report.rs`, `src/probe.rs`): `check` accetta una mappa (o tutte le mappe di un progetto) solo quando ogni punto è stato misurato e nessuna lettura è dubbia, altrimenti termina con 1, e scrive un rapporto nelle otto lingue (`--report`, `--json`). `apply`, `stream` e `info` accettano anche un progetto `.eh3d` come mappa (`--map-name` se ne contiene più di una) e `project remove-map` toglie una mappa. `probe-sim` misura il piano simulato punto per punto, riprova dove il tastatore non risponde bene, rimisura i punti dubbi e riprende una sessione interrotta (`--resume`). Tutto è simulato: nessun tastatore reale è stato letto.
* **Archi spezzati (disattivato per impostazione predefinita):** con `arcs = cut` nel file delle impostazioni (o `--arcs cut`) un arco (G2, G3 nel piano di X e Y, con I e J, con R o come cerchio completo) viene spezzato in tratti rettilinei le cui estremità stanno sulla circonferenza; `arc-tolerance-mm` (da 0,001 a 1 mm, 0,01 per impostazione predefinita; `--arc-tolerance`) è quanto un tratto può scostarsi dall'arco al massimo, un tratto non è mai più lungo del segmento, ogni tratto riceve la Z che la mappa dà per la sua estremità e la Z procede in linea retta lungo l'arco (un'elica). Un arco senza centro, con un raggio troppo piccolo o con una fine che non è sulla circonferenza viene rifiutato con il numero della riga. Provato solo su un computer.
* **Distanze relative, pollici e gli altri piani:** `relative-distances = convert` (`--relative convert`) trasforma G91 in distanze assolute e `inches = convert` (`--inches convert`) trasforma G20 in millimetri (almeno 5 decimali); un programma convertito dà esattamente la stessa uscita dello stesso programma scritto in millimetri assoluti, e una distanza relativa di un asse che il programma non ha ancora impostato è rifiutata. Entrambe sono disattivate per impostazione predefinita. Con `arcs = cut` si tagliano anche gli archi di G18 (scostamenti K e I) e G19 (J e K). Un programma con commenti in Latin-1 viene letto, e quei caratteri sono scritti come `_`. La finestra apre anche un progetto `.eh3d` come mappa delle altezze e chiede quale quando ne contiene più di una. Provato solo al computer.
* **La correzione durante l'invio del programma:** `eh3d-autolevel stream MAP.txt IN.nc` fa passare il programma da un emettitore che lo livella riga per riga, come farebbe un programma di invio, verso una macchina simulata. Si ferma, con il mandrino spento e l'utensile sollevato, ed esce con il codice 1 quando una riga esce dall'area misurata di più di `stream-outside-mm`, scenderebbe sotto `stream-min-z-mm`, riceve una correzione di Z oltre `stream-max-shift-mm` o non può essere livellata; di quella riga non viene inviato nulla. I limiti e `stream-safe-z-mm` sono chiavi del file delle impostazioni con valori predefiniti prudenti. Non viene inviato nulla a una macchina reale e il programma di invio della suite non lo chiama ancora. Anche un invio che arriva alla fine è non conclusivo, e termina con 1, quando il programma non ha movimenti: non è superato. Un punto di riferimento fuori dall'area misurata viene rifiutato prima di inviare qualsiasi cosa: `stream` esce con 1 e non conserva nulla (`--out` non viene scritto e `--json` non stampa alcun rapporto), a meno che non sia data `--allow-reference-outside`; con essa l'esecuzione prosegue ed è non conclusiva, con 1. Una coordinata corretta oltre 1000000 mm ferma l'invio con il numero della sua riga. `inconclusive-exit-zero = yes` nel file delle impostazioni chiude con 0 un'esecuzione di questo tipo, e l'output lo dice ancora.
* **Protezioni del percorso e dei file:** un movimento rapido (G0) che attraverserebbe il piano è rifiutato con la sua riga, come le chiamate a sottoprogrammi (M97, M98, O) e un arco la cui fine si scosta di oltre 0,05 mm dal cerchio; una rotazione solo di A o B prende la Z del nuovo angolo quando la compensazione è attiva. `stream` rifiuta una mappa con letture dubbie come `apply`, e ciò che `--out` conserva porta il contrassegno e non viene mai livellato due volte. La finestra dice quanti punti sono fuori dall'area misurata, contrassegna un programma fatto con una mappa simulata e chiede prima di sostituire un file non suo. `check` dice quali punti una mappa piccola non può giudicare. Provato solo su un computer.
* **La posizione iniziale:** `--start X,Y,Z` o `--start-report FILE` (un rapporto di stato di GRBL salvato o la risposta a `M114` di Marlin, letti con i lettori del crate dei controller della suite) dice dove si trova l'utensile all'inizio del programma, invece di supporre 0 su ogni asse; la Z che una macchina riporta contiene già la correzione del piano, quindi la Z propria del programma si ricava da essa. Una macchina in movimento o in allarme, o un rapporto senza lo scostamento di lavoro, non dà una posizione. Provato contro il GRBL simulato della suite, non contro una macchina reale.

## 🔒 Sicurezza e protezione

| Minaccia | Difesa |
|---|---|
| Un file danneggiato, tagliato o vuoto | nessun panico: i test tagliano un input valido in ogni posizione e forniscono spazzatura |
| Un numero privo di senso (negativo, non finito, assurdamente grande) | rifiutato con un errore che nomina il valore; nulla viene arrotondato in qualcosa di plausibile |
| Uso non sicuro della memoria | Rust sicuro e semplice con `forbid(unsafe_code)` |

**Cosa non è difeso:** un risultato prodotto senza errori non è un risultato verificato. Nulla qui conosce i limiti di una macchina e il programma non ha avuto revisione indipendente. Segnalate una vulnerabilità in privato (vedi [SECURITY.md](SECURITY.md)).

## 🔌 Interfacce

La libreria è `eh3d_autolevel` (`use eh3d_autolevel::...`); la riga di comando è `eh3d-autolevel`. I comandi sono questi; ciascuno stampa il risultato sull'output standard e segnala un errore sull'output di errore con un codice di uscita diverso da zero. Nulla passa dalla rete se non si chiede la modalità server (vedi Configurazione).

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

## ⚙️ Configurazione

Un piccolo file di impostazioni (`chiave = valore`, uno per riga, `#` inizia un commento) contiene ciò che vale la pena regolare; ha molte chiavi (`eh3d-autolevel config` le elenca tutte), tra cui `decimals`, con quanti decimali si scrivono X, Y e Z nel programma livellato (3 per impostazione predefinita, da 1 a 6), e `max-lines`, il massimo di righe del programma livellato (5000000 per impostazione predefinita, da 1 a 100000000). `eh3d-autolevel config` stampa il file con ogni valore predefinito (`examples/autolevel.cfg` è quel file), `--config FILE` ne legge uno e `--decimals N` e `--max-lines N` danno le stesse chiavi sulla riga di comando e prevalgono sul file. Un valore senza senso è un errore che indica la sua riga. Il resto si passa come argomenti della riga di comando (vedi Interfacce) e ogni valore predefinito è scritto nella guida del comando (`eh3d-autolevel help`). I limiti fissi sono costanti con nome nel codice, coperte da test. `warn-shift-mm` è la correzione di Z, in mm, oltre la quale `apply` mostra un avviso sull'uscita degli errori (0 per impostazione predefinita: nessun avviso; da 0,001 a 100); `--warn-shift MM` la indica da riga di comando e prevale sul file, e il programma corretto viene scritto comunque. `a-axis-compensation` (`off` o `tilt`, `off` per impostazione predefinita; `--a-compensation`) e `a-axis-radius-mm` (la distanza in mm dall'asse A al taglio, da -1000 a 1000 e diversa da 0 con `tilt`; `--a-radius`) aggiungono a Z la correzione che porta la rotazione dell'asse A (vedi `docs/a-axis-compensation.md`); le opzioni prevalgono sul file. `spike-mm` è di quanto, in mm, un punto della mappa può leggere diversamente da ciò che danno i suoi vicini prima che `apply` e `info` lo mostrino come lettura dubbia (0,1 per impostazione predefinita, da 0 a 10; 0 non controlla); `--spike MM` lo dà sulla riga di comando e prevale sul file. `arcs` (`refuse` o `cut`, `refuse` per impostazione predefinita; `--arcs`) e `arc-tolerance-mm` (da 0,001 a 1, 0,01 per impostazione predefinita; `--arc-tolerance`) dicono se un arco viene spezzato e di quanto un tratto può scostarsene; `stream-min-z-mm` (-10 per impostazione predefinita), `stream-max-shift-mm` (2 per impostazione predefinita, 0 senza limite), `stream-outside-mm` (0 per impostazione predefinita) e `stream-safe-z-mm` (5 per impostazione predefinita) sono i limiti dell'emettitore di `stream`. `apply` non scrive nulla anche, e una prova a vuoto fallisce, quando la correzione di Z supera `apply-max-shift-mm` in un verso o nell'altro (2 mm per impostazione predefinita, 0 per nessun limite, da 0,001 a 100; `--max-shift MM`) o una Z corretta scende sotto `apply-min-z-mm` (-10 mm per impostazione predefinita, da -1000 a 0; `--min-z MM`): una lettura sbagliata di millimetri pianterebbe l'utensile nella piastra. `doubtful-readings` (`refuse` per impostazione predefinita, o `accept`; `--accept-doubtful`) dice se una mappa con letture dubbie viene scritta comunque. `apply` avvisa quando il programma esce dall'area misurata e non scrive nulla, e la prova a secco fallisce, quando ne esce di più di `apply-outside-mm` (1 mm per impostazione predefinita, da 0 a 100; `--max-outside MM`). La finestra applica le stesse chiavi quando vi si trascina un file di impostazioni che termina in `.cfg` o lo si passa con i file da aprire.

**Modalità server.** `apply --to-server` conserva sul server EH3D, come artefatto, il programma corretto, con la mappa, il metodo e le cifre dell'esecuzione, `info --json --to-server` conserva il JSON della mappa e `demo-map --to-server` la mappa appena scritta, così gli altri programmi della suite (anche ISOCAM legge la mappa delle altezze) li trovano lì. Il collegamento è l'unico client della suite (`eh3d-serverclient` di EH3D-COMMON) e le sue chiavi stanno nel file delle impostazioni: `server_address` (`host:port`; vuoto significa spento), `server_token` (solo scrittura, mai mostrato), `server_machine`, `server_timeout_s` (da 1 a 120, 15 predefinito), `server_retries` (da 0 a 5, 2 predefinito), `server_mdns` (`off` predefinito) e `server_max_answer_mib` (da 1 a 256, 8 predefinito). I rifiuti del server vengono spiegati dal loro codice nella lingua del sistema. `eh3d-autolevel server status --config FILE` mostra le impostazioni (il token come `***`) e la risposta del server. Senza indirizzo non viene inviato nulla e il lavoro locale non dipende mai dal server.

## 🚀 Avvio rapido

Serve una toolchain Rust stabile (1.88 o più recente).

```bash
cargo build --release
cargo test
cargo run --release -- info examples/table.txt
cargo run --release --features gui   # the window
cargo run --release --features gui -- --shot screen.png examples/sample.nc   # a picture of the window
```

Per fare un'immagine della finestra senza aprirla a mano, eseguila con `--shot FILE.png` (anche `--size WxH`, `--theme forge|dark|light`, `--wait N`, `--lang CODE`, `--open FILE`, `--replace`): si apre con quella dimensione, salva il PNG, non conserva impostazioni e si chiude da sola (codice di uscita 0 se il file è stato scritto, 1 se no, 2 per argomenti errati).

## 🧪 Test

La suite ha 381 test (`cargo test`, eseguiti su Windows e Linux nella CI). Verificano i casi normali, i casi limite e gli input danneggiati: file vuoti, spazzatura e file tagliati non causano mai un panico. La CI esegue anche `cargo fmt --check`, `cargo clippy` con gli avvisi come errori e `python -I tools/ci_validate.py`.

## 🏗️ Compilazione e rilascio

La versione sta in `Cargo.toml` e in `eh3d.project.json`; ogni versione ha la sua voce in [CHANGELOG.md](CHANGELOG.md). `build.bat` / `build.sh` compilano il programma, `test.bat` / `test.sh` eseguono i test e `run.bat` / `run.sh` lo eseguono con un esempio. Le versioni sono pubblicate su GitHub.

### Download

Ogni versione contiene il programma con la sua finestra per Windows (64 e 32 bit), Linux (64 bit) e macOS (Apple silicon e Intel), come `<nome>-<versione>-<sistema>.zip` (Windows) o `.tar.gz` con il programma, la licenza, il leggimi, l'icona e gli esempi. I file sono costruiti da GitHub Actions, elencati con il loro SHA-256 in `eh3d-release.json` e firmati con la chiave di EH3D. Per controllare un download, confronta il suo hash con il file `.sha256` accanto ad esso (`sha256sum -c`) e verifica la firma con il file `.sig` accanto ad esso (`ssh-keygen -Y verify`). Ogni versione ha anche un file `SHA256SUMS` con lo SHA-256 di tutti i suoi file (`sha256sum -c --ignore-missing SHA256SUMS`); le versioni pubblicate prima dell'aggiunta di questo file non lo hanno.

## 📂 Struttura del repository

<p align="center">
  <img src="images/repository-structure.svg" alt="Struttura del repository EH3D-AUTOLEVEL" width="100%">
</p>

<details>
<summary>Versione testuale dell'albero</summary>

```text
EH3D-AUTOLEVEL/
├── src/
│   ├── lib.rs                                   la libreria: ciò che usa ogni comando
│   ├── main.rs                                  la riga di comando
│   ├── cli_args.rs                              gli argomenti della riga di comando, lo stesso file in ogni piccola utilità
│   ├── config.rs                                il file delle impostazioni: i decimali e il limite di righe del programma
│   ├── gcode.rs                                 una parte della logica
│   ├── arcs.rs                                  archi (G2, G3) spezzati in tratti rettilinei entro una tolleranza
│   ├── stream.rs                                l'emettitore che livella riga per riga, i suoi limiti e una macchina simulata
│   ├── start.rs                                 la posizione iniziale, letta da un controller o da un rapporto salvato
│   ├── surface.rs                               una parte della logica
│   ├── gui.rs                                   la finestra (egui, con la funzione gui): disegna lo stato e inoltra ciò che fa la persona
│   ├── lang.rs                                  le parole della finestra nelle otto lingue
│   ├── window.rs                                lo stato della finestra senza schermo: programma, mappa, impostazioni ed esportazione
│   ├── apply_limits.rs                          i limiti che `apply` rispetta prima di scrivere un programma livellato: la correzione massima di Z
│   ├── eh3dfile.rs                              il progetto .eh3d: le mappe di altezza di un piano conservate nel ramo autolevel/
│   ├── probe.rs                                 la sessione di tastatura e il suo tastatore simulato
│   ├── report.rs                                la validazione di una mappa e il suo rapporto
│   └── server.rs                                la modalità server: il risultato del programma conservato sul server EH3D come artefatto
├── tests/
│   ├── fuzz.rs                                  test con seme fisso: file danneggiati, tagli e numeri strani
│   ├── a_axis.rs                                test della correzione di Z per l'asse A, delle sue chiavi e opzioni
│   ├── arcs.rs                                  test del taglio degli archi, della loro tolleranza e delle impostazioni
│   ├── convert.rs                               test di G91/G20, dei piani G18/G19, del Latin-1 e dei progetti
│   ├── streaming.rs                             test dell'emettitore: l'arresto sicuro, i limiti e il comando con il codice 1
│   ├── start_pos.rs                             test della posizione iniziale letta da una macchina simulata e da rapporti
│   ├── rotary_axes.rs                           test degli assi B e C e della macchina simulata che controlla la profondità
│   ├── autolevel.rs                             test della libreria e della riga di comando
│   ├── decimals.rs                              test dei decimali delle coordinate e del file delle impostazioni
│   ├── dry_run.rs                               test di --dry-run: conta lo stesso e non scrive nulla
│   ├── rotary.rs                                test dell'interpolazione di A, B e C e del limite di righe del file delle impostazioni
│   ├── readme.rs                                test che eseguono ciò che promettono il README e gli script run
│   ├── strict.rs                                test del contrassegno di un programma livellato e della riga di comando rigorosa
│   ├── window_cli.rs                            test che una compilazione senza la funzione gui resti una riga di comando
│   ├── warn_shift.rs                            test dell'avviso per una correzione di Z oltre un limite e della sua chiave delle impostazioni
│   ├── reqs.rs                                  test del registro dei requisiti
│   ├── zero.rs                                  lo zero comune con ISOCAM e nessun secondo livellamento
│   ├── apply_limits.rs                          test dei limiti di `apply`: una sonda scivolata e una Z che si sposta troppo
│   ├── behaviour.rs                             test al limite esatto di ogni regola: parole di G-code, coordinate, l'asse A
│   ├── edge_cases.rs                            test di casi limite: una mappa senza larghezza o altezza, altezze enormi, programmi strani
│   ├── generated_gcode.rs                       test che rileggono il G-code scritto e lo percorrono in modo rigoroso
│   ├── map_checks.rs                            test dei controlli della mappa di altezza: letture dubbie, rugosità
│   ├── more.rs                                  altri test: il marchio di un programma livellato e la superficie bicubica
│   ├── outside.rs                               test che un programma fuori dall'area misurata sia contato e segnalato
│   ├── private_corpus.rs                        test dei lettori su una raccolta privata di file di esempio
│   ├── probe_session.rs                         test di una sessione di sondaggio contro un gemello del nodo sonda, con i suoi guasti
│   ├── project_maps.rs                          test delle mappe di altezza in un progetto `.eh3d`: solo in autolevel/, controllate
│   ├── map_reports.rs                           test di `check`, del suo rapporto e delle mappe di un progetto usate dai comandi
│   ├── sim_probing.rs                           test della sessione di tastatura simulata e di `probe-sim`
│   ├── read_limit.rs                            test del limite di dimensione dei file letti dalla riga di comando
│   ├── stream_reference.rs                      test che `stream` rifiuti un punto di riferimento fuori dall'area misurata
│   └── unknown_axis.rs                          test di un movimento che omette un asse non ancora impostato: preso come 0 o rifiutato
├── examples/
│   ├── autolevel.cfg                            il file delle impostazioni con ogni impostazione e il suo valore predefinito
│   ├── sample.nc                                un esempio per provare il programma
│   └── table.txt                                un esempio per provare il programma
├── docs/
│   ├── NOT_YET.md                               buone idee fuori da questa versione, con il perché e il quando
│   ├── REQUIREMENTS.md                          il registro dei requisiti: stato, evidenza e test di ciascuno
│   ├── SCOPE.md                                 a cosa serve, cosa non farà e cosa non decide mai
│   ├── STATUS.md                                cosa esiste, cosa manca e cosa è ancora aperto
│   ├── THREAT_MODEL.md                          il modello delle minacce: cosa si protegge, di cosa non ci si fida
│   ├── a-axis-compensation.md                   la formula della correzione di Z per la rotazione dell'asse A, con valori calcolati
│   ├── architecture.json                        dati dell'immagine di Architettura
│   ├── structure.json                           dati dell'immagine di Struttura
│   └── THIRD_PARTY_NOTICES                      gli avvisi di terze parti: i crate con cui è costruito il programma e le loro licenze
├── tools/                                       controllo della CI e del README e strumenti per le immagini
├── images/                                      banner e le immagini di Architettura e Struttura del repository
├── .github/                                     workflow di CI e di rilascio, modelli di issue e pull request
├── eh3d.project.json                            manifesto: versione, ruolo, maturità e comando di compilazione
├── Cargo.toml Cargo.lock                        il workspace e le sue dipendenze bloccate
├── rust-toolchain.toml                          la toolchain Rust fissata
├── CHANGELOG.md                                 cosa è cambiato in ogni versione
├── AGENTS.md                                    le regole per chi modifica il repository
├── SECURITY.md SUPPORT.md                       come segnalare una vulnerabilità e dove chiedere
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   come contribuire, codice di condotta e licenza
```

</details>

## 🗺️ Roadmap e limiti noti

**Limiti noti oggi**

* La finestra non è ancora stata vista su uno schermo e non può misurare un piano: la mappa si apre da un file o si simula.
* Non è stato provato su una macchina né con una raccolta di file reali e non ha avuto revisione indipendente.
* Gli archi sono rifiutati finché `arcs = cut` non li spezza, si presume che il programma inizi a X0 Y0 Z0 finché la posizione iniziale non è data, l'emettitore è provato solo contro una macchina simulata e la mappa viene dalla sonda della suite o da un piano simulato, non da una misura reale.

**Prossimi passi**

* Far chiamare l'emettitore dal programma di invio della suite, leggere la posizione iniziale da una macchina reale, archi nei piani X–Z e Y–Z e archi conservati come archi.
* Vedere la finestra su uno schermo e finirla.
* Provarlo con file reali e con gli altri programmi della suite.

## 🌍 Lingue

Il README e i testi esistono in inglese, spagnolo, francese, italiano, tedesco, cinese, giapponese e portoghese europeo.

## 🔗 Progetti correlati

* [EH3D-COMMON](https://github.com/JuanenRac/EH3D-COMMON): il contenitore di progetto e i tipi condivisi della suite
* [EH3D-PHOENIX-CNC](https://github.com/JuanenRac/EH3D-PHOENIX-CNC): il programma di controllo della macchina
* [EH3D-ISOCAM](https://github.com/JuanenRac/EH3D-ISOCAM): la fresatura di isolamento del rame
* [EH3D-ROUTEPRO](https://github.com/JuanenRac/EH3D-ROUTEPRO): il programma di fresatura del contorno
* [EH3D-CAM-DEBUGGER](https://github.com/JuanenRac/EH3D-CAM-DEBUGGER): il controllo del G-code prima che arrivi a una macchina

## 📚 Documentazione

* [Changelog](CHANGELOG.md)
* [Ambito](docs/SCOPE.md): a cosa serve il programma, cosa non farà e cosa non decide mai.
* [Requisiti](docs/REQUIREMENTS.md): il registro delle capacità, lo stato di ciascuna e il test che la mostra.
* [Stato](docs/STATUS.md): cosa esiste, cosa manca e cosa è ancora aperto.
* [Modello delle minacce](docs/THREAT_MODEL.md): cosa protegge il programma, di cosa non si fida e cosa resta aperto.
* [Non ancora](docs/NOT_YET.md): buone idee lasciate fuori da questa versione.
* [Regole per modificare il repository](AGENTS.md): le regole per chi modifica il repository.
* [Dati di architettura e struttura](docs/architecture.json): i dati da cui si disegnano le due immagini.
* [Avvisi di terze parti](docs/THIRD_PARTY_NOTICES): i crate con cui è costruito il programma, le loro licenze e le note di copyright.

## 🤝 Contribuire e comunità

* Prima di una pull request eseguite `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` e `python -I tools/ci_validate.py`: tutto deve passare. Vedi [CONTRIBUTING.md](CONTRIBUTING.md) e il [codice di condotta](CODE_OF_CONDUCT.md).
* Il README esiste in otto lingue: una modifica al testo si fa in tutti e otto i file, e le due immagini sono disegnate da `docs/architecture.json` e `docs/structure.json` con `tools/make_architecture.py` e `tools/make_structure.py`.
* Segnalate una vulnerabilità in privato: [SECURITY.md](SECURITY.md). Domande, idee e segnalazioni: electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTORE

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENZA

Software: GPL-3.0-or-later. Vedi [LICENSE](LICENSE). I progetti hardware della suite usano la CERN OHL-S.
