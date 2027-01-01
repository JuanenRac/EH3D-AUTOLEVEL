// =============================================================================
// EH3D-AUTOLEVEL - src/report.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The check of a height map and the report of it, in the eight languages. A map passes when every point of its grid was measured and no reading is doubtful; a map that
//! does not pass ends a command with the code 1.

use crate::lang::{fill, Lang, Msg};
use crate::probe::Session;
use crate::surface::{missing, rms_from_plane, spikes, unjudged, Spike};
use eh3d_levelling::HeightMap;

/// The most points a report names one by one.
const NAMED: usize = 10;

/// What the check of a map found.
#[derive(Debug, Clone, PartialEq)]
pub struct Check {
    pub points: usize,
    pub measured: usize,
    /// The numbers (from 1) of the points that were not measured.
    pub missing: Vec<usize>,
    pub doubtful: Vec<Spike>,
    /// The numbers (from 1) of the points the check of doubtful readings could not judge (empty when the check is off).
    pub unjudged: Vec<usize>,
    /// The limit of the check of doubtful readings, in mm (0: the check is off).
    pub spike_mm: f64,
}

impl Check {
    pub fn of(map: &HeightMap, spike_mm: f64) -> Check {
        Check {
            points: map.grid.len(),
            measured: map.measured(),
            missing: missing(map),
            doubtful: spikes(map, spike_mm),
            unjudged: if spike_mm > 0.0 {
                unjudged(map)
            } else {
                Vec::new()
            },
            spike_mm,
        }
    }

    pub fn passed(&self) -> bool {
        self.missing.is_empty() && self.doubtful.is_empty()
    }
}

fn say(msg: Msg, lang: Lang, values: &[String]) -> String {
    let values: Vec<&str> = values.iter().map(String::as_str).collect();
    fill(msg.tr(lang), &values)
}

/// The sentence of one doubtful reading.
pub fn doubtful_line(s: &Spike, lang: Lang) -> String {
    say(
        Msg::ReportDoubtful,
        lang,
        &[
            (s.index + 1).to_string(),
            (s.col + 1).to_string(),
            (s.row + 1).to_string(),
            format!("{:+.4}", s.z),
            format!("{:+.4}", s.expected),
        ],
    )
}

/// The report of a map for a person.
pub fn text(name: &str, map: &HeightMap, check: &Check, lang: Lang) -> String {
    let g = &map.grid;
    let mut out = vec![
        say(Msg::ReportTitle, lang, &[name.to_string()]),
        say(
            Msg::ReportGrid,
            lang,
            &[
                g.cols.to_string(),
                g.rows.to_string(),
                format!("{:.3}", g.x0),
                format!("{:.3}", g.x1),
                format!("{:.3}", g.y0),
                format!("{:.3}", g.y1),
            ],
        ),
        say(
            Msg::ReportMeasured,
            lang,
            &[check.measured.to_string(), check.points.to_string()],
        ),
    ];
    if !check.missing.is_empty() {
        let mut list: Vec<String> = check
            .missing
            .iter()
            .take(NAMED)
            .map(ToString::to_string)
            .collect();
        if check.missing.len() > NAMED {
            list.push("...".to_string());
        }
        out.push(say(Msg::ReportMissing, lang, &[list.join(", ")]));
    }
    if let Some((low, high, spread)) = map.spread() {
        out.push(say(
            Msg::ReportSpread,
            lang,
            &[
                format!("{low:+.4}"),
                format!("{high:+.4}"),
                format!("{spread:.4}"),
            ],
        ));
    }
    if let Some((x, y)) = map.tilt_mm_per_m() {
        out.push(say(
            Msg::ReportTilt,
            lang,
            &[format!("{x:+.3}"), format!("{y:+.3}")],
        ));
    }
    if let Some(rms) = rms_from_plane(map) {
        out.push(say(Msg::ReportRms, lang, &[format!("{rms:.4}")]));
    }
    if check.spike_mm > 0.0 {
        out.extend(
            check
                .doubtful
                .iter()
                .take(NAMED)
                .map(|s| doubtful_line(s, lang)),
        );
    } else {
        out.push(say(Msg::ReportNoDoubtCheck, lang, &[]));
    }
    if !check.unjudged.is_empty() {
        out.push(say(
            Msg::ReportUnjudged,
            lang,
            &[check.unjudged.len().to_string()],
        ));
    }
    let verdict = if check.passed() {
        Msg::ReportPassed
    } else {
        Msg::ReportFailed
    };
    out.push(say(verdict, lang, &[]));
    out.join("\n")
}

/// The lines a simulated probing session adds in front of the report of its map.
pub fn session_text(session: &Session, lang: Lang) -> String {
    [
        say(Msg::ReportSimulated, lang, &[]),
        say(
            Msg::ReportSession,
            lang,
            &[
                session.taken.to_string(),
                session.no_contact.to_string(),
                session.unreadable.to_string(),
                session.wrong_point.to_string(),
                session.remeasured.to_string(),
            ],
        ),
    ]
    .join("\n")
}

/// A text as a JSON string.
pub fn json_text(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn numbers(items: impl Iterator<Item = usize>) -> String {
    items.map(|i| i.to_string()).collect::<Vec<_>>().join(",")
}

/// The check of one map as one JSON object.
pub fn json(name: &str, check: &Check) -> String {
    // said only when there is something to say
    let unjudged = if check.unjudged.is_empty() {
        String::new()
    } else {
        format!(
            ",\"unjudged\":[{}]",
            numbers(check.unjudged.iter().copied())
        )
    };
    format!(
        "{{\"name\":{},\"passed\":{},\"points\":{},\"measured\":{},\"missing\":[{}],\"doubtful\":[{}]{unjudged}}}",
        json_text(name),
        check.passed(),
        check.points,
        check.measured,
        numbers(check.missing.iter().copied()),
        numbers(check.doubtful.iter().map(|s| s.index + 1))
    )
}

/// The check of a simulated probing session as one JSON object.
pub fn session_json(name: &str, session: &Session, check: &Check) -> String {
    format!(
        "{{\"evidence\":\"simulator\",\"taken\":{},\"no_contact\":{},\"unreadable\":{},\"wrong_point\":{},\"remeasured\":{},\"failed_at\":{},\"map\":{}}}",
        session.taken,
        session.no_contact,
        session.unreadable,
        session.wrong_point,
        session.remeasured,
        session
            .failed_at
            .map_or_else(|| "null".to_string(), |p| (p + 1).to_string()),
        json(name, check)
    )
}
