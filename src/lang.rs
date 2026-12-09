// =============================================================================
// EH3D-AUTOLEVEL - src/lang.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The words of the window in the eight languages of the repository (English, Spanish, German, French, Italian, Japanese, Chinese and Portuguese of Portugal).

/// The languages of the window, in the order the lists of words below follow.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    En,
    Es,
    De,
    Fr,
    It,
    Ja,
    Zh,
    Pt,
}

impl Lang {
    pub const ALL: [Lang; 8] = [
        Lang::En,
        Lang::Es,
        Lang::De,
        Lang::Fr,
        Lang::It,
        Lang::Ja,
        Lang::Zh,
        Lang::Pt,
    ];

    /// The two letters of the language (`en`, `es`, `de`, `fr`, `it`, `ja`, `zh`, `pt`).
    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Es => "es",
            Lang::De => "de",
            Lang::Fr => "fr",
            Lang::It => "it",
            Lang::Ja => "ja",
            Lang::Zh => "zh",
            Lang::Pt => "pt",
        }
    }

    /// The name of the language in the language itself.
    pub fn name(self) -> &'static str {
        match self {
            Lang::En => "English",
            Lang::Es => "Español",
            Lang::De => "Deutsch",
            Lang::Fr => "Français",
            Lang::It => "Italiano",
            Lang::Ja => "日本語",
            Lang::Zh => "中文",
            Lang::Pt => "Português",
        }
    }

    /// The language of a code such as `es`, `es_ES.UTF-8` or `pt-PT`.
    pub fn from_code(code: &str) -> Option<Lang> {
        let two: String = code
            .chars()
            .take(2)
            .collect::<String>()
            .to_ascii_lowercase();
        Lang::ALL.into_iter().find(|l| l.code() == two)
    }

    /// The language of the person from the variables of the system; English when it is none of the eight.
    pub fn from_env() -> Lang {
        for var in ["LC_ALL", "LC_MESSAGES", "LANG"] {
            if let Ok(v) = std::env::var(var) {
                if !v.is_empty() {
                    return Lang::from_code(&v).unwrap_or(Lang::En);
                }
            }
        }
        Lang::En
    }
}

/// Puts the values in the places `{0}`, `{1}`... of a text.
pub fn fill(template: &str, values: &[&str]) -> String {
    // one pass over the template: a value that holds `{1}` (a file name can) is never filled again
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(at) = rest.find('{') {
        let (before, from) = rest.split_at(at);
        out.push_str(before);
        let place = from
            .strip_prefix('{')
            .and_then(|r| r.split_once('}'))
            .map(|(digits, _)| digits)
            .filter(|digits| !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()))
            .and_then(|digits| digits.parse::<usize>().ok().map(|k| (k, digits.len() + 2)))
            .and_then(|(k, len)| values.get(k).map(|v| (*v, len)));
        match place {
            Some((value, len)) => {
                out.push_str(value);
                rest = &from[len..];
            }
            None => {
                out.push('{');
                rest = &from[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// Every word and sentence of the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Msg {
    Language,
    Fit,
    Cancel,
    Up,
    AllFiles,
    EmptyFolder,
    FileName,
    Export,
    ZoomHint,
    NoFile,
    Ready,
    VerdictInconclusive,
    ReferenceOutsideRefused,
    ApplyShiftRefused,
    ApplyTooDeepRefused,
    ApplyDoubtfulRefused,
    AcceptDoubtful,
    Failed,
    Written,
    SameFile,
    BadValue,
    CursorPlain,
    Stale,
    OpenProgram,
    OpenMap,
    Simulate,
    Compute,
    ExportProgram,
    ExportMap,
    TitleOpenProgram,
    TitleOpenMap,
    TitleExportProgram,
    TitleExportMap,
    SectionFiles,
    SectionParameters,
    SectionSimulation,
    SectionMap,
    SectionLayers,
    Segment,
    RefX,
    RefY,
    MaxLines,
    Method,
    Bilinear,
    Bicubic,
    SimX0,
    SimY0,
    SimX1,
    SimY1,
    SimCols,
    SimRows,
    MeasureHint,
    ShowMap,
    ShowOriginal,
    ShowCorrected,
    LegendLow,
    LegendHigh,
    LegendTable,
    LegendOriginal,
    LegendCorrected,
    DropHint,
    InfoPoints,
    InfoSpread,
    InfoTilt,
    ProgramOpened,
    MapOpened,
    Simulated,
    Computed,
    RealtimeComment,
    NeedProgram,
    NeedMap,
    Truncated,
    CursorTable,
    SimulatedName,
    BadFile,
    ReferenceOutsideBlocked,
    AllowReferenceOutside,
}

impl Msg {
    pub const ALL: [Msg; 77] = [
        Msg::Language,
        Msg::Fit,
        Msg::Cancel,
        Msg::Up,
        Msg::AllFiles,
        Msg::EmptyFolder,
        Msg::FileName,
        Msg::Export,
        Msg::ZoomHint,
        Msg::NoFile,
        Msg::Ready,
        Msg::VerdictInconclusive,
        Msg::ReferenceOutsideRefused,
        Msg::ApplyShiftRefused,
        Msg::ApplyTooDeepRefused,
        Msg::ApplyDoubtfulRefused,
        Msg::AcceptDoubtful,
        Msg::Failed,
        Msg::Written,
        Msg::SameFile,
        Msg::BadValue,
        Msg::CursorPlain,
        Msg::Stale,
        Msg::OpenProgram,
        Msg::OpenMap,
        Msg::Simulate,
        Msg::Compute,
        Msg::ExportProgram,
        Msg::ExportMap,
        Msg::TitleOpenProgram,
        Msg::TitleOpenMap,
        Msg::TitleExportProgram,
        Msg::TitleExportMap,
        Msg::SectionFiles,
        Msg::SectionParameters,
        Msg::SectionSimulation,
        Msg::SectionMap,
        Msg::SectionLayers,
        Msg::Segment,
        Msg::RefX,
        Msg::RefY,
        Msg::MaxLines,
        Msg::Method,
        Msg::Bilinear,
        Msg::Bicubic,
        Msg::SimX0,
        Msg::SimY0,
        Msg::SimX1,
        Msg::SimY1,
        Msg::SimCols,
        Msg::SimRows,
        Msg::MeasureHint,
        Msg::ShowMap,
        Msg::ShowOriginal,
        Msg::ShowCorrected,
        Msg::LegendLow,
        Msg::LegendHigh,
        Msg::LegendTable,
        Msg::LegendOriginal,
        Msg::LegendCorrected,
        Msg::DropHint,
        Msg::InfoPoints,
        Msg::InfoSpread,
        Msg::InfoTilt,
        Msg::ProgramOpened,
        Msg::MapOpened,
        Msg::Simulated,
        Msg::Computed,
        Msg::RealtimeComment,
        Msg::NeedProgram,
        Msg::NeedMap,
        Msg::Truncated,
        Msg::CursorTable,
        Msg::SimulatedName,
        Msg::BadFile,
        Msg::ReferenceOutsideBlocked,
        Msg::AllowReferenceOutside,
    ];

    /// The words in the order English, Spanish, German, French, Italian, Japanese, Chinese, Portuguese.
    fn words(self) -> [&'static str; 8] {
        match self {
            Msg::Language => [
                "Language",
                "Idioma",
                "Sprache",
                "Langue",
                "Lingua",
                "言語",
                "语言",
                "Idioma",
            ],
            Msg::Fit => [
                "Fit to window",
                "Ajustar a la ventana",
                "An Fenster anpassen",
                "Ajuster à la fenêtre",
                "Adatta alla finestra",
                "ウィンドウに合わせる",
                "适应窗口",
                "Ajustar à janela",
            ],
            Msg::Cancel => [
                "Cancel",
                "Cancelar",
                "Abbrechen",
                "Annuler",
                "Annulla",
                "キャンセル",
                "取消",
                "Cancelar",
            ],
            Msg::Up => [
                "Up",
                "Subir",
                "Hoch",
                "Dossier parent",
                "Su",
                "上へ",
                "上一级",
                "Subir",
            ],
            Msg::AllFiles => [
                "All files",
                "Todos los ficheros",
                "Alle Dateien",
                "Tous les fichiers",
                "Tutti i file",
                "すべてのファイル",
                "所有文件",
                "Todos os ficheiros",
            ],
            Msg::EmptyFolder => [
                "No files of this kind here",
                "No hay ficheros de este tipo aquí",
                "Hier gibt es keine Dateien dieser Art",
                "Aucun fichier de ce type ici",
                "Nessun file di questo tipo qui",
                "この種類のファイルはありません",
                "此处没有这类文件",
                "Não há ficheiros deste tipo aqui",
            ],
            Msg::FileName => [
                "File name",
                "Nombre del fichero",
                "Dateiname",
                "Nom du fichier",
                "Nome del file",
                "ファイル名",
                "文件名",
                "Nome do ficheiro",
            ],
            Msg::Export => [
                "Export",
                "Exportar",
                "Exportieren",
                "Exporter",
                "Esporta",
                "書き出し",
                "导出",
                "Exportar",
            ],
            Msg::ZoomHint => [
                "Wheel: zoom - drag: move - double click: fit",
                "Rueda: zoom - arrastrar: mover - doble clic: ajustar",
                "Rad: Zoom - Ziehen: verschieben - Doppelklick: anpassen",
                "Molette : zoom - glisser : déplacer - double clic : ajuster",
                "Rotella: zoom - trascina: sposta - doppio clic: adatta",
                "ホイール: ズーム - ドラッグ: 移動 - ダブルクリック: 全体表示",
                "滚轮：缩放 - 拖动：平移 - 双击：适应窗口",
                "Roda: zoom - arrastar: mover - duplo clique: ajustar",
            ],
            Msg::NoFile => [
                "(no file)",
                "(sin fichero)",
                "(keine Datei)",
                "(aucun fichier)",
                "(nessun file)",
                "（ファイルなし）",
                "（无文件）",
                "(sem ficheiro)",
            ],
            Msg::VerdictInconclusive => [
                "Inconclusive: part of the job could not be verified, so this is not a pass",
                "No concluyente: una parte del trabajo no se pudo verificar, así que esto no es un aprobado",
                "Nicht schlüssig: ein Teil des Auftrags konnte nicht geprüft werden, daher ist die Prüfung nicht bestanden",
                "Non concluant : une partie du travail n'a pas pu être vérifiée, ce n'est donc pas une réussite",
                "Non conclusivo: una parte del lavoro non è stata verificata, quindi la verifica non è superata",
                "判定できません：ジョブの一部を確認できなかったため、合格ではありません",
                "无法定论：作业的一部分未能验证，因此不能算通过",
                "Inconclusivo: uma parte do trabalho não pôde ser verificada, por isso isto não é uma aprovação",
            ],
            Msg::ReferenceOutsideRefused => [
                "The reference point lies {0} mm outside the measured area, so every height would be taken from a guess and nothing is written; --allow-reference-outside writes it anyway",
                "El punto de referencia queda a {0} mm fuera del área medida, así que todas las alturas saldrían de una suposición y no se escribe nada; --allow-reference-outside lo escribe de todos modos",
                "Der Bezugspunkt liegt {0} mm außerhalb der vermessenen Fläche, alle Höhen wären also geraten, und es wird nichts geschrieben; --allow-reference-outside schreibt trotzdem",
                "Le point de référence est à {0} mm hors de la zone mesurée, toutes les hauteurs viendraient donc d'une supposition et rien n'est écrit ; --allow-reference-outside l'écrit quand même",
                "Il punto di riferimento è a {0} mm fuori dall'area misurata, quindi ogni altezza verrebbe da una supposizione e non si scrive nulla; --allow-reference-outside scrive comunque",
                "基準点が測定範囲の {0} mm 外にあり、すべての高さが推測になるため何も書き出しません。--allow-reference-outside でそれでも書き出します",
                "参考点位于测量区域外 {0} mm，所有高度都将来自猜测，因此不写入任何内容；--allow-reference-outside 可强制写入",
                "O ponto de referência fica a {0} mm fora da área medida, por isso todas as alturas viriam de um palpite e nada é escrito; --allow-reference-outside escreve na mesma",
            ],
            Msg::ApplyShiftRefused => [
                "The correction of Z reaches {0} mm, beyond the limit of {1} mm (apply-max-shift-mm): a reading of the map is probably wrong, so nothing is written; probe again or raise the limit with --max-shift",
                "La corrección de Z llega a {0} mm, más allá del límite de {1} mm (apply-max-shift-mm): probablemente una lectura del mapa está mal, así que no se escribe nada; vuelve a palpar o sube el límite con --max-shift",
                "Die Z-Korrektur erreicht {0} mm, über der Grenze von {1} mm (apply-max-shift-mm): wahrscheinlich ist ein Messwert der Karte falsch, daher wird nichts geschrieben; erneut antasten oder die Grenze mit --max-shift anheben",
                "La correction de Z atteint {0} mm, au-delà de la limite de {1} mm (apply-max-shift-mm) : une mesure de la carte est probablement fausse, donc rien n'est écrit ; palpez à nouveau ou relevez la limite avec --max-shift",
                "La correzione di Z arriva a {0} mm, oltre il limite di {1} mm (apply-max-shift-mm): probabilmente una lettura della mappa è errata, quindi non si scrive nulla; tasta di nuovo o alza il limite con --max-shift",
                "Z の補正が {0} mm に達し、上限 {1} mm (apply-max-shift-mm) を超えています。マップの測定値が誤っている可能性が高いため何も書き出しません。再測定するか --max-shift で上限を上げてください",
                "Z 校正达到 {0} mm，超过 {1} mm 的上限 (apply-max-shift-mm)：地图中的某个读数可能有误，因此不写入任何内容；请重新探测或用 --max-shift 提高上限",
                "A correção de Z chega a {0} mm, além do limite de {1} mm (apply-max-shift-mm): provavelmente uma leitura do mapa está errada, por isso nada é escrito; volte a apalpar ou suba o limite com --max-shift",
            ],
            Msg::ApplyTooDeepRefused => [
                "Line {0} of the levelled program goes down to Z{1}, below the deepest Z allowed of {2} mm (apply-min-z-mm), so nothing is written; check the map or lower the limit with --min-z",
                "La línea {0} del programa nivelado baja hasta Z{1}, por debajo de la Z más honda permitida de {2} mm (apply-min-z-mm), así que no se escribe nada; revisa el mapa o baja el límite con --min-z",
                "Zeile {0} des nivellierten Programms geht bis Z{1}, unter das erlaubte tiefste Z von {2} mm (apply-min-z-mm), daher wird nichts geschrieben; die Karte prüfen oder die Grenze mit --min-z senken",
                "La ligne {0} du programme nivelé descend jusqu'à Z{1}, sous le Z le plus bas permis de {2} mm (apply-min-z-mm), donc rien n'est écrit ; vérifiez la carte ou abaissez la limite avec --min-z",
                "La riga {0} del programma livellato scende fino a Z{1}, sotto la Z più bassa consentita di {2} mm (apply-min-z-mm), quindi non si scrive nulla; controlla la mappa o abbassa il limite con --min-z",
                "レベリング後のプログラムの {0} 行目が Z{1} まで下がり、許容される最も深い Z {2} mm (apply-min-z-mm) を下回るため何も書き出しません。マップを確認するか --min-z で限度を下げてください",
                "调平后程序的第 {0} 行下降到 Z{1}，低于允许的最深 Z {2} mm (apply-min-z-mm)，因此不写入任何内容；请检查地图或用 --min-z 降低限值",
                "A linha {0} do programa nivelado desce até Z{1}, abaixo do Z mais fundo permitido de {2} mm (apply-min-z-mm), por isso nada é escrito; verifique o mapa ou baixe o limite com --min-z",
            ],
            Msg::ApplyDoubtfulRefused => [
                "The map has {0} doubtful readings (the first is point {1}, {2} mm off its neighbours), so nothing is written; probe those points again, or write it anyway with --accept-doubtful (doubtful-readings = accept)",
                "El mapa tiene {0} lecturas dudosas (la primera es el punto {1}, a {2} mm de sus vecinos), así que no se escribe nada; vuelve a palpar esos puntos o escríbelo de todos modos con --accept-doubtful (doubtful-readings = accept)",
                "Die Karte hat {0} zweifelhafte Messwerte (der erste ist Punkt {1}, {2} mm neben seinen Nachbarn), daher wird nichts geschrieben; diese Punkte erneut antasten oder trotzdem mit --accept-doubtful schreiben (doubtful-readings = accept)",
                "La carte a {0} mesures douteuses (la première est le point {1}, à {2} mm de ses voisins), donc rien n'est écrit ; palpez à nouveau ces points, ou écrivez quand même avec --accept-doubtful (doubtful-readings = accept)",
                "La mappa ha {0} letture dubbie (la prima è il punto {1}, a {2} mm dai vicini), quindi non si scrive nulla; tasta di nuovo quei punti o scrivi comunque con --accept-doubtful (doubtful-readings = accept)",
                "マップに疑わしい測定値が {0} 個あります (最初は点 {1}、周囲から {2} mm ずれています)。何も書き出しません。その点を再測定するか、--accept-doubtful (doubtful-readings = accept) でそれでも書き出してください",
                "地图有 {0} 个可疑读数（第一个是点 {1}，与相邻点相差 {2} mm），因此不写入任何内容；请重新探测这些点，或用 --accept-doubtful (doubtful-readings = accept) 强制写入",
                "O mapa tem {0} leituras duvidosas (a primeira é o ponto {1}, a {2} mm dos vizinhos), por isso nada é escrito; volte a apalpar esses pontos ou escreva na mesma com --accept-doubtful (doubtful-readings = accept)",
            ],
            Msg::Ready => [
                "Ready",
                "Listo",
                "Bereit",
                "Prêt",
                "Pronto",
                "準備完了",
                "就绪",
                "Pronto",
            ],
            Msg::Failed => [
                "{0}",
                "{0}",
                "{0}",
                "{0}",
                "{0}",
                "{0}",
                "{0}",
                "{0}",
            ],
            Msg::Written => [
                "Written: {0}",
                "Escrito: {0}",
                "Geschrieben: {0}",
                "Écrit : {0}",
                "Scritto: {0}",
                "書き込みました: {0}",
                "已写入：{0}",
                "Escrito: {0}",
            ],
            Msg::SameFile => [
                "{0}: the output file is also an input file; write to another file",
                "{0}: el fichero de salida es también un fichero de entrada; escribe en otro",
                "{0}: Die Ausgabedatei ist auch eine Eingabedatei; schreiben Sie in eine andere Datei",
                "{0} : le fichier de sortie est aussi un fichier d'entrée ; écrivez dans un autre fichier",
                "{0}: il file di uscita è anche un file di ingresso; scrivi su un altro file",
                "{0}: 出力ファイルが入力ファイルと同じです。別のファイルに書き込んでください",
                "{0}：输出文件同时也是输入文件，请写入另一个文件",
                "{0}: o ficheiro de saída é também um ficheiro de entrada; escreva noutro ficheiro",
            ],
            Msg::BadValue => [
                "{0}: this value is not valid",
                "{0}: este valor no es válido",
                "{0}: Dieser Wert ist ungültig",
                "{0} : cette valeur n'est pas valide",
                "{0}: questo valore non è valido",
                "{0}: この値は無効です",
                "{0}：该值无效",
                "{0}: este valor não é válido",
            ],
            Msg::CursorPlain => [
                "X {0}  Y {1}",
                "X {0}  Y {1}",
                "X {0}  Y {1}",
                "X {0}  Y {1}",
                "X {0}  Y {1}",
                "X {0}  Y {1}",
                "X {0}  Y {1}",
                "X {0}  Y {1}",
            ],
            Msg::Stale => [
                "The settings changed: level the program again",
                "Los ajustes cambiaron: vuelve a nivelar el programa",
                "Die Einstellungen haben sich geändert: Programm erneut nivellieren",
                "Les réglages ont changé : nivelez à nouveau le programme",
                "Le impostazioni sono cambiate: livella di nuovo il programma",
                "設定が変わりました。もう一度補正してください",
                "设置已更改：请重新校平程序",
                "As definições mudaram: nivele o programa outra vez",
            ],
            Msg::OpenProgram => [
                "Open G-code...",
                "Abrir G-code...",
                "G-Code öffnen...",
                "Ouvrir un G-code...",
                "Apri G-code...",
                "G-code を開く...",
                "打开 G 代码...",
                "Abrir G-code...",
            ],
            Msg::OpenMap => [
                "Open height map...",
                "Abrir mapa de alturas...",
                "Höhenkarte öffnen...",
                "Ouvrir une carte de hauteurs...",
                "Apri mappa delle altezze...",
                "高さマップを開く...",
                "打开高度图...",
                "Abrir mapa de alturas...",
            ],
            Msg::Simulate => [
                "Simulate a table",
                "Simular una mesa",
                "Tisch simulieren",
                "Simuler une table",
                "Simula un piano",
                "テーブルをシミュレート",
                "模拟工作台",
                "Simular uma mesa",
            ],
            Msg::Compute => [
                "Level the program",
                "Nivelar el programa",
                "Programm nivellieren",
                "Niveler le programme",
                "Livella il programma",
                "プログラムを補正",
                "校平程序",
                "Nivelar o programa",
            ],
            Msg::ExportProgram => [
                "Export program...",
                "Exportar programa...",
                "Programm exportieren...",
                "Exporter le programme...",
                "Esporta il programma...",
                "プログラムを書き出し...",
                "导出程序...",
                "Exportar programa...",
            ],
            Msg::ExportMap => [
                "Export map...",
                "Exportar mapa...",
                "Karte exportieren...",
                "Exporter la carte...",
                "Esporta la mappa...",
                "マップを書き出し...",
                "导出高度图...",
                "Exportar mapa...",
            ],
            Msg::TitleOpenProgram => [
                "Open a G-code program",
                "Abrir un programa G-code",
                "G-Code-Programm öffnen",
                "Ouvrir un programme G-code",
                "Apri un programma G-code",
                "G-code プログラムを開く",
                "打开 G 代码程序",
                "Abrir um programa G-code",
            ],
            Msg::TitleOpenMap => [
                "Open a height map",
                "Abrir un mapa de alturas",
                "Höhenkarte öffnen",
                "Ouvrir une carte de hauteurs",
                "Apri una mappa delle altezze",
                "高さマップを開く",
                "打开高度图",
                "Abrir um mapa de alturas",
            ],
            Msg::TitleExportProgram => [
                "Write the levelled program",
                "Escribir el programa nivelado",
                "Nivelliertes Programm schreiben",
                "Écrire le programme nivelé",
                "Scrivi il programma livellato",
                "補正したプログラムを書き込む",
                "写入校平后的程序",
                "Escrever o programa nivelado",
            ],
            Msg::TitleExportMap => [
                "Write the height map",
                "Escribir el mapa de alturas",
                "Höhenkarte schreiben",
                "Écrire la carte de hauteurs",
                "Scrivi la mappa delle altezze",
                "高さマップを書き込む",
                "写入高度图",
                "Escrever o mapa de alturas",
            ],
            Msg::SectionFiles => [
                "Files",
                "Ficheros",
                "Dateien",
                "Fichiers",
                "File",
                "ファイル",
                "文件",
                "Ficheiros",
            ],
            Msg::SectionParameters => [
                "Levelling",
                "Nivelación",
                "Nivellierung",
                "Nivellement",
                "Livellamento",
                "レベリング",
                "调平",
                "Nivelamento",
            ],
            Msg::SectionSimulation => [
                "Simulated table",
                "Mesa simulada",
                "Simulierter Tisch",
                "Table simulée",
                "Piano simulato",
                "シミュレートしたテーブル",
                "模拟工作台",
                "Mesa simulada",
            ],
            Msg::SectionMap => [
                "The map",
                "El mapa",
                "Die Karte",
                "La carte",
                "La mappa",
                "マップ",
                "高度图",
                "O mapa",
            ],
            Msg::SectionLayers => [
                "Layers",
                "Capas",
                "Ebenen",
                "Calques",
                "Livelli",
                "レイヤー",
                "图层",
                "Camadas",
            ],
            Msg::Segment => [
                "Longest piece (mm)",
                "Pieza más larga (mm)",
                "Längstes Stück (mm)",
                "Morceau le plus long (mm)",
                "Pezzo più lungo (mm)",
                "最長の分割長 (mm)",
                "最长分段 (mm)",
                "Troço mais longo (mm)",
            ],
            Msg::RefX => [
                "Reference point X (mm)",
                "Punto de referencia X (mm)",
                "Referenzpunkt X (mm)",
                "Point de référence X (mm)",
                "Punto di riferimento X (mm)",
                "基準点 X (mm)",
                "参考点 X (mm)",
                "Ponto de referência X (mm)",
            ],
            Msg::RefY => [
                "Reference point Y (mm)",
                "Punto de referencia Y (mm)",
                "Referenzpunkt Y (mm)",
                "Point de référence Y (mm)",
                "Punto di riferimento Y (mm)",
                "基準点 Y (mm)",
                "参考点 Y (mm)",
                "Ponto de referência Y (mm)",
            ],
            Msg::MaxLines => [
                "Most output lines",
                "Máximo de líneas de salida",
                "Höchstzahl Ausgabezeilen",
                "Maximum de lignes de sortie",
                "Massimo di righe di uscita",
                "出力の最大行数",
                "输出最大行数",
                "Máximo de linhas de saída",
            ],
            Msg::Method => [
                "Surface between the points",
                "Superficie entre los puntos",
                "Fläche zwischen den Punkten",
                "Surface entre les points",
                "Superficie tra i punti",
                "点の間の曲面",
                "点之间的曲面",
                "Superfície entre os pontos",
            ],
            Msg::Bilinear => [
                "Bilinear",
                "Bilineal",
                "Bilinear",
                "Bilinéaire",
                "Bilineare",
                "双線形",
                "双线性",
                "Bilinear",
            ],
            Msg::Bicubic => [
                "Bicubic (Catmull-Rom)",
                "Bicúbica (Catmull-Rom)",
                "Bikubisch (Catmull-Rom)",
                "Bicubique (Catmull-Rom)",
                "Bicubica (Catmull-Rom)",
                "双三次 (Catmull-Rom)",
                "双三次 (Catmull-Rom)",
                "Bicúbica (Catmull-Rom)",
            ],
            Msg::SimX0 => [
                "X start (mm)",
                "X inicial (mm)",
                "X Anfang (mm)",
                "X de départ (mm)",
                "X iniziale (mm)",
                "X 開始 (mm)",
                "X 起点 (mm)",
                "X inicial (mm)",
            ],
            Msg::SimY0 => [
                "Y start (mm)",
                "Y inicial (mm)",
                "Y Anfang (mm)",
                "Y de départ (mm)",
                "Y iniziale (mm)",
                "Y 開始 (mm)",
                "Y 起点 (mm)",
                "Y inicial (mm)",
            ],
            Msg::SimX1 => [
                "X end (mm)",
                "X final (mm)",
                "X Ende (mm)",
                "X de fin (mm)",
                "X finale (mm)",
                "X 終了 (mm)",
                "X 终点 (mm)",
                "X final (mm)",
            ],
            Msg::SimY1 => [
                "Y end (mm)",
                "Y final (mm)",
                "Y Ende (mm)",
                "Y de fin (mm)",
                "Y finale (mm)",
                "Y 終了 (mm)",
                "Y 终点 (mm)",
                "Y final (mm)",
            ],
            Msg::SimCols => [
                "Points along X",
                "Puntos en X",
                "Punkte entlang X",
                "Points selon X",
                "Punti lungo X",
                "X 方向の点数",
                "X 方向点数",
                "Pontos em X",
            ],
            Msg::SimRows => [
                "Points along Y",
                "Puntos en Y",
                "Punkte entlang Y",
                "Points selon Y",
                "Punti lungo Y",
                "Y 方向の点数",
                "Y 方向点数",
                "Pontos em Y",
            ],
            Msg::MeasureHint => [
                "A real map comes from the probe of the suite; here it is opened from a file or simulated",
                "Un mapa real viene de la sonda de la suite; aquí se abre de un fichero o se simula",
                "Eine echte Karte stammt vom Taster der Suite; hier wird sie aus einer Datei geöffnet oder simuliert",
                "Une vraie carte vient de la sonde de la suite ; ici elle s'ouvre depuis un fichier ou se simule",
                "Una mappa reale viene dalla sonda della suite; qui si apre da un file o si simula",
                "実際のマップはスイートのプローブから得られます。ここではファイルから開くかシミュレートします",
                "真实的高度图来自套件的探针；此处从文件打开或模拟",
                "Um mapa real vem da sonda da suite; aqui abre-se de um ficheiro ou simula-se",
            ],
            Msg::ShowMap => [
                "Height map",
                "Mapa de alturas",
                "Höhenkarte",
                "Carte de hauteurs",
                "Mappa delle altezze",
                "高さマップ",
                "高度图",
                "Mapa de alturas",
            ],
            Msg::ShowOriginal => [
                "Original program",
                "Programa original",
                "Originalprogramm",
                "Programme d'origine",
                "Programma originale",
                "元のプログラム",
                "原始程序",
                "Programa original",
            ],
            Msg::ShowCorrected => [
                "Levelled program",
                "Programa nivelado",
                "Nivelliertes Programm",
                "Programme nivelé",
                "Programma livellato",
                "補正後のプログラム",
                "校平后的程序",
                "Programa nivelado",
            ],
            Msg::LegendLow => [
                "low",
                "bajo",
                "tief",
                "bas",
                "basso",
                "低",
                "低",
                "baixo",
            ],
            Msg::LegendHigh => [
                "high",
                "alto",
                "hoch",
                "haut",
                "alto",
                "高",
                "高",
                "alto",
            ],
            Msg::LegendTable => [
                "Height of the table",
                "Altura de la mesa",
                "Höhe des Tisches",
                "Hauteur de la table",
                "Altezza del piano",
                "テーブルの高さ",
                "工作台高度",
                "Altura da mesa",
            ],
            Msg::LegendOriginal => [
                "Original path",
                "Trayectoria original",
                "Originalbahn",
                "Trajet d'origine",
                "Percorso originale",
                "元のパス",
                "原始路径",
                "Trajetória original",
            ],
            Msg::LegendCorrected => [
                "Levelled path (coloured by the table under it)",
                "Trayectoria nivelada (coloreada según la mesa)",
                "Nivellierte Bahn (nach dem Tisch darunter gefärbt)",
                "Trajet nivelé (coloré selon la table)",
                "Percorso livellato (colorato secondo il piano)",
                "補正後のパス（下のテーブルの高さで色分け）",
                "校平后的路径（按下方工作台高度着色）",
                "Trajetória nivelada (colorida conforme a mesa)",
            ],
            Msg::DropHint => [
                "Open or drop a G-code program and a height map here",
                "Abre o suelta aquí un programa G-code y un mapa de alturas",
                "Öffnen oder legen Sie hier ein G-Code-Programm und eine Höhenkarte ab",
                "Ouvrez ou déposez ici un programme G-code et une carte de hauteurs",
                "Apri o trascina qui un programma G-code e una mappa delle altezze",
                "G-code プログラムと高さマップをここに開く、またはドロップしてください",
                "在此打开或拖入 G 代码程序和高度图",
                "Abra ou largue aqui um programa G-code e um mapa de alturas",
            ],
            Msg::InfoPoints => [
                "{0} of {1} points measured",
                "{0} de {1} puntos medidos",
                "{0} von {1} Punkten gemessen",
                "{0} points mesurés sur {1}",
                "{0} punti misurati su {1}",
                "{1} 点中 {0} 点を測定",
                "已测量 {0} / {1} 个点",
                "{0} de {1} pontos medidos",
            ],
            Msg::InfoSpread => [
                "Lowest {0} mm, highest {1} mm, spread {2} mm",
                "Más bajo {0} mm, más alto {1} mm, diferencia {2} mm",
                "Tiefster {0} mm, höchster {1} mm, Spanne {2} mm",
                "Le plus bas {0} mm, le plus haut {1} mm, écart {2} mm",
                "Minimo {0} mm, massimo {1} mm, scarto {2} mm",
                "最低 {0} mm、最高 {1} mm、差 {2} mm",
                "最低 {0} mm，最高 {1} mm，差 {2} mm",
                "Mais baixo {0} mm, mais alto {1} mm, diferença {2} mm",
            ],
            Msg::InfoTilt => [
                "Tilt {0} mm/m along X, {1} mm/m along Y",
                "Inclinación {0} mm/m en X, {1} mm/m en Y",
                "Neigung {0} mm/m in X, {1} mm/m in Y",
                "Inclinaison {0} mm/m selon X, {1} mm/m selon Y",
                "Inclinazione {0} mm/m in X, {1} mm/m in Y",
                "傾き X 方向 {0} mm/m、Y 方向 {1} mm/m",
                "倾斜 X 方向 {0} mm/m，Y 方向 {1} mm/m",
                "Inclinação {0} mm/m em X, {1} mm/m em Y",
            ],
            Msg::ProgramOpened => [
                "{0}: {1} lines",
                "{0}: {1} líneas",
                "{0}: {1} Zeilen",
                "{0} : {1} lignes",
                "{0}: {1} righe",
                "{0}: {1} 行",
                "{0}：{1} 行",
                "{0}: {1} linhas",
            ],
            Msg::MapOpened => [
                "{0}: {1} of {2} points measured",
                "{0}: {1} de {2} puntos medidos",
                "{0}: {1} von {2} Punkten gemessen",
                "{0} : {1} points mesurés sur {2}",
                "{0}: {1} punti misurati su {2}",
                "{0}: {2} 点中 {1} 点を測定",
                "{0}：已测量 {1} / {2} 个点",
                "{0}: {1} de {2} pontos medidos",
            ],
            Msg::Simulated => [
                "Simulated table: {0} points",
                "Mesa simulada: {0} puntos",
                "Simulierter Tisch: {0} Punkte",
                "Table simulée : {0} points",
                "Piano simulato: {0} punti",
                "シミュレートしたテーブル: {0} 点",
                "模拟工作台：{0} 个点",
                "Mesa simulada: {0} pontos",
            ],
            Msg::Computed => [
                "{0} moves corrected, {1} pieces added, Z shifted from {2} to {3} mm",
                "{0} movimientos corregidos, {1} piezas añadidas, Z desplazada de {2} a {3} mm",
                "{0} Bewegungen korrigiert, {1} Stücke hinzugefügt, Z verschoben von {2} bis {3} mm",
                "{0} déplacements corrigés, {1} morceaux ajoutés, Z décalé de {2} à {3} mm",
                "{0} movimenti corretti, {1} pezzi aggiunti, Z spostata da {2} a {3} mm",
                "{0} 件の移動を補正、{1} 個の分割を追加、Z のずれ {2} ～ {3} mm",
                "已校正 {0} 次移动，新增 {1} 段，Z 偏移 {2} 至 {3} mm",
                "{0} movimentos corrigidos, {1} troços acrescentados, Z deslocado de {2} a {3} mm",
            ],
            Msg::RealtimeComment => [
                "{0} lines have a comment with a character GRBL obeys at once, the first is line {1} [realtime-character]",
                "{0} líneas tienen un comentario con un carácter que GRBL obedece al instante, la primera es la línea {1} [realtime-character]",
                "{0} Zeilen haben einen Kommentar mit einem Zeichen, das GRBL sofort ausführt, die erste ist Zeile {1} [realtime-character]",
                "{0} lignes ont un commentaire avec un caractère que GRBL exécute aussitôt, la première est la ligne {1} [realtime-character]",
                "{0} righe hanno un commento con un carattere che GRBL esegue subito, la prima è la riga {1} [realtime-character]",
                "GRBL が即座に実行する文字を含むコメントがある行は {0} 行、最初は {1} 行目です [realtime-character]",
                "有 {0} 行的注释含有 GRBL 会立即执行的字符，第一处在第 {1} 行 [realtime-character]",
                "{0} linhas têm um comentário com um carácter que o GRBL obedece de imediato, a primeira é a linha {1} [realtime-character]",
            ],
            Msg::NeedProgram => [
                "Open a G-code program first",
                "Abre primero un programa G-code",
                "Öffnen Sie zuerst ein G-Code-Programm",
                "Ouvrez d'abord un programme G-code",
                "Apri prima un programma G-code",
                "先に G-code プログラムを開いてください",
                "请先打开 G 代码程序",
                "Abra primeiro um programa G-code",
            ],
            Msg::NeedMap => [
                "Open or simulate a height map first",
                "Abre o simula primero un mapa de alturas",
                "Öffnen oder simulieren Sie zuerst eine Höhenkarte",
                "Ouvrez ou simulez d'abord une carte de hauteurs",
                "Apri o simula prima una mappa delle altezze",
                "先に高さマップを開くかシミュレートしてください",
                "请先打开或模拟高度图",
                "Abra ou simule primeiro um mapa de alturas",
            ],
            Msg::Truncated => [
                "The picture shows only the first {0} segments",
                "El dibujo solo muestra los primeros {0} segmentos",
                "Die Zeichnung zeigt nur die ersten {0} Segmente",
                "Le dessin ne montre que les {0} premiers segments",
                "Il disegno mostra solo i primi {0} segmenti",
                "図には最初の {0} 区間のみ表示します",
                "图中仅显示前 {0} 段",
                "O desenho mostra apenas os primeiros {0} segmentos",
            ],
            Msg::CursorTable => [
                "X {0}  Y {1}  table {2} mm",
                "X {0}  Y {1}  mesa {2} mm",
                "X {0}  Y {1}  Tisch {2} mm",
                "X {0}  Y {1}  table {2} mm",
                "X {0}  Y {1}  piano {2} mm",
                "X {0}  Y {1}  テーブル {2} mm",
                "X {0}  Y {1}  工作台 {2} mm",
                "X {0}  Y {1}  mesa {2} mm",
            ],
            Msg::SimulatedName => [
                "(simulated table)",
                "(mesa simulada)",
                "(simulierter Tisch)",
                "(table simulée)",
                "(piano simulato)",
                "（シミュレートしたテーブル）",
                "（模拟工作台）",
                "(mesa simulada)",
            ],
            Msg::BadFile => [
                "{0}: not a valid file of this kind",
                "{0}: no es un fichero válido de este tipo",
                "{0}: keine gültige Datei dieser Art",
                "{0} : ce n'est pas un fichier valide de ce type",
                "{0}: non è un file valido di questo tipo",
                "{0}: この種類の有効なファイルではありません",
                "{0}：不是此类有效文件",
                "{0}: não é um ficheiro válido deste tipo",
            ],
            Msg::ReferenceOutsideBlocked => [
                "The reference point lies {0} mm outside the measured area, so every height would be taken from a guess and nothing is written; tick the box to write anyway",
                "El punto de referencia queda a {0} mm fuera del área medida, así que todas las alturas saldrían de una suposición y no se escribe nada; marque la casilla para escribir de todos modos",
                "Der Bezugspunkt liegt {0} mm außerhalb der vermessenen Fläche, alle Höhen wären also geraten, und es wird nichts geschrieben; zum Schreiben trotzdem das Kästchen anhaken",
                "Le point de référence est à {0} mm hors de la zone mesurée, toutes les hauteurs viendraient donc d'une supposition et rien n'est écrit ; cochez la case pour écrire quand même",
                "Il punto di riferimento è a {0} mm fuori dall'area misurata, quindi ogni altezza verrebbe da una supposizione e non si scrive nulla; spunta la casella per scrivere comunque",
                "基準点が測定範囲の {0} mm 外にあり、すべての高さが推測になるため何も書き出しません。それでも書き出すにはチェックを入れてください",
                "参考点位于测量区域外 {0} mm，所有高度都将来自猜测，因此不写入任何内容；勾选此框可强制写入",
                "O ponto de referência fica a {0} mm fora da área medida, por isso todas as alturas viriam de um palpite e nada é escrito; assinale a caixa para escrever na mesma",
            ],
            Msg::AllowReferenceOutside => [
                "Write even if the reference point is outside the map",
                "Escribir aunque el punto de referencia esté fuera del mapa",
                "Auch schreiben, wenn der Bezugspunkt außerhalb der Karte liegt",
                "Écrire même si le point de référence est hors de la carte",
                "Scrivi anche se il punto di riferimento è fuori dalla mappa",
                "基準点がマップの外でも書き出す",
                "即使参考点在地图之外也写入",
                "Escrever mesmo que o ponto de referência esteja fora do mapa",
            ],
            Msg::AcceptDoubtful => [
                "Write even if the map has doubtful readings",
                "Escribir aunque el mapa tenga lecturas dudosas",
                "Auch schreiben, wenn die Karte zweifelhafte Messwerte hat",
                "Écrire même si la carte a des mesures douteuses",
                "Scrivi anche se la mappa ha letture dubbie",
                "マップに疑わしい測定値があっても書き出す",
                "即使地图有可疑读数也写入",
                "Escrever mesmo que o mapa tenha leituras duvidosas",
            ],
        }
    }

    /// The text in a language.
    pub fn tr(self, lang: Lang) -> &'static str {
        self.words()[lang as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sentence_has_a_text_in_each_of_the_eight_languages() {
        for m in Msg::ALL {
            for l in Lang::ALL {
                assert!(!m.tr(l).trim().is_empty(), "{m:?} in {}", l.code());
            }
        }
    }

    #[test]
    fn the_list_of_sentences_has_no_repeats() {
        for (i, a) in Msg::ALL.iter().enumerate() {
            assert!(!Msg::ALL[i + 1..].contains(a), "{a:?} is listed twice");
        }
    }

    #[test]
    fn a_template_has_the_same_places_in_every_language() {
        for m in Msg::ALL {
            let places = |l: Lang| {
                (0..4)
                    .filter(|k| m.tr(l).contains(&format!("{{{k}}}")))
                    .count()
            };
            for l in Lang::ALL {
                assert_eq!(places(l), places(Lang::En), "{m:?} in {}", l.code());
            }
        }
    }

    #[test]
    fn the_order_of_the_languages_matches_the_lists() {
        for (k, l) in Lang::ALL.into_iter().enumerate() {
            assert_eq!(l as usize, k);
        }
        assert_eq!(Msg::Cancel.tr(Lang::Es), "Cancelar");
        assert_eq!(Msg::Cancel.tr(Lang::De), "Abbrechen");
        assert_eq!(Msg::Cancel.tr(Lang::Pt), "Cancelar");
    }

    #[test]
    fn a_language_is_found_from_the_code_of_the_system() {
        assert_eq!(Lang::from_code("es_ES.UTF-8"), Some(Lang::Es));
        assert_eq!(Lang::from_code("PT-pt"), Some(Lang::Pt));
        assert_eq!(Lang::from_code("ja"), Some(Lang::Ja));
        assert_eq!(Lang::from_code("xx"), None);
        assert_eq!(Lang::from_code(""), None);
    }

    #[test]
    fn the_places_of_a_template_are_filled() {
        assert_eq!(fill("{1} and {0}", &["a", "b"]), "b and a");
        assert_eq!(fill("none", &["a"]), "none");
    }
}
