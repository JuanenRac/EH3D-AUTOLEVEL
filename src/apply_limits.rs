// =============================================================================
// EH3D-AUTOLEVEL - src/apply_limits.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The limits that `apply` (and the export of the window) keeps before a levelled program is written: the largest correction of Z either way (`apply-max-shift-mm`, 2 mm by
//! default, the same as the streaming emitter), the deepest Z the program may reach once corrected (`apply-min-z-mm`, -10 mm by default) and what is done with a map that
//! has doubtful readings (`doubtful-readings`, `refuse` by default) and how far outside the measured area the program may go (`apply-outside-mm`, 1 mm by default: up to that it is
//! written with a warning, beyond it nothing is written). A probe that slipped or a chip under its tip gives a reading millimetres off, and a program levelled
//! with it drives the tool into the board: such a program is refused, with the reason, and nothing is written. Each limit can be set in the settings file and on the
//! command line (`--max-shift`, `--min-z`, `--max-outside`, `--accept-doubtful`).

#![forbid(unsafe_code)]

use crate::gcode::{words, Report};
use crate::lang::{fill, Lang, Msg};
use crate::surface::Spike;

/// The default of `apply-max-shift-mm`, in mm (the same as `stream-max-shift-mm`).
pub const DEFAULT_APPLY_MAX_SHIFT_MM: f64 = 2.0;
/// The default of `apply-min-z-mm`, in mm (the same as `stream-min-z-mm`).
pub const DEFAULT_APPLY_MIN_Z_MM: f64 = -10.0;

/// The default of `apply-outside-mm`, in mm.
pub const DEFAULT_APPLY_OUTSIDE_MM: f64 = 1.0;
/// A distance outside that is the limit itself but for the rounding of the numbers passes.
const OUTSIDE_SLACK_MM: f64 = 1e-9;

/// What `apply` does with a map that has doubtful readings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Doubtful {
    /// Nothing is written (the default).
    Refuse,
    /// The program is written, with a warning for each reading.
    Accept,
}

/// The limits that a levelled program must keep before it is written.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ApplyLimits {
    /// The largest correction of Z either way, in mm; 0 gives no limit, otherwise from 0.001 to 100.
    pub max_shift_mm: f64,
    /// The deepest Z the corrected program may reach, in mm, from -1000 to 0.
    pub min_z_mm: f64,
    /// What is done with a map that has doubtful readings.
    pub doubtful: Doubtful,
    /// How far outside the measured area a move may go, in mm, from 0 (not at all) to 100.
    pub outside_mm: f64,
}

impl Default for ApplyLimits {
    fn default() -> Self {
        ApplyLimits {
            max_shift_mm: DEFAULT_APPLY_MAX_SHIFT_MM,
            min_z_mm: DEFAULT_APPLY_MIN_Z_MM,
            doubtful: Doubtful::Refuse,
            outside_mm: DEFAULT_APPLY_OUTSIDE_MM,
        }
    }
}

/// Why a levelled program is not written.
#[derive(Debug, Clone, PartialEq)]
pub enum Refusal {
    /// The correction of Z passes the limit: the worst correction, with its sign, and the limit.
    ShiftTooLarge { shift_mm: f64, limit_mm: f64 },
    /// A line of the corrected program goes below the deepest Z allowed: its number in the corrected program, its Z and the limit.
    TooDeep {
        line: usize,
        z_mm: f64,
        limit_mm: f64,
    },
    /// The map has doubtful readings: how many, and the first one.
    Doubtful { count: usize, first: Spike },
    /// The program goes farther outside the measured area than the limit: the farthest distance and the limit.
    OutsideMap { distance_mm: f64, limit_mm: f64 },
}

impl Refusal {
    /// The sentence that says why nothing is written, in the language asked for.
    pub fn text(&self, lang: Lang) -> String {
        let (msg, values): (Msg, Vec<String>) = match self {
            Refusal::OutsideMap {
                distance_mm,
                limit_mm,
            } => (
                Msg::ApplyOutsideRefused,
                vec![format!("{distance_mm:.2}"), format!("{limit_mm}")],
            ),
            Refusal::ShiftTooLarge { shift_mm, limit_mm } => (
                Msg::ApplyShiftRefused,
                vec![format!("{shift_mm:+.4}"), format!("{limit_mm}")],
            ),
            Refusal::TooDeep {
                line,
                z_mm,
                limit_mm,
            } => (
                Msg::ApplyTooDeepRefused,
                vec![
                    line.to_string(),
                    format!("{z_mm:.4}"),
                    format!("{limit_mm}"),
                ],
            ),
            Refusal::Doubtful { count, first } => (
                Msg::ApplyDoubtfulRefused,
                vec![
                    count.to_string(),
                    (first.index + 1).to_string(),
                    format!("{:+.4}", first.deviation()),
                ],
            ),
        };
        let values: Vec<&str> = values.iter().map(String::as_str).collect();
        fill(msg.tr(lang), &values)
    }
}

/// The value of `apply-max-shift-mm` (and of `--max-shift`): 0 (no limit) or a number from 0.001 to 100 mm.
pub fn parse_max_shift(text: &str) -> Result<f64, String> {
    text.trim()
        .parse::<f64>()
        .ok()
        .filter(|v| *v == 0.0 || (0.001..=100.0).contains(v))
        .ok_or_else(|| {
            format!(
                "apply-max-shift-mm '{text}' must be 0 (no limit) or a number from 0.001 to 100 mm"
            )
        })
}

/// The value of `apply-min-z-mm` (and of `--min-z`): a number from -1000 to 0 mm.
pub fn parse_min_z(text: &str) -> Result<f64, String> {
    text.trim()
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite() && (-1000.0..=0.0).contains(v))
        .ok_or_else(|| format!("apply-min-z-mm '{text}' must be a number from -1000 to 0 mm"))
}

/// The value of `apply-outside-mm` (and of `--max-outside`): a number from 0 (not at all) to 100 mm.
pub fn parse_outside(text: &str) -> Result<f64, String> {
    text.trim()
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite() && (0.0..=100.0).contains(v))
        .ok_or_else(|| format!("apply-outside-mm '{text}' must be a number from 0 to 100 mm"))
}

/// The value of `doubtful-readings`: `refuse` or `accept`.
pub fn parse_doubtful(text: &str) -> Result<Doubtful, String> {
    match text.trim().to_ascii_lowercase().as_str() {
        "refuse" => Ok(Doubtful::Refuse),
        "accept" => Ok(Doubtful::Accept),
        _ => Err(format!(
            "doubtful-readings '{text}' must be refuse or accept"
        )),
    }
}

/// Checks a levelled program against the limits before it is written: first the doubtful readings of the map, then the distance outside the measured area, then the
/// correction of Z, then the deepest Z of the corrected lines. The first rule that is broken is the answer.
pub fn check(
    report: &Report,
    corrected: &str,
    doubtful: &[Spike],
    limits: &ApplyLimits,
) -> Result<(), Refusal> {
    if limits.doubtful == Doubtful::Refuse {
        if let Some(first) = doubtful.first() {
            return Err(Refusal::Doubtful {
                count: doubtful.len(),
                first: *first,
            });
        }
    }
    if report.outside_max_mm > limits.outside_mm + OUTSIDE_SLACK_MM {
        return Err(Refusal::OutsideMap {
            distance_mm: report.outside_max_mm,
            limit_mm: limits.outside_mm,
        });
    }
    // the turn of the axes A and B is asked for and told on its own: the limit is for what the height map adds
    let (low, high) = (report.table_shift_min, report.table_shift_max);
    if limits.max_shift_mm > 0.0 && (high > limits.max_shift_mm || -low > limits.max_shift_mm) {
        let worst = if high.abs() >= low.abs() { high } else { low };
        return Err(Refusal::ShiftTooLarge {
            shift_mm: worst,
            limit_mm: limits.max_shift_mm,
        });
    }
    for (i, line) in corrected.lines().enumerate() {
        let n = i + 1;
        let z = words(line, n)
            .ok()
            .and_then(|w| w.iter().rev().find(|(c, _)| *c == 'Z').map(|(_, v)| *v));
        if let Some(z) = z.filter(|z| *z < limits.min_z_mm) {
            return Err(Refusal::TooDeep {
                line: n,
                z_mm: z,
                limit_mm: limits.min_z_mm,
            });
        }
    }
    Ok(())
}
