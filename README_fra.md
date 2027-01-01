<!-- =============================================================================
EH3D-AUTOLEVEL
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_BANNER.svg" alt="EH3D-AUTOLEVEL banner" width="100%">
</p>

# <img src="images/brand/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-AUTOLEVEL
<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | 🇫🇷 <b>Français</b> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### Corrige le Z d'un programme G-code avec la carte de hauteurs de la table

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust-DEA584.svg" alt="Rust">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Version-0.2.6-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-functional-4CAF50.svg" alt="Maturity">
</p>

---

**Vérification d'honnêteté - ce qui fonctionne aujourd'hui :** une bibliothèque Rust et un programme en ligne de commande (`eh3d-autolevel`) avec 381 tests exécutés sur un ordinateur : corrige le Z d'un programme G-code avec la carte de hauteurs de la table, en coupant les mouvements en morceaux qui suivent la surface. Il a une fenêtre (compilée avec `--features gui`) qui ouvre un programme G-code et une carte de hauteurs, montre la table en maillage coloré avec les trajets nivelés dessus et exporte, la fenêtre n'a été vue que sur l'image de ce README ; n'a pas été essayé sur une machine et n'a pas été vérifié sur une collection de fichiers réels.

---

> **État de sécurité :** ce programme ne commande aucune machine et n'est pas un système de sécurité. Ce qu'il produit doit être vérifié par une personne avant tout essai sur une machine ; rien ici n'a fonctionné sur du matériel réel.


## 📋 En un coup d'œil

| | |
|---|---|
| Version | `0.2.6` |
| Maturité | Fonctionnel |
| Tests | 381 |
| Pile technique | Rust |
| Sur du matériel réel | Non essayé : rien ici n'a fonctionné sur une machine |

**Aller à  :** [Présentation](#-présentation) · [Architecture](#-architecture) · [Démarrage rapide](#-démarrage-rapide) · [Tests](#-tests) · [Structure](#-structure-du-dépôt) · [Liés](#-projets-liés)

## 🚦 État du projet

Chaque ligne est une partie de ce dépôt et le feu dit où elle en est aujourd'hui. Elle est écrite d'après ce que le dépôt peut montrer (tests, compilations, exécutions), pas d'après ce qui est prévu.

🟢 Fait et vérifié · 🟡 Fonctionne, avec des limites connues · 🟠 À moitié fait ou pas encore vérifié · 🔴 Pas fait ou ne fonctionne pas

| Domaine | État | Ce que cela veut dire ici |
|---|---|---|
| Cœur | 🟡 | corrige le Z d'un programme G-code avec la carte de hauteurs de la table, en coupant les mouvements en morceaux qui suivent la surface ; testé sur un ordinateur avec des entrées normales et abîmées, pas avec une collection de fichiers réels. |
| Ligne de commande | 🟡 | `eh3d-autolevel` exécute les mêmes fonctions que la bibliothèque et affiche le résultat ; chaque erreur revient sous forme de message et de code de sortie non nul. |
| Tests | 🟡 | 381 tests passent (`cargo test`), avec des cas normaux, des cas limites et des entrées abîmées. Elles incluent une simulation à graine fixe de une session de palpage avec les pannes du nœud palpeur, avec pannes injectées et reprise. |
| Sécurité | 🟡 | Rust sûr et simple (`forbid(unsafe_code)`) : rien ne panique sur les fichiers reçus et une mauvaise valeur est une erreur avec sa raison ; pas de revue indépendante. |
| Fenêtre | 🟠 | Écrite (egui, `--features gui`) : ouvrir ou déposer un programme et une carte de hauteurs, simuler une table, voir la table en maillage coloré et les trajets nivelés, zoom et déplacement, régler le nivellement, exporter ; sa logique est testée, elle n'a été vue que sur l'image de ce README. |
| Matériel réel | 🔴 | Non essayé : rien ici n'a été exécuté sur une machine. |
| Documentation | 🟡 | README en huit langues, le journal des modifications et les deux images dessinées depuis `docs/`. |

## 🎯 Présentation

* **Le programme** (`src/gcode.rs`) : un mouvement de coupe (G1) est coupé en morceaux d'au plus la longueur choisie et chaque morceau reçoit le Z que donne la carte pour sa fin ; un mouvement rapide (G0) n'est corrigé que s'il a un Z. Le zéro de la correction est un point de référence, celui où le Z du travail a été fixé. Le zéro de la correction est le même que dans EH3D-ISOCAM : la profondeur du programme plus la hauteur de la carte au point moins sa hauteur là où le zéro de Z a été réglé. Un programme qu'EH3D-ISOCAM a déjà écrit en suivant une carte de hauteurs est refusé, pour ne pas appliquer la correction deux fois (`isocam-levelled = accept` l'accepte quand même).
* **La surface** (`src/surface.rs`) : bilinéaire (celle de la carte d'EH3D-COMMON) ou bicubique (Catmull-Rom), qui passe par chaque point mesuré et suit mieux une table courbe ; hors de la grille, la hauteur du bord le plus proche est utilisée. `correct` compte les points hors de la zone mesurée et avertit, de même quand le point de référence est hors de celle-ci.
* **Ce qui est refusé**, avec le numéro de ligne : distances relatives (G91, sauf avec `relative-distances = convert`), pouces (G20, sauf avec `inches = convert`), arcs (G2, G3, sauf avec `arcs = cut`), un mouvement avant tout G0 ou G1, un nombre qui n'en est pas un, une coordonnée, écrite ou corrigée, au-delà d'un million de millimètres, un mouvement qui donnerait plus de cent mille morceaux et une carte aux points non mesurés.
* **Ligne de commande stricte :** une option mal écrite (`--powr`) ou un mot en trop est une erreur qui la nomme, et non quelque chose d'ignoré ; sinon le programme ferait sa sortie avec les valeurs par défaut.
* **Jamais nivelé deux fois :** le programme corrigé commence par une ligne de commentaire (`(eh3d-autolevel VERSION map=HASH ref=X,Y méthode seg=N)`) qui dit qu'il a été nivelé et avec quelle carte ; un programme qui la porte est refusé avec sa ligne, car le corriger à nouveau ajouterait deux fois la correction de la table.
* **Les codes qui déplacent l'origine sont refusés :** G10, G28, G30, G38, G43, G53, G92 et tout autre code G qui n'est ni un simple mouvement ni un réglage laissant la position inchangée arrêtent le programme avec le numéro de la ligne (ils étaient transformés en mouvements vers Z0) ; une temporisation (G4) et la ligne `%` du début et de la fin d'un programme passent telles quelles, et une carte sans hauteur finie est refusée au lieu d'écrire `Z NaN`.
* **Une ligne qui ne peut pas être lue en entier est refusée :** un `*` qui n'est pas la somme de contrôle, un mot écrit deux fois, deux codes de mouvement ou de broche sur une ligne, une ligne de paramètre avec autre chose après l'affectation et un caractère de contrôle arrêtent le programme avec le numéro de la ligne.
* **`--dry-run` :** `apply` calcule le résultat et le compte (mouvements, morceaux ajoutés, décalage de Z) sans écrire le fichier de sortie, qui peut alors être omis.
* **Un point de référence hors de la zone mesurée n'est pas écrit :** quand `--ref` est hors de la carte, toutes les hauteurs du programme viennent d'une supposition ; `apply` n'écrit alors rien et dit la distance ; `--allow-reference-outside` l'écrit quand même, avec l'avertissement. `--dry-run` échoue de la même façon sans l'option, et la fenêtre n'écrit que si sa case pour écrire quand même est cochée.

## 🧩 Rôle dans EH3D

EH3D-AUTOLEVEL est un programme de l'EH3D Fabrication Suite. Il fonctionne comme bibliothèque et ligne de commande et, compilé avec `--features gui`, comme fenêtre avec l'aspect commun aux autres programmes de la suite. Il lit et écrit des fichiers simples et peut donc s'utiliser seul ou entre les autres programmes.

## 🏛️ Architecture

<p align="center">
  <img src="images/architecture.svg" alt="Architecture de EH3D-AUTOLEVEL : qui l'utilise, ce qu'il contient et de quoi il dépend" width="100%">
</p>


Comment les parties de ce dépôt s'articulent : qui l'utilise, ce qu'il contient et de quoi il dépend. L'image est dessinée depuis `docs/architecture.json` et vérifiée avec le code.

## 🖼️ Captures d'écran

<p align="center">
  <img src="images/screens/autolevel-01-window.png" alt="La fenêtre avec un programme et une carte de hauteurs d'exemple" width="100%">
</p>

<p align="center"><em>La fenêtre avec un programme et une carte de hauteurs d'exemple : la table colorée du bas au haut, les points mesurés et le tracé du programme, avec le résumé de la carte à gauche.</em></p>

## ✨ Fonctionnalités

* **Une bibliothèque et une ligne de commande :** chaque commande de `eh3d-autolevel` est une fonction de la bibliothèque ; un autre programme de la suite peut l'appeler sans lancer de processus.
* **Tests avec entrées abîmées :** les tests fournissent aussi des fichiers vides, du bruit, des nombres énormes et des fichiers coupés, et aucun ne doit paniquer.
* **Sans deviner :** une valeur absurde est une erreur qui dit laquelle et pourquoi, jamais un résultat qui n'en a que l'air.
* **Pas de code unsafe :** `#![forbid(unsafe_code)]` dans la bibliothèque et le programme.
* **Fichiers enregistrés avec la marque UTF-8 :** une carte, un programme ou un fichier de réglages (celui de la liaison avec le serveur aussi, qui a maintenant la limite de taille des autres) qui commence par la marque que certains éditeurs Windows écrivent est lu comme si la marque n'était pas là.
* **Les lignes qui ne sont pas des déplacements passent telles quelles :** les commandes `$`, les affectations `#` et les messages `M117` et `M118` sont écrits comme ils sont, la somme de contrôle d'une ligne numérotée n'est pas un mot, les mots de broche et d'arrosage (`M3` à `M9`) d'un déplacement découpé vont avec son premier morceau et les mots de fin (`M0`, `M1`, `M2`, `M30`) avec le dernier, et `--max-lines` (5000000 par défaut) refuse un programme qui aurait plus de lignes de sortie. Un déplacement manuel (`$J=`), la prise d'origine (`$H`) et toute autre commande `$` qui n'est pas une simple question (`$`, `$$`, `$#`, `$G`, `$I`, `$N`) sont refusés avec leur ligne, comme une ligne avec un retour chariot au milieu ; la sortie de `apply` et de `stream --out` n'est jamais le programme ni la carte qui sont lus. Une ligne reprise dont le commentaire contient `!`, `~` ou `?`, que GRBL exécute aussitôt, arrête `stream` ; `apply` et la fenêtre écrivent le programme et avertissent avec la première ligne de ce genre (`realtime-character`). Les lettres accentuées et les autres caractères hors ASCII sont admis dans un commentaire et les lignes reprises les portent sous la forme `_`, car GRBL prend certains de leurs octets pour des commandes ; hors d'un commentaire, un tel caractère arrête `stream`.
* **Les axes rotatifs A, B et C sont interpolés :** quand un déplacement de coupe est découpé en morceaux, ses mots `A`, `B` et `C` vont en ligne droite de la valeur qu'ils avaient à celle du déplacement (ils sont modaux et partent de 0), avec les mêmes décimales que X, Y et Z ; le dernier morceau finit exactement sur la cible, et le Z de la table vient toujours de X et Y seulement. Un programme sans mot rotatif est écrit comme avant.
* **Compensation de Z pour la rotation de l'axe A :** avec `a-axis-compensation = tilt` et `a-axis-radius-mm = r` (ou `--a-compensation tilt --a-radius r`), le Z de chaque déplacement écrit reçoit `r * (1 - cos A)` après la hauteur de la table, avec A en degrés tel que le déplacement le laisse (interpolé morceau par morceau) ; la valeur par défaut est `off`, qui ne change aucune sortie, et un avis sur la sortie d'erreur indique quand elle a été appliquée. La formule est dans `docs/a-axis-compensation.md`.
* **Les axes B et C :** l'axe B (une rotation autour de Y) a la même compensation avec son propre rayon (`b-axis-compensation = tilt` et `b-axis-radius-mm` dans le fichier, `--b-compensation` et `--b-radius`) et les deux s'additionnent ; l'axe C tourne autour de Z, ne change aucune hauteur et n'en a pas besoin (ses mots sont reportés et interpolés comme ceux de A et B). Une machine simulée parcourt le programme nivelé et vérifie la profondeur sous la table ; rien n'a tourné sur une machine à axes rotatifs. **Une coupe avant que X et Y soient connus :** par défaut, une coupe (G1, G2, G3) qui omet un X ou un Y que le programme n'a pas encore fixé est refusée, avec le numéro de la ligne ; `unknown-axis = assume-zero` (`--unknown-axis assume-zero`) suppose que le programme démarre à 0 sur chaque axe.
* **Le programme nivelé commence par l'en-tête standard :** le générateur et sa version, les unités, le programme d'origine avec son SHA-256 et les outils, en lignes de commentaire avant la marque ; les tests relisent le résultat avec le lecteur de la suite et ne trouvent ni avertissement, ni déplacement rapide dans la matière, ni coupe avec la broche arrêtée.
* **Mesures douteuses, rugosité de la carte et points non mesurés :** `info` et `apply` montrent un point de la carte qui lit plus de `--spike MM` (ou `spike-mm` dans le fichier de réglages, de 0 à 10 mm, 0,1 par défaut, 0 pour ne pas vérifier) au-dessus ou au-dessous de ce que donnent ses voisins (une sonde qui a glissé, un copeau sous la pointe), en ne listant que le point le plus écarté (un coin mauvais est jugé par les deux points alignés à côté de lui) ; `apply` n'écrit alors rien sauf si `--accept-doubtful` (ou `doubtful-readings = accept`) est donné ; `info` affiche aussi la surface et l'espacement de la grille, la rugosité (la distance quadratique moyenne au plan le plus proche) et les numéros des points non mesurés. `--json` affiche le résultat de `info` ou de `apply` sous la forme d'un seul objet JSON pour d'autres programmes, et `demo-map` accepte `--noise MM`, `--seed N` et `--bad COL,LIGNE,MM` pour faire une carte simulée avec des erreurs de lecture et un point faux, afin d'essayer la vérification. Testé uniquement sur un ordinateur.
* **Cartes de hauteurs dans un projet `.eh3d`** (`src/eh3dfile.rs`) : `project save-map` range une carte dans le dossier `heightmaps/` de la branche `autolevel/` d'un projet existant, `project maps` les liste et `project load-map` en réécrit une dans un fichier. Seule cette branche est écrite, le fichier doit être une carte, une carte avec une mesure douteuse n'est rangée qu'avec `--accept-doubtful`, un projet garde au plus 64 cartes et une carte n'est jamais écrite sur le projet. `apply` contrôle ensuite le fichier récupéré comme toute autre carte.
* **Validation, rapports et palpage simulé** (`src/report.rs`, `src/probe.rs`) : `check` ne valide une carte (ou toutes les cartes d'un projet) que si chaque point a été mesuré et qu'aucune mesure n'est douteuse, finit avec 1 sinon et écrit un rapport dans les huit langues (`--report`, `--json`). `apply`, `stream` et `info` acceptent aussi un projet `.eh3d` comme carte (`--map-name` s'il en contient plusieurs) et `project remove-map` retire une carte. `probe-sim` mesure la table simulée point par point, réessaie là où le palpeur répond mal, remesure les points douteux et reprend une session interrompue (`--resume`). Tout est simulé : aucun palpeur réel n'a été lu.
* **Arcs coupés en morceaux (désactivé par défaut) :** avec `arcs = cut` dans le fichier de réglages (ou `--arcs cut`), un arc (G2, G3 dans le plan de X et Y, avec I et J, avec R ou en cercle complet) est coupé en morceaux droits dont les extrémités sont sur le cercle ; `arc-tolerance-mm` (de 0,001 à 1 mm, 0,01 par défaut ; `--arc-tolerance`) est l'écart maximal d'un morceau par rapport à l'arc, un morceau n'est jamais plus long que le segment, chaque morceau reçoit le Z que la carte donne pour son extrémité et Z avance en ligne droite le long de l'arc (une hélice). Un arc sans centre, avec un rayon trop petit ou dont la fin n'est pas sur le cercle est refusé avec le numéro de la ligne. Essayé sur un ordinateur seulement.
* **Distances relatives, pouces et les autres plans :** `relative-distances = convert` (`--relative convert`) transforme G91 en distances absolues et `inches = convert` (`--inches convert`) transforme G20 en millimètres (5 décimales au moins) ; un programme converti donne exactement la même sortie que le même programme écrit en millimètres absolus, et une distance relative d'un axe que le programme n'a pas encore fixé est refusée. Les deux sont désactivés par défaut. Avec `arcs = cut`, les arcs de G18 (décalages K et I) et de G19 (J et K) sont aussi découpés. Un programme aux commentaires en Latin-1 est lu, et ces caractères sont écrits `_`. La fenêtre ouvre aussi un projet `.eh3d` comme carte de hauteurs et demande laquelle quand il en contient plusieurs. Essayé sur ordinateur seulement.
* **La correction pendant l'envoi du programme :** `eh3d-autolevel stream MAP.txt IN.nc` fait passer le programme dans un émetteur qui le nivelle ligne par ligne, comme le ferait un programme d'envoi, vers une machine simulée. Il s'arrête, broche coupée et outil relevé, et se termine avec le code 1 lorsqu'une ligne sort de la zone mesurée de plus de `stream-outside-mm`, descendrait sous `stream-min-z-mm`, reçoit une correction de Z au-delà de `stream-max-shift-mm` ou ne peut pas être nivelée ; rien de cette ligne n'est envoyé. Les limites et `stream-safe-z-mm` sont des clés du fichier de réglages avec des valeurs par défaut prudentes. Rien n'est envoyé à une vraie machine, et le programme d'envoi de la suite ne l'appelle pas encore. Un envoi qui va jusqu'au bout est lui aussi non concluant, et se termine par 1, quand le programme n'a aucun déplacement : ce n'est pas une réussite. Un point de référence hors de la zone mesurée est refusé avant que rien ne soit envoyé : `stream` se termine par 1 et ne garde rien (`--out` n'est pas écrit et `--json` n'imprime aucun rapport), sauf si `--allow-reference-outside` est donnée ; avec elle l'exécution continue et reste non concluante, avec 1. Une coordonnée corrigée au-delà de 1000000 mm arrête l'envoi avec le numéro de sa ligne. `inconclusive-exit-zero = yes` dans le fichier de réglages termine une telle exécution avec 0, et la sortie le dit toujours.
* **Gardes du parcours et des fichiers :** un mouvement rapide (G0) qui traverserait la table est refusé avec sa ligne, de même que les appels de sous-programme (M97, M98, O) et un arc dont la fin s'écarte de plus de 0,05 mm de son cercle ; une rotation de A ou B seule prend le Z du nouvel angle quand la compensation est active. `stream` refuse une carte aux mesures douteuses comme `apply`, et ce que garde `--out` porte la marque et n'est jamais nivelé deux fois. La fenêtre indique combien de points sont hors de la zone mesurée, marque un programme fait avec une carte simulée et demande avant de remplacer un fichier qui n'est pas le sien. `check` dit quels points une petite carte ne peut pas juger. Essayé sur ordinateur seulement.
* **La position de départ :** `--start X,Y,Z` ou `--start-report FICHIER` (un rapport d'état de GRBL enregistré ou la réponse à `M114` de Marlin, lus avec les lecteurs de la crate des contrôleurs de la suite) dit où se trouve l'outil au début du programme, au lieu de supposer 0 sur chaque axe ; le Z que rapporte une machine contient déjà la correction de la table, le Z propre du programme en est donc déduit. Une machine en mouvement ou en alarme, ou un rapport sans décalage de travail, ne donne pas de position. Essayé contre le GRBL simulé de la suite, pas contre une vraie machine.

## 🔒 Sécurité et protection

| Menace | Défense |
|---|---|
| Un fichier abîmé, coupé ou vide | pas de panique : les tests coupent une entrée valide à chaque position et fournissent du bruit |
| Un nombre absurde (négatif, non fini, démesuré) | refusé avec une erreur qui nomme la valeur ; rien n'est arrondi en quelque chose de plausible |
| Usage non sûr de la mémoire | Rust sûr et simple avec `forbid(unsafe_code)` |

**Ce qui n'est pas défendu :** un résultat produit sans erreur n'est pas un résultat vérifié. Rien ici ne connaît les limites d'une machine et le programme n'a pas eu de revue indépendante. Signalez une vulnérabilité en privé (voir [SECURITY.md](SECURITY.md)).

## 🔌 Interfaces

La bibliothèque est `eh3d_autolevel` (`use eh3d_autolevel::...`) ; la ligne de commande est `eh3d-autolevel`. Les commandes sont celles-ci ; chacune affiche son résultat sur la sortie standard et signale une erreur sur la sortie d'erreur avec un code de sortie non nul. Rien ne passe par le réseau sauf si le mode serveur est demandé (voir Configuration).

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

## ⚙️ Configuration

Un petit fichier de réglages (`clé = valeur`, un par ligne, `#` commence un commentaire) contient ce qui mérite d'être ajusté ; il a de nombreuses clés (`eh3d-autolevel config` les liste toutes), dont `decimals`, le nombre de décimales avec lequel X, Y et Z sont écrits dans le programme nivelé (3 par défaut, de 1 à 6), et `max-lines`, le nombre maximal de lignes du programme nivelé (5000000 par défaut, de 1 à 100000000). `eh3d-autolevel config` affiche le fichier avec chaque valeur par défaut (`examples/autolevel.cfg` est ce fichier), `--config FICHIER` en lit un et `--decimals N` et `--max-lines N` donnent les mêmes clés sur la ligne de commande et l'emportent sur le fichier. Une valeur absurde est une erreur qui indique sa ligne. Le reste est donné en arguments de la ligne de commande (voir Interfaces) et chaque valeur par défaut est écrite dans l'aide de la commande (`eh3d-autolevel help`). Les limites fixes sont des constantes nommées dans le code, couvertes par des tests. `warn-shift-mm` est la correction de Z, en mm, au-delà de laquelle `apply` affiche un avertissement sur la sortie d'erreur (0 par défaut : pas d'avertissement ; de 0,001 à 100) ; `--warn-shift MM` la donne en ligne de commande et l'emporte sur le fichier, et le programme corrigé est écrit quand même. `a-axis-compensation` (`off` ou `tilt`, `off` par défaut ; `--a-compensation`) et `a-axis-radius-mm` (la distance en mm de l'axe A à la coupe, de -1000 à 1000 et différente de 0 avec `tilt` ; `--a-radius`) ajoutent à Z la correction qu'apporte la rotation de l'axe A (voir `docs/a-axis-compensation.md`) ; les options l'emportent sur le fichier. `spike-mm` est l'écart, en mm, qu'un point de la carte peut avoir avec ce que donnent ses voisins avant que `apply` et `info` ne le montrent comme une mesure douteuse (0,1 par défaut, de 0 à 10 ; 0 ne vérifie pas) ; `--spike MM` le donne sur la ligne de commande et l'emporte sur le fichier. `arcs` (`refuse` ou `cut`, `refuse` par défaut ; `--arcs`) et `arc-tolerance-mm` (de 0,001 à 1, 0,01 par défaut ; `--arc-tolerance`) disent si un arc est coupé en morceaux et de combien un morceau peut s'en écarter ; `stream-min-z-mm` (-10 par défaut), `stream-max-shift-mm` (2 par défaut, 0 sans limite), `stream-outside-mm` (0 par défaut) et `stream-safe-z-mm` (5 par défaut) sont les limites de l'émetteur de `stream`. `apply` n'écrit rien non plus, et un essai à blanc échoue, quand la correction de Z dépasse `apply-max-shift-mm` dans un sens ou dans l'autre (2 mm par défaut, 0 pour aucune limite, de 0,001 à 100 ; `--max-shift MM`) ou qu'un Z corrigé descend sous `apply-min-z-mm` (-10 mm par défaut, de -1000 à 0 ; `--min-z MM`) : une mesure fausse de plusieurs millimètres enfoncerait l'outil dans la plaque. `doubtful-readings` (`refuse` par défaut, ou `accept` ; `--accept-doubtful`) dit si une carte avec des mesures douteuses est écrite quand même. `apply` avertit quand le programme sort de la zone mesurée et n'écrit rien, et l'essai à blanc échoue, quand il en sort de plus de `apply-outside-mm` (1 mm par défaut, de 0 à 100 ; `--max-outside MM`). La fenêtre applique les mêmes clés quand un fichier de réglages terminé par `.cfg` y est déposé ou donné avec les fichiers à ouvrir.

**Mode serveur.** `apply --to-server` conserve sur le serveur EH3D, comme artefact, le programme corrigé, avec la carte, la méthode et les chiffres de l'exécution, `info --json --to-server` conserve le JSON de la carte et `demo-map --to-server` la carte qu'il vient d'écrire, pour que les autres programmes de la suite (ISOCAM lit aussi la carte des hauteurs) les trouvent là. La liaison est le client unique de la suite (`eh3d-serverclient` d'EH3D-COMMON) et ses clés se trouvent dans le fichier de réglages : `server_address` (`host:port` ; vide signifie désactivé), `server_token` (en écriture seule, jamais affiché), `server_machine`, `server_timeout_s` (1 à 120, 15 par défaut), `server_retries` (0 à 5, 2 par défaut), `server_mdns` (`off` par défaut) et `server_max_answer_mib` (1 à 256, 8 par défaut). Les refus du serveur sont expliqués par leur code dans la langue du système. `eh3d-autolevel server status --config FILE` affiche les réglages (le jeton sous la forme `***`) et la réponse du serveur. Rien n'est envoyé sans adresse et le travail local ne dépend jamais du serveur.

## 🚀 Démarrage rapide

Il faut une chaîne d'outils Rust stable (1.88 ou plus récente).

```bash
cargo build --release
cargo test
cargo run --release -- info examples/table.txt
cargo run --release --features gui   # the window
cargo run --release --features gui -- --shot screen.png examples/sample.nc   # a picture of the window
```

Pour prendre une capture de la fenêtre sans l'ouvrir à la main, lancez-la avec `--shot FICHIER.png` (aussi `--size WxH`, `--theme forge|dark|light`, `--wait N`, `--lang CODE`, `--open FILE`, `--replace`) : elle s'ouvre à cette taille, enregistre le PNG, ne garde aucun réglage et se ferme toute seule (code de sortie 0 si le fichier a été écrit, 1 sinon, 2 si les arguments sont erronés).

## 🧪 Tests

La suite compte 381 tests (`cargo test`, exécutés sous Windows et Linux dans le CI). Ils vérifient les cas normaux, les cas limites et les entrées abîmées : fichiers vides, bruit et fichiers coupés ne font jamais paniquer. Le CI exécute aussi `cargo fmt --check`, `cargo clippy` avec les avertissements comme erreurs et `python -I tools/ci_validate.py`.

## 🏗️ Compilation et publication

La version se trouve dans `Cargo.toml` et `eh3d.project.json` ; chaque version a son entrée dans [CHANGELOG.md](CHANGELOG.md). `build.bat` / `build.sh` compilent le programme, `test.bat` / `test.sh` lancent les tests et `run.bat` / `run.sh` l'exécutent avec un exemple. Les versions sont publiées sur GitHub.

### Téléchargements

Chaque version contient le programme avec sa fenêtre pour Windows (64 et 32 bits), Linux (64 bits) et macOS (Apple silicon et Intel), sous la forme `<nom>-<version>-<système>.zip` (Windows) ou `.tar.gz` avec le programme, la licence, le lisez-moi, l'icône et les exemples. Les fichiers sont construits par GitHub Actions, listés avec leur SHA-256 dans `eh3d-release.json` et signés avec la clé d'EH3D. Pour vérifier un téléchargement, comparez son empreinte avec le fichier `.sha256` qui l'accompagne (`sha256sum -c`) et vérifiez sa signature avec le fichier `.sig` qui l'accompagne (`ssh-keygen -Y verify`). Chaque version a aussi un fichier `SHA256SUMS` avec le SHA-256 de tous ses fichiers (`sha256sum -c --ignore-missing SHA256SUMS`) ; les versions publiées avant l'ajout de ce fichier ne l'ont pas.

## 📂 Structure du dépôt

<p align="center">
  <img src="images/repository-structure.svg" alt="Structure du dépôt EH3D-AUTOLEVEL" width="100%">
</p>

<details>
<summary>Version texte de l'arborescence</summary>

```text
EH3D-AUTOLEVEL/
├── src/
│   ├── lib.rs                                   la bibliothèque : ce que chaque commande utilise
│   ├── main.rs                                  la ligne de commande
│   ├── cli_args.rs                              les arguments de la ligne de commande, le même fichier dans chaque petit utilitaire
│   ├── config.rs                                le fichier de réglages : les décimales et la limite de lignes du programme
│   ├── gcode.rs                                 une partie de la logique
│   ├── arcs.rs                                  arcs (G2, G3) coupés en morceaux droits dans une tolérance
│   ├── stream.rs                                l'émetteur qui nivelle ligne par ligne, ses limites et une machine simulée
│   ├── start.rs                                 la position de départ, lue sur un contrôleur ou dans un rapport enregistré
│   ├── surface.rs                               une partie de la logique
│   ├── gui.rs                                   la fenêtre (egui, avec la fonctionnalité gui) : dessine l'état et transmet ce que fait la personne
│   ├── lang.rs                                  les mots de la fenêtre dans les huit langues
│   ├── window.rs                                l'état de la fenêtre sans écran : programme, carte, réglages et export
│   ├── apply_limits.rs                          les limites que `apply` garde avant d'écrire un programme nivelé : la plus grande correction de Z
│   ├── eh3dfile.rs                              le projet .eh3d : les cartes de hauteur d'une table gardées dans la branche autolevel/
│   ├── probe.rs                                 la session de palpage et son palpeur simulé
│   ├── report.rs                                la validation d'une carte et son rapport
│   └── server.rs                                le mode serveur : le résultat du programme conservé sur le serveur EH3D comme artefact
├── tests/
│   ├── fuzz.rs                                  tests à graine fixe : fichiers abîmés, coupures et nombres étranges
│   ├── a_axis.rs                                tests de la correction de Z pour l'axe A, ses clés et ses options
│   ├── arcs.rs                                  tests de la coupe des arcs, de sa tolérance et de ses réglages
│   ├── convert.rs                               tests de G91/G20, des plans G18/G19, du Latin-1 et des projets
│   ├── streaming.rs                             tests de l'émetteur : l'arrêt sûr, les limites et la commande avec le code 1
│   ├── start_pos.rs                             tests de la position de départ lue sur une machine simulée et dans des rapports
│   ├── rotary_axes.rs                           tests des axes B et C et de la machine simulée qui contrôle la profondeur
│   ├── autolevel.rs                             tests de la bibliothèque et de la ligne de commande
│   ├── decimals.rs                              tests des décimales des coordonnées et du fichier de réglages
│   ├── dry_run.rs                               tests de --dry-run : compte la même chose et n'écrit rien
│   ├── rotary.rs                                tests de l'interpolation de A, B et C et de la limite de lignes du fichier de réglages
│   ├── readme.rs                                tests qui exécutent ce que promettent le README et les scripts run
│   ├── strict.rs                                tests de la marque d'un programme nivelé et de la ligne de commande stricte
│   ├── window_cli.rs                            tests qu'une compilation sans la fonctionnalité gui reste une ligne de commande
│   ├── warn_shift.rs                            tests de l'avertissement pour une correction de Z au-delà d'une limite et de sa clé de réglages
│   ├── reqs.rs                                  tests du registre des exigences
│   ├── zero.rs                                  le zéro commun avec ISOCAM et pas de second nivellement
│   ├── apply_limits.rs                          tests des limites de `apply` : une sonde qui a glissé et un Z qui bouge trop
│   ├── behaviour.rs                             tests au bord exact de chaque règle : mots de G-code, coordonnées, l'axe A
│   ├── edge_cases.rs                            tests de cas limites : une carte sans largeur ni hauteur, hauteurs énormes, programmes étranges
│   ├── generated_gcode.rs                       tests qui relisent le G-code écrit et le parcourent strictement
│   ├── map_checks.rs                            tests des contrôles de la carte de hauteur : lectures douteuses, rugosité
│   ├── more.rs                                  autres tests : la marque d'un programme nivelé et la surface bicubique
│   ├── outside.rs                               tests qu'un programme hors de la zone mesurée est compté et signalé
│   ├── private_corpus.rs                        tests des lecteurs sur une collection privée de fichiers d'exemple
│   ├── probe_session.rs                         tests d'une session de palpage contre un jumeau du nœud sonde, avec ses défauts
│   ├── project_maps.rs                          tests des cartes de hauteur dans un projet `.eh3d` : seulement dans autolevel/, contrôlées
│   ├── map_reports.rs                           tests de `check`, de son rapport et des cartes d'un projet utilisées par les commandes
│   ├── sim_probing.rs                           tests de la session de palpage simulée et de `probe-sim`
│   ├── read_limit.rs                            tests de la limite de taille des fichiers lus par la ligne de commande
│   ├── stream_reference.rs                      tests que `stream` refuse un point de référence hors de la zone mesurée
│   └── unknown_axis.rs                          tests d'un mouvement qui omet un axe pas encore fixé : pris comme 0 ou refusé
├── examples/
│   ├── autolevel.cfg                            le fichier de réglages avec chaque réglage et sa valeur par défaut
│   ├── sample.nc                                un exemple pour essayer le programme
│   └── table.txt                                un exemple pour essayer le programme
├── docs/
│   ├── NOT_YET.md                               de bonnes idées hors de cette version, avec pourquoi et quand
│   ├── REQUIREMENTS.md                          le registre des exigences : état, preuve et test de chacune
│   ├── SCOPE.md                                 à quoi il sert, ce qu'il ne fera pas et ce qu'il ne décide jamais
│   ├── STATUS.md                                ce qui existe, ce qui manque et ce qui reste ouvert
│   ├── THREAT_MODEL.md                          le modèle de menaces : ce qui est protégé, ce dont on se méfie
│   ├── a-axis-compensation.md                   la formule de la correction de Z pour la rotation de l'axe A, avec des valeurs calculées
│   ├── architecture.json                        données de l'image d'Architecture
│   ├── structure.json                           données de l'image de Structure
│   └── THIRD_PARTY_NOTICES                      les mentions des tiers : les crates avec lesquelles le programme est construit et leurs licences
├── tools/                                       contrôle de la CI et du README et outils d'images
├── images/                                      bannière et images d'Architecture et de Structure du dépôt
├── .github/                                     workflows de CI et de publication, modèles d'issues et de pull requests
├── eh3d.project.json                            manifeste : version, rôle, maturité et commande de compilation
├── Cargo.toml Cargo.lock                        le workspace et ses dépendances verrouillées
├── rust-toolchain.toml                          la toolchain Rust épinglée
├── CHANGELOG.md                                 ce qui a changé dans chaque version
├── AGENTS.md                                    les règles pour qui modifie le dépôt
├── SECURITY.md SUPPORT.md                       signaler une vulnérabilité et poser des questions
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   contribuer, code de conduite et licence
```

</details>

## 🗺️ Feuille de route et limites connues

**Limites connues aujourd'hui**

* La fenêtre n'a pas encore été vue sur un écran et ne peut pas mesurer une table : la carte s'ouvre depuis un fichier ou se simule.
* Il n'a été essayé ni sur une machine ni avec une collection de fichiers réels, et n'a pas eu de revue indépendante.
* Les arcs sont refusés tant que `arcs = cut` ne les coupe pas en morceaux, le programme est supposé commencer à X0 Y0 Z0 tant que la position de départ n'est pas donnée, l'émetteur n'est essayé que contre une machine simulée et la carte vient de la sonde de la suite ou d'une table simulée, pas d'une vraie mesure.

**Ensuite**

* Faire appeler l'émetteur par le programme d'envoi de la suite, lire la position de départ sur une vraie machine, les arcs dans les plans X–Z et Y–Z et les arcs conservés comme arcs.
* Voir la fenêtre sur un écran et la terminer.
* L'essayer avec des fichiers réels et avec les autres programmes de la suite.

## 🌍 Langues

Le README et les textes existent en anglais, espagnol, français, italien, allemand, chinois, japonais et portugais européen.

## 🔗 Projets liés

* [EH3D-COMMON](https://github.com/JuanenRac/EH3D-COMMON): le conteneur de projet et les types partagés de la suite
* [EH3D-PHOENIX-CNC](https://github.com/JuanenRac/EH3D-PHOENIX-CNC): le programme de commande de machine
* [EH3D-ISOCAM](https://github.com/JuanenRac/EH3D-ISOCAM): le fraisage d'isolation du cuivre
* [EH3D-ROUTEPRO](https://github.com/JuanenRac/EH3D-ROUTEPRO): le programme de fraisage de contour
* [EH3D-CAM-DEBUGGER](https://github.com/JuanenRac/EH3D-CAM-DEBUGGER): la vérification du G-code avant qu'il n'atteigne une machine

## 📚 Documentation

* [Journal des modifications](CHANGELOG.md)
* [Périmètre](docs/SCOPE.md): à quoi sert le programme, ce qu'il ne fera pas et ce qu'il ne décide jamais.
* [Exigences](docs/REQUIREMENTS.md): le registre des capacités, l'état de chacune et le test qui la montre.
* [État](docs/STATUS.md): ce qui existe, ce qui manque et ce qui reste ouvert.
* [Modèle de menaces](docs/THREAT_MODEL.md) : ce que le programme protège, ce dont il se méfie et ce qui reste ouvert.
* [Pas encore](docs/NOT_YET.md): de bonnes idées laissées de côté dans cette version.
* [Règles pour modifier le dépôt](AGENTS.md): les règles pour qui modifie le dépôt.
* [Données d'architecture et de structure](docs/architecture.json) : les données qui servent à dessiner les deux images.
* [Mentions des tiers](docs/THIRD_PARTY_NOTICES) : les crates avec lesquelles le programme est construit, leurs licences et leurs mentions de droit d'auteur.

## 🤝 Contribuer et communauté

* Avant une pull request, lancez `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` et `python -I tools/ci_validate.py` : tout doit passer. Voir [CONTRIBUTING.md](CONTRIBUTING.md) et le [code de conduite](CODE_OF_CONDUCT.md).
* Le README existe en huit langues : un changement de texte se fait dans les huit fichiers, et les deux images sont dessinées depuis `docs/architecture.json` et `docs/structure.json` par `tools/make_architecture.py` et `tools/make_structure.py`.
* Signalez une vulnérabilité en privé : [SECURITY.md](SECURITY.md). Questions, idées et rapports : electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTEUR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENCE

Logiciel : GPL-3.0-or-later. Voir [LICENSE](LICENSE). Les conceptions matérielles de la suite utilisent la CERN OHL-S.
