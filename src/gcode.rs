// =============================================================================
// EH3D-AUTOLEVEL - src/gcode.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! Rewrites a G-code program so that the tool keeps the same depth into the board wherever the table is high or low: every cutting move (G1) is cut in pieces no longer than
//! `max_segment_mm` and each piece gets the Z that the map gives for its end; a rapid move (G0) only has the Z corrected at its end when it has a Z word.
//!
//! What is supported: absolute millimetres (G90, G21) and straight moves (G0, G1), and arcs (G2, G3 in the plane of X and Y or, with G18 and G19, of X and Z and of Y and Z; see
//! [`crate::arcs`]) when [`Options::arcs`] is [`ArcMode::Cut`]. Relative distances (G91) and inches (G20) are refused unless [`Options::convert_relative`] and
//! [`Options::convert_inches`] ask for them: the line is then rewritten as absolute millimetres before anything else is done with it, so the levelling is the same as for a program
//! written that way. What is refused, with the number of the line: those two while they are not converted, arcs while they are not cut and a move before any G0 or G1. The program is
//! assumed to start at X0 Y0 Z0 A0 B0 C0, or at [`Options::start`]; a relative distance of an axis that the program has not set is refused all the same, because the output is
//! absolute. Outside the grid the height of the nearest edge is used. [`Leveller`] does the work one line at a time (the streaming emitter uses it) and [`correct`] feeds it a whole
//! program.
//!
//! The rotary axes A, B and C are modal like the others: when a cutting move is cut in pieces their words are interpolated in a straight line between the value they had and the value
//! the move gives, as X and Y are, and written with the same decimals; the height of the table comes from X and Y only. A program with no A, B or C is written as it always was.
//!
//! With [`AAxisCompensation::Tilt`] the turn of the axis A also moves the point that is cut in Z: `r * (1 - cos(A))`, with `r` the distance from the axis to that point
//! ([`Options::a_radius_mm`]) and A in degrees, is added to the Z of every written move, after the height of the table (see `docs/a-axis-compensation.md`). The axis B (a turn about Y)
//! has the same compensation with its own radius ([`Options::b_compensation`], [`Options::b_radius_mm`]) and the two add up. The axis C turns about Z, so it never changes the height of the
//! cut: its words are interpolated and written like the others and nothing is added to Z for them.

use crate::arcs::{Arc, DEFAULT_ARC_TOLERANCE_MM, MAX_ARC_TOLERANCE_MM, MIN_ARC_TOLERANCE_MM};
use crate::surface::{height, Method};
use eh3d_levelling::HeightMap;
use eh3d_parser_gcode::emit::{header, sha256_hex, Header};
use eh3d_parser_gcode::{codes, parse, Dialect};

/// What the turn of the axis A does to Z.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AAxisCompensation {
    /// Nothing: Z is the height of the table only (the way it always was).
    #[default]
    Off,
    /// The tilt that the turn of A brings is added to Z: `r * (1 - cos(A))`.
    Tilt,
}

impl AAxisCompensation {
    /// The word of the settings file and of the command line.
    pub fn name(self) -> &'static str {
        match self {
            AAxisCompensation::Off => "off",
            AAxisCompensation::Tilt => "tilt",
        }
    }
}

/// What to do with a cut before the program has said where X and Y are. The library starts from `AssumeZero`; the program (command line, settings file and window)
/// starts from `Refuse` (see [`crate::config::Settings`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum UnknownAxis {
    /// The program is taken to start at 0 on every axis (the way it always was).
    #[default]
    AssumeZero,
    /// A cut (G1, G2, G3) that leaves out an X or a Y not set yet is refused with the number of the line: nothing says where the tool stands.
    Refuse,
}

impl UnknownAxis {
    /// The word of the settings file and of the command line.
    pub fn name(self) -> &'static str {
        match self {
            UnknownAxis::AssumeZero => "assume-zero",
            UnknownAxis::Refuse => "refuse",
        }
    }
}

/// What to do with an arc (G2, G3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ArcMode {
    /// The program is refused with the number of the line (the way it always was).
    #[default]
    Refuse,
    /// The arc is cut in straight pieces that follow the table (see [`crate::arcs`]).
    Cut,
}

impl ArcMode {
    /// The word of the settings file and of the command line.
    pub fn name(self) -> &'static str {
        match self {
            ArcMode::Refuse => "refuse",
            ArcMode::Cut => "cut",
        }
    }
}

/// The largest distance from the axis A to the cut that may be given, in mm (up or down; the sign turns the correction round).
pub const MAX_A_RADIUS_MM: f64 = 1000.0;

/// The correction of Z, in mm, for the axis A standing at `a_deg` degrees when the cut is `radius_mm` from the axis: `radius_mm * (1 - cos(a_deg))`; 0 at A = 0.
pub fn a_axis_shift(radius_mm: f64, a_deg: f64) -> f64 {
    let angle: f64 = a_deg.to_radians();
    radius_mm * (1.0 - angle.cos())
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Options {
    /// The longest piece of a cutting move.
    pub max_segment_mm: f64,
    /// The point whose height is the zero of the correction (where the Z of the job was set).
    pub reference: (f64, f64),
    pub method: Method,
    /// The most lines the corrected program may have. A program that would pass it is refused before the pieces are made, so a tiny `max_segment_mm` cannot fill the memory.
    pub max_output_lines: usize,
    /// How many decimals the coordinates X, Y and Z are written with (always that many, `X1.000`), from [`MIN_DECIMALS`] to [`MAX_DECIMALS`].
    pub decimals: usize,
    /// Whether the turn of the axis A is added to Z.
    pub a_compensation: AAxisCompensation,
    /// The distance from the axis A to the cut, in mm, for [`AAxisCompensation::Tilt`] (not 0 then; from -1000 to 1000).
    pub a_radius_mm: f64,
    /// Whether the turn of the axis B is added to Z (the same compensation as A, with its own radius).
    pub b_compensation: AAxisCompensation,
    /// The distance from the axis B to the cut, in mm, for [`AAxisCompensation::Tilt`] (not 0 then; from -1000 to 1000).
    pub b_radius_mm: f64,
    /// What a cut does that leaves out an X or a Y the program has not set yet (`assume-zero` here, `refuse` in the settings of the program).
    pub unknown_axis: UnknownAxis,
    /// What an arc does: refused (by default) or cut in straight pieces.
    pub arcs: ArcMode,
    /// The most an arc may stray from its straight pieces, in mm (from 0.001 to 1).
    pub arc_tolerance_mm: f64,
    /// Where the tool stands when the program starts (X, Y and Z, as the machine reports them, so with the correction of the table in Z); `None` is the way it always was: at 0 on every axis.
    pub start: Option<[f64; 3]>,
    /// Whether a program that EH3D-ISOCAM wrote along a height map is levelled all the same (`false` by default: its Z already follows a table).
    pub accept_isocam_levelled: bool,
    /// Whether relative distances (G91) are turned into absolute ones (`false` by default: they are refused).
    pub convert_relative: bool,
    /// Whether inches (G20) are turned into millimetres (`false` by default: they are refused). The coordinates are then written with [`INCH_DECIMALS`] decimals at least.
    pub convert_inches: bool,
}

/// Millimetres in an inch.
const MM_PER_INCH: f64 = 25.4;
/// The fewest decimals of a program converted from inches: a number of inches with four decimals is a number of millimetres with five.
pub const INCH_DECIMALS: usize = 5;

impl Default for Options {
    fn default() -> Self {
        Options {
            max_segment_mm: 1.0,
            reference: (0.0, 0.0),
            method: Method::Bilinear,
            max_output_lines: DEFAULT_MAX_OUTPUT_LINES,
            decimals: DEFAULT_DECIMALS,
            a_compensation: AAxisCompensation::Off,
            a_radius_mm: 0.0,
            b_compensation: AAxisCompensation::Off,
            b_radius_mm: 0.0,
            unknown_axis: UnknownAxis::AssumeZero,
            arcs: ArcMode::Refuse,
            arc_tolerance_mm: DEFAULT_ARC_TOLERANCE_MM,
            start: None,
            accept_isocam_levelled: false,
            convert_relative: false,
            convert_inches: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Report {
    /// Moves that were corrected.
    pub moves: usize,
    /// Pieces added by cutting long moves.
    pub pieces_added: usize,
    /// The smallest and the largest correction of Z that was applied.
    pub shift_min: f64,
    pub shift_max: f64,
    /// The smallest and the largest part of that correction that comes from the height map alone (without the turn of the axes A and B): what a wrong reading of the map
    /// would change.
    pub table_shift_min: f64,
    pub table_shift_max: f64,
    /// How many written moves got a correction of Z from the turn of the axis A (0 when the compensation is off or A stayed at 0).
    pub a_corrected: usize,
    /// The largest correction of Z that the axis A gave, with its sign (0 when none).
    pub a_shift_max: f64,
    /// The same for the axis B.
    pub b_corrected: usize,
    pub b_shift_max: f64,
    /// How many arcs were cut in pieces.
    pub arcs_cut: usize,
    /// How many corrected points lie outside the measured area (their height is the one of the nearest edge, which was not measured there).
    pub outside_points: usize,
    /// The largest distance, in mm, from a corrected point to the measured area.
    pub outside_max_mm: f64,
    /// How far, in mm, the reference point lies from the measured area (0 when it is inside).
    pub reference_outside_mm: f64,
    /// How many lines go on to the controller with a comment that holds a character GRBL obeys at once.
    pub realtime_lines: usize,
    /// The number of the first of them in the program that was read (0 when there is none).
    pub realtime_first_line: usize,
}

/// Whether the line has a comment with `!`, `~`, `?` or a control character, which GRBL obeys at once wherever it stands, as the G-code reader of the suite tells it. A
/// character outside ASCII does not count: it does not go on in a comment (see [`clean_comments`]).
fn holds_realtime_comment(line: &str) -> bool {
    line.chars()
        .any(|c| matches!(c, '!' | '~' | '?') || (c.is_control() && c != '\t'))
        && parse(line, Dialect::Grbl)
            .diagnostics
            .iter()
            .any(|d| d.code == codes::REALTIME_CHARACTER)
}

/// The line with every character outside ASCII of its comments written as `_`: GRBL takes some bytes of such characters as commands wherever they stand, so a comment
/// that goes on to the controller does not carry them. The code of the line is left as it is.
fn clean_comments(line: &str) -> String {
    let mut depth = 0usize;
    let mut to_end = false;
    line.chars()
        .map(|c| {
            match c {
                ';' if depth == 0 => to_end = true,
                '(' if !to_end => depth += 1,
                ')' if !to_end && depth > 0 => depth -= 1,
                _ => {}
            }
            if (to_end || depth > 0) && !c.is_ascii() {
                '_'
            } else {
                c
            }
        })
        .collect()
}

/// The warning for a program whose comments reach the controller with a character that GRBL obeys at once. `None` when there is none.
pub fn realtime_warning(report: &Report) -> Option<String> {
    (report.realtime_lines > 0).then(|| {
        format!(
            "{} lines have a comment with a character that GRBL obeys at once (!, ~, ? or a control character), the first is line {}: take it out before the program reaches a GRBL controller [{}]",
            report.realtime_lines,
            report.realtime_first_line,
            codes::REALTIME_CHARACTER
        )
    })
}

/// The distance in mm from `(x, y)` to the measured area (0 inside).
fn distance_outside(grid: &eh3d_levelling::Grid, x: f64, y: f64) -> f64 {
    let dx = (grid.x0 - x).max(x - grid.x1).max(0.0);
    let dy = (grid.y0 - y).max(y - grid.y1).max(0.0);
    dx.hypot(dy)
}

/// The warning for a program that goes outside the measured area, or whose reference point is outside it: the height there is the one of the nearest edge, which nobody measured.
/// `None` when everything is inside.
pub fn outside_warning(report: &Report) -> Option<String> {
    let mut parts = Vec::new();
    if report.outside_points > 0 {
        parts.push(format!(
            "{} corrected points lie outside the measured area, up to {:.2} mm from it, and use the height of its nearest edge",
            report.outside_points, report.outside_max_mm
        ));
    }
    if report.reference_outside_mm > 0.0 {
        parts.push(format!(
            "the reference point lies {:.2} mm outside the measured area",
            report.reference_outside_mm
        ));
    }
    (!parts.is_empty()).then(|| parts.join("; "))
}

/// The notice for a program whose Z was corrected for the turn of the axis A: how many moves and the largest correction. `None` when no move was corrected for it.
pub fn a_axis_notice(report: &Report, opts: &Options) -> Option<String> {
    (opts.a_compensation == AAxisCompensation::Tilt && report.a_corrected > 0).then(|| {
        format!(
            "Z corrected for the turn of axis A on {} moves, up to {:+.4} mm (a-axis-radius-mm = {})",
            report.a_corrected, report.a_shift_max, opts.a_radius_mm
        )
    })
}

/// The notice for a program whose Z was corrected for the turn of the axis B: how many moves and the largest correction. `None` when no move was corrected for it.
pub fn b_axis_notice(report: &Report, opts: &Options) -> Option<String> {
    (opts.b_compensation == AAxisCompensation::Tilt && report.b_corrected > 0).then(|| {
        format!(
            "Z corrected for the turn of axis B on {} moves, up to {:+.4} mm (b-axis-radius-mm = {})",
            report.b_corrected, report.b_shift_max, opts.b_radius_mm
        )
    })
}

/// The warning for a program whose Z was moved by more than `limit_mm` (up or down): the largest correction, with its sign, and the limit. `None` when the limit is 0 (no
/// warning), when no move was corrected or when no correction is above the limit.
pub fn shift_warning(report: &Report, limit_mm: f64) -> Option<String> {
    if !(limit_mm.is_finite() && limit_mm > 0.0) || report.moves == 0 {
        return None;
    }
    let worst: f64 = if report.shift_max.abs() >= report.shift_min.abs() {
        report.shift_max
    } else {
        report.shift_min
    };
    (worst.abs() > limit_mm).then(|| {
        format!("the correction of Z reaches {worst:+.4} mm, above warn-shift-mm = {limit_mm}")
    })
}

/// The rotary axes, in the order they are written.
const ROTARY: [char; 3] = ['A', 'B', 'C'];
const MAX_COORDINATE: f64 = 1.0e6;
const MAX_PIECES: usize = 100_000;
/// The default of [`Options::max_output_lines`].
pub const DEFAULT_MAX_OUTPUT_LINES: usize = 5_000_000;
/// The most lines the limit of the output may be set to.
pub const MAX_OUTPUT_LINES_LIMIT: usize = 100_000_000;
/// The default of [`Options::decimals`].
pub const DEFAULT_DECIMALS: usize = 3;
/// The fewest and the most decimals a coordinate may be written with.
pub const MIN_DECIMALS: usize = 1;
pub const MAX_DECIMALS: usize = 6;

/// Whether what follows a `*` is the checksum of a numbered line: digits, and after them nothing but a comment.
fn is_checksum(rest: &str) -> bool {
    let rest = rest.trim_start();
    let after = rest.trim_start_matches(|c: char| c.is_ascii_digit());
    after.len() < rest.len() && {
        let after = after.trim_start();
        after.is_empty() || after.starts_with(';') || after.starts_with('(')
    }
}

/// The words of a line without its comments: `(...)` and everything after `;`. A `*` that is not the checksum of the line is refused: what comes after it would be lost.
pub fn words(line: &str, number: usize) -> Result<Vec<(char, f64)>, String> {
    let mut clean = String::new();
    let mut depth = 0;
    for (at, c) in line.char_indices() {
        match c {
            ';' if depth == 0 => break,
            // the checksum of a numbered line (`N10 G1 X5*45`) is not a word
            '*' if depth == 0 => {
                if line.get(at + 1..).is_some_and(is_checksum) {
                    break;
                }
                return Err(format!(
                    "line {number}: '*' is not followed by the checksum of the line: what comes after it would be lost"
                ));
            }
            '(' => depth += 1,
            ')' if depth > 0 => depth -= 1,
            _ if depth == 0 => clean.push(c),
            _ => {}
        }
    }
    // only the blanks of ASCII count for nothing: another one reaches the controller as a byte it may obey
    let chars: Vec<char> = clean.chars().filter(|c| !c.is_ascii_whitespace()).collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let letter = chars[i].to_ascii_uppercase();
        if !letter.is_ascii_alphabetic() {
            return Err(format!(
                "line {number}: '{}' is not a letter of a word",
                chars[i]
            ));
        }
        let start = i + 1;
        i = start;
        while i < chars.len() && (chars[i].is_ascii_digit() || matches!(chars[i], '+' | '-' | '.'))
        {
            i += 1;
        }
        let text: String = chars[start..i].iter().collect();
        let value = text
            .parse::<f64>()
            .ok()
            .filter(|v| v.is_finite())
            .ok_or_else(|| format!("line {number}: '{letter}{text}' has no valid number"))?;
        out.push((letter, value));
    }
    Ok(out)
}

/// Whether a line is one that is passed on as it is: `$` commands of GRBL (the ones `refuse_hidden_commands` lets through), `#` parameter assignments and the message commands M117 and M118 with their text. Only the lines that move
/// are held to the strict rules of the words; the strictness is about positions, not about every character a controller accepts.
fn is_not_a_move(line: &str) -> bool {
    let t = line.trim_start();
    if t.starts_with('$') || is_assignment(t) {
        return true;
    }
    let upper = t.to_ascii_uppercase();
    ["M117", "M118"].iter().any(|m| {
        upper
            .strip_prefix(m)
            .is_some_and(|rest| !rest.starts_with(|c: char| c.is_ascii_digit() || c == '.'))
    })
}

/// Whether the line is one parameter assignment and nothing else (`#1=5`, `#<depth> = [#1*2] (note)`): a move written after it would pass without its correction.
fn is_assignment(line: &str) -> bool {
    let code = line.split([';', '(']).next().unwrap_or("").trim();
    let Some((name, value)) = code.strip_prefix('#').and_then(|c| c.split_once('=')) else {
        return false;
    };
    let named = |n: &str| {
        let number = !n.is_empty() && n.chars().all(|c| c.is_ascii_digit());
        number || (n.len() > 2 && n.starts_with('<') && n.find('>') == Some(n.len() - 1))
    };
    let value = value.trim();
    named(name.trim())
        && (value.parse::<f64>().is_ok()
            || value.strip_prefix('#').is_some_and(named)
            || is_one_expression(value))
}

/// Whether the text is one expression in square brackets, with nothing after it.
fn is_one_expression(text: &str) -> bool {
    let mut depth = 0usize;
    for (at, c) in text.char_indices() {
        match c {
            '[' => depth += 1,
            ']' if depth > 0 => {
                depth -= 1;
                if depth == 0 {
                    return at + 1 == text.len();
                }
            }
            _ if depth == 0 => return false,
            _ => {}
        }
    }
    false
}

/// Refuses a word written twice on a line and two codes of one group: a controller refuses such a line, and rewriting it would keep one of them without saying so.
fn refuse_repeated(words: &[(char, f64)], n: usize) -> Result<(), String> {
    for (i, &(letter, _)) in words.iter().enumerate() {
        if !matches!(letter, 'G' | 'M') && words[..i].iter().any(|&(l, _)| l == letter) {
            return Err(format!(
                "line {n}: the word {letter} is written twice [word-repeated]"
            ));
        }
    }
    let count = |letter: char, group: &[f64]| {
        words
            .iter()
            .filter(|&&(l, v)| l == letter && group.contains(&v))
            .count()
    };
    // G80 is of the group of the moves, as the shared G-code reader holds it
    if count('G', &[0.0, 1.0, 2.0, 3.0, 80.0]) > 1 || count('M', &[3.0, 4.0, 5.0]) > 1 {
        return Err(format!(
            "line {n}: two codes of the same group on one line: a controller refuses it [word-repeated]"
        ));
    }
    Ok(())
}

/// The `$` commands of GRBL that only ask: the help, the settings, the offsets, the state of the parser, the build and the startup lines. Every other one moves the machine
/// (`$J=` jogs, `$H` homes) or changes how it behaves (`$X`, `$C`, `$100=...`, `$RST=`...).
const GRBL_QUESTIONS: [&str; 6] = ["$", "$$", "$#", "$G", "$I", "$N"];

/// Refuses what would reach the machine without having been read: a `$` command that is not a question, and a line with a carriage return in the middle, which a controller
/// reads as two lines.
fn refuse_hidden_commands(line: &str, n: usize) -> Result<(), String> {
    let line = line.trim();
    if line.contains('\r') {
        return Err(format!(
            "line {n}: a carriage return in the middle of the line: a controller would read what follows it as another line"
        ));
    }
    // a control character is obeyed by the controller wherever it stands, also in a comment or in the text of a message
    if line.chars().any(|c| c.is_control() && c != '\t') {
        return Err(format!("line {n}: a control character in the line"));
    }
    if !line.starts_with('$') {
        return Ok(());
    }
    // what GRBL reads of a line: no comments, no blanks, any case
    let mut command = String::new();
    let mut depth = 0;
    for c in line.chars() {
        match c {
            ';' if depth == 0 => break,
            '(' => depth += 1,
            ')' if depth > 0 => depth -= 1,
            _ if depth == 0 && !c.is_whitespace() => command.push(c.to_ascii_uppercase()),
            _ => {}
        }
    }
    if GRBL_QUESTIONS.contains(&command.as_str()) {
        Ok(())
    } else {
        Err(format!(
            "line {n}: the command '{command}' of GRBL is refused: it can move the machine ($J= jogs, $H homes) or change it; only the ones that ask pass through ($, $$, $#, $G, $I, $N)"
        ))
    }
}

/// The two coordinates of a place that an arc of the plane draws, in the order that makes G2 clockwise seen from the positive end of the third axis.
fn in_plane(plane: u8, p: (f64, f64, f64)) -> (f64, f64) {
    match plane {
        18 => (p.2, p.0),
        19 => (p.1, p.2),
        _ => (p.0, p.1),
    }
}

fn unknown_start(n: usize, axis: char) -> String {
    format!(
        "line {n}: a relative distance of {axis} before the program has set where {axis} stands (an absolute move, or --start, has to come first)"
    )
}

/// A converted number, with no more zeros than it needs.
fn number(v: f64) -> String {
    let s = format!("{v:.9}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" {
        "0".to_string()
    } else {
        s.to_string()
    }
}

/// The comments of a line, `(...)` and `;...`, in order.
fn comments(line: &str) -> Vec<&str> {
    let mut found = Vec::new();
    let (mut depth, mut start) = (0usize, 0usize);
    for (at, c) in line.char_indices() {
        match c {
            ';' if depth == 0 => {
                found.push(&line[at..]);
                return found;
            }
            '(' => {
                if depth == 0 {
                    start = at;
                }
                depth += 1;
            }
            ')' if depth > 0 => {
                depth -= 1;
                if depth == 0 {
                    found.push(&line[start..=at]);
                }
            }
            _ => {}
        }
    }
    // a comment that is not closed goes to the end of the line
    if depth > 0 {
        found.push(&line[start..]);
    }
    found
}

/// The coordinate that is written, when it is a number within the limit that the coordinates of the program have (the correction of a map with huge heights, or an arc of a huge radius, can
/// take a piece out of them: it would be written with hundreds of digits, or as `inf`).
fn within_limit(n: usize, axis: char, v: f64) -> Result<f64, String> {
    if v.abs() <= MAX_COORDINATE {
        Ok(v)
    } else {
        Err(format!(
            "line {n}: the corrected {axis} would be {v:e}, beyond {MAX_COORDINATE} mm (the heights of the map or the radius of the arc are not credible)"
        ))
    }
}

fn fmt(v: f64) -> String {
    let s = format!("{v:.4}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" || s.is_empty() {
        "0".to_string()
    } else {
        s.to_string()
    }
}

/// A coordinate with exactly `decimals` decimals; a value that rounds to zero is written without a sign.
pub fn coord(v: f64, decimals: usize) -> String {
    let s = format!("{v:.decimals$}");
    if s.starts_with('-') && s[1..].chars().all(|c| c == '0' || c == '.') {
        s[1..].to_string()
    } else {
        s
    }
}

/// The start of the comment that marks a program as already levelled.
pub const MARK: &str = "(eh3d-autolevel";

/// The number of the line that carries the mark of a levelled program, when the text has one.
pub fn levelled_line(text: &str) -> Option<usize> {
    text.lines()
        .position(|l| l.trim_start().starts_with(MARK))
        .map(|i| i + 1)
}

/// How far below the surface a rapid move may seem to pass by rounding alone, in mm.
const RAPID_SLACK_MM: f64 = 1.0e-6;

/// The start of the comment that EH3D-ISOCAM writes on a program whose Z already follows a height map.
pub const ISOCAM_MARK: &str = "(Z follows the height map";

/// The number of the line that says EH3D-ISOCAM made the program follow a height map, when the text has one.
pub fn isocam_levelled_line(text: &str) -> Option<usize> {
    text.lines()
        .position(|l| l.trim_start().starts_with(ISOCAM_MARK))
        .map(|i| i + 1)
}

/// The corrected program with a comment line that says it was levelled, with which map (a hash of its text), reference point, method and piece length. The comment goes first,
/// or after the `%` that some postprocessors put at the start. A program with the mark is refused by `correct`, so a levelled program is never levelled twice.
pub fn mark(program: &str, map: &HeightMap, opts: &Options) -> String {
    let mut hash: u32 = 0x811c_9dc5;
    for b in map.to_text().bytes() {
        hash = (hash ^ u32::from(b)).wrapping_mul(0x0100_0193);
    }
    let line = format!(
        "{MARK} {} map={hash:08x} ref={},{} {:?} seg={})\n",
        env!("CARGO_PKG_VERSION"),
        fmt(opts.reference.0),
        fmt(opts.reference.1),
        opts.method,
        fmt(opts.max_segment_mm)
    );
    // the '%' that opens the program stays first, with the line end it has
    for lead in ["%\r\n", "%\n"] {
        if let Some(rest) = program.strip_prefix(lead) {
            return format!("{lead}{line}{rest}");
        }
    }
    format!("{line}{program}")
}

/// Like [`mark`] and with the standard header of the suite in front of the mark: the generator and its version, the units, the program the work came from (its name and the SHA-256
/// of its text) and the tools. The header is comment lines, so the program is the same for a controller. It goes after the `%` that opens a program, like the mark.
pub fn mark_with_header(
    program: &str,
    map: &HeightMap,
    opts: &Options,
    source: Option<(&str, &str)>,
) -> String {
    mark_with_source(
        program,
        map,
        opts,
        source.map(|(name, text)| (name, text.as_bytes())),
    )
}

/// [`mark_with_header`] for a program whose file is not the bytes of its text (a Latin-1 file): the hash is of the bytes given.
pub fn mark_with_source(
    program: &str,
    map: &HeightMap,
    opts: &Options,
    source: Option<(&str, &[u8])>,
) -> String {
    let marked = mark(program, map, opts);
    let head = header(&Header {
        generator: "eh3d-autolevel",
        version: env!("CARGO_PKG_VERSION"),
        source: source.map(|(name, bytes)| (name, sha256_hex(bytes))),
        tools: "as in the original program",
    });
    for lead in ["%\r\n", "%\n"] {
        if let Some(rest) = marked.strip_prefix(lead) {
            return format!("{lead}{head}{rest}");
        }
    }
    format!("{head}{marked}")
}

/// Corrects `text` with `map`. The map must be complete. A program that already carries the mark of a levelled one is refused: its Z is already corrected.
pub fn correct(text: &str, map: &HeightMap, opts: &Options) -> Result<(String, Report), String> {
    if let Some(n) = levelled_line(text) {
        return Err(format!("line {n}: this program was already levelled by eh3d-autolevel; level the original program, not its output"));
    }
    if let Some(n) = isocam_levelled_line(text).filter(|_| !opts.accept_isocam_levelled) {
        return Err(format!("line {n}: this program was already levelled: eh3d-isocam wrote it along a height map, and a second correction would double it; level the program written without the map, or set isocam-levelled = accept"));
    }
    let mut leveller = Leveller::new(map, opts)?;
    let mut out = String::new();
    for (i, raw) in text.lines().enumerate() {
        leveller.feed(i + 1, raw, &mut out)?;
    }
    Ok((out, leveller.finish()))
}

/// Levels a program one line at a time: the same work as [`correct`], with what it follows from line to line (the modal move, where the tool stands, which axes were set, where the
/// rotary axes stand) kept between the lines. [`correct`] feeds it a whole program; the streaming emitter feeds it the lines as they are sent.
pub struct Leveller<'a> {
    map: &'a HeightMap,
    opts: &'a Options,
    /// The height of the map at the reference point.
    zero: f64,
    /// The modal move: 0 and 1 are the straight moves, 2 and 3 the arcs.
    mode: Option<u32>,
    pos: (f64, f64, f64),
    /// Which of X, Y and Z the program has set so far.
    known: [bool; 3],
    /// Where A, B and C stand (the program is assumed to start at 0).
    rot: [f64; 3],
    /// Which of A, B and C the program has set so far.
    known_rot: [bool; 3],
    /// The plane of the arcs: 17 (X and Y), 18 (X and Z) or 19 (Y and Z).
    plane: u8,
    /// Whether the program is in relative distances (G91) and in inches (G20), when they are converted.
    relative: bool,
    inches: bool,
    /// Whether any line was in inches: the coordinates are then written with more decimals.
    was_inches: bool,
    /// Whether the centre of an arc is given as a place (G90.1) and not as an offset (G91.1, the default).
    arc_absolute: bool,
    /// The work origin the program has named (54 to 59), and whether anything has moved yet: the height map holds for one origin only.
    origin: Option<u32>,
    moved: bool,
    report: Report,
    /// The points that lie outside the measured area: how many, the largest distance and the distance of the reference point.
    outside: (usize, f64, f64),
    /// The correction of Z of the last piece written.
    last_shift: f64,
    /// The last Z written and the lift of the rotary axes it carries: where the tool stands, correction included.
    standing: Option<(f64, f64)>,
}

impl<'a> Leveller<'a> {
    /// A leveller for `map` and `opts`; the options and the map are checked here, so a program is never half levelled for a wrong setting. The tool is taken to be at X0 Y0 Z0, or at
    /// [`Options::start`] when it is given.
    pub fn new(map: &'a HeightMap, opts: &'a Options) -> Result<Leveller<'a>, String> {
        map.require_complete().map_err(|e| e.to_string())?;
        if !(MIN_DECIMALS..=MAX_DECIMALS).contains(&opts.decimals) {
            return Err(format!(
                "decimals is {}: it must be a whole number from {MIN_DECIMALS} to {MAX_DECIMALS}",
                opts.decimals
            ));
        }
        if opts.a_compensation == AAxisCompensation::Tilt
            && !(opts.a_radius_mm.is_finite()
                && opts.a_radius_mm != 0.0
                && opts.a_radius_mm.abs() <= MAX_A_RADIUS_MM)
        {
            return Err(format!(
                "a-axis-radius-mm is {}: with a-axis-compensation = tilt it must be a number other than 0, from -{MAX_A_RADIUS_MM} to {MAX_A_RADIUS_MM}",
                opts.a_radius_mm
            ));
        }
        if opts.b_compensation == AAxisCompensation::Tilt
            && !(opts.b_radius_mm.is_finite()
                && opts.b_radius_mm != 0.0
                && opts.b_radius_mm.abs() <= MAX_A_RADIUS_MM)
        {
            return Err(format!(
                "b-axis-radius-mm is {}: with b-axis-compensation = tilt it must be a number other than 0, from -{MAX_A_RADIUS_MM} to {MAX_A_RADIUS_MM}",
                opts.b_radius_mm
            ));
        }
        if !(opts.max_segment_mm.is_finite() && opts.max_segment_mm > 0.0) {
            return Err(format!(
                "max_segment_mm is {}: it must be more than 0",
                opts.max_segment_mm
            ));
        }
        if !(opts.arc_tolerance_mm.is_finite()
            && (MIN_ARC_TOLERANCE_MM..=MAX_ARC_TOLERANCE_MM).contains(&opts.arc_tolerance_mm))
        {
            return Err(format!(
                "arc-tolerance-mm is {}: it must be a number from {MIN_ARC_TOLERANCE_MM} to {MAX_ARC_TOLERANCE_MM}",
                opts.arc_tolerance_mm
            ));
        }
        let mut me = Leveller {
            map,
            opts,
            zero: 0.0,
            mode: None,
            pos: (0.0, 0.0, 0.0),
            known: [false; 3],
            rot: [0.0; 3],
            known_rot: [false; 3],
            plane: 17,
            relative: false,
            inches: false,
            was_inches: false,
            arc_absolute: false,
            origin: None,
            moved: false,
            report: Report {
                shift_min: f64::INFINITY,
                shift_max: f64::NEG_INFINITY,
                table_shift_min: f64::INFINITY,
                table_shift_max: f64::NEG_INFINITY,
                ..Report::default()
            },
            outside: (0, 0.0, 0.0),
            last_shift: 0.0,
            standing: None,
        };
        me.zero = me.at(opts.reference.0, opts.reference.1, 0)?;
        if let Some(start) = opts.start {
            if !start
                .iter()
                .all(|v| v.is_finite() && v.abs() <= MAX_COORDINATE)
            {
                return Err(format!(
                    "the start position {start:?} is not valid: each axis must be a number within {MAX_COORDINATE} mm"
                ));
            }
            // the place is where the tool stands, which already carries the correction of the table: the program's own Z is what is left without it
            let shift = height(map, start[0], start[1], opts.method)
                .filter(|h| h.is_finite())
                .ok_or_else(|| {
                    format!(
                        "the map has no height at the start position ({:.3}, {:.3})",
                        start[0], start[1]
                    )
                })?
                - me.zero;
            me.pos = (start[0], start[1], start[2] - shift);
            me.known = [true; 3];
            me.standing = Some((start[2], 0.0));
        }
        Ok(me)
    }

    /// Whether the program (or the start position) has said where X and Y are.
    pub fn knows_place(&self) -> bool {
        self.known[0] && self.known[1]
    }

    /// How much the highest point of the map stands above the reference point, in mm (0 when it does not).
    pub fn highest_lift(&self) -> f64 {
        self.map
            .spread()
            .map_or(0.0, |(_, high, _)| (high - self.zero).max(0.0))
    }

    /// A rapid move (G0) goes straight while the table does not: where the program keeps the tool above the surface, the written path has to stay above it too.
    /// `z` and `out` are the Z at the two ends, of the program and as written; `lift` is what the rotary axes add to the written one.
    fn rapid_clear(
        &self,
        n: usize,
        to: (f64, f64),
        z: (f64, f64),
        out: (f64, f64),
        lift: (f64, f64),
    ) -> Result<(), String> {
        let from = (self.pos.0, self.pos.1);
        let length = (to.0 - from.0).hypot(to.1 - from.1);
        let pieces = ((length / self.opts.max_segment_mm).ceil().max(1.0) as usize).min(MAX_PIECES);
        for k in 0..=pieces {
            let t = k as f64 / pieces as f64;
            if z.0 + (z.1 - z.0) * t <= 0.0 {
                continue;
            }
            let (x, y) = (from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t);
            let Some(h) = height(self.map, x, y, self.opts.method) else {
                continue;
            };
            let clearance =
                out.0 + (out.1 - out.0) * t - (lift.0 + (lift.1 - lift.0) * t) - (h - self.zero);
            if clearance < -RAPID_SLACK_MM {
                return Err(format!(
                    "line {n}: the rapid move (G0) would cross the table: at ({x:.3}, {y:.3}) it passes {:.3} mm below the surface; raise the tool before it",
                    -clearance
                ));
            }
        }
        Ok(())
    }

    /// The height of the map at `(x, y)`; the points outside the measured area are counted (line 0 is the reference point).
    fn at(&mut self, x: f64, y: f64, line: usize) -> Result<f64, String> {
        let away = distance_outside(&self.map.grid, x, y);
        let (count, worst, reference) = self.outside;
        if line == 0 {
            self.outside = (count, worst, away);
        } else if away > 0.0 {
            self.outside = (count + 1, worst.max(away), reference);
        }
        height(self.map, x, y, self.opts.method)
            .filter(|h| h.is_finite())
            .ok_or_else(|| format!("line {line}: the map has no height at ({x:.3}, {y:.3})"))
    }

    /// Where the tool stands after the lines fed so far, in the terms of the program (without the correction).
    pub fn position(&self) -> (f64, f64, f64) {
        self.pos
    }

    /// The correction of Z of the last piece written (0 before any).
    pub fn last_shift(&self) -> f64 {
        self.last_shift
    }

    /// What was counted so far.
    pub fn report(&self) -> Report {
        let mut report = self.report;
        if report.moves == 0 {
            report.shift_min = 0.0;
            report.shift_max = 0.0;
            report.table_shift_min = 0.0;
            report.table_shift_max = 0.0;
        }
        report.outside_points = self.outside.0;
        report.outside_max_mm = self.outside.1;
        report.reference_outside_mm = self.outside.2;
        report
    }

    /// The report of the whole program.
    pub fn finish(self) -> Report {
        self.report()
    }

    /// Levels the line number `n` (from 1) and appends what it becomes to `out`, each line ending in a line feed. On an error nothing is appended for this line.
    pub fn feed(&mut self, n: usize, raw: &str, out: &mut String) -> Result<(), String> {
        let opts = self.opts;
        let tilt = opts.a_compensation == AAxisCompensation::Tilt;
        let tilt_b = opts.b_compensation == AAxisCompensation::Tilt;
        refuse_hidden_commands(raw, n)?;
        // the '%' that some postprocessors put at the start and at the end of the program is not a word
        if raw.trim() == "%" {
            out.push_str(raw);
            out.push('\n');
            return Ok(());
        }
        // lines that are not moves and have no words to read: a `$` command of GRBL that only asks (`$G`), a parameter assignment (`#1=5`) and the text of a message (`M117 Hello`)
        if is_not_a_move(raw) {
            self.note_realtime(n, raw);
            out.push_str(&clean_comments(raw));
            out.push('\n');
            return Ok(());
        }
        // inches and relative distances that are converted: the rest of the work sees the line in absolute millimetres
        let converted = self.converted(n, raw)?;
        let raw: &str = converted.as_deref().unwrap_or(raw);
        let d = if self.was_inches {
            opts.decimals.max(INCH_DECIMALS)
        } else {
            opts.decimals
        };
        let w = words(raw, n)?;
        refuse_repeated(&w, n)?;
        let mut moves_here = false;
        let mut dwell = false;
        // the modal G words that share the line with a move (G90, G54...) go in front of the rewritten move
        let mut kept: Vec<String> = Vec::new();
        let mut mode = self.mode;
        // whether the line itself says how it moves, and whether it cancels the modal move (G80, never on the same line)
        let has_motion = w
            .iter()
            .any(|&(l, v)| l == 'G' && (v == 0.0 || v == 1.0 || v == 2.0 || v == 3.0));
        let mut cancels = false;
        for &(letter, value) in &w {
            match (letter, value) {
                // what a subprogram does is not seen here: its moves are not levelled and the place of the tool is lost
                ('M', v) if v == 97.0 || v == 98.0 => {
                    return Err(format!(
                        "line {n}: subprogram calls (M{}) are not supported: the moves of a subprogram cannot be levelled",
                        fmt(v)
                    ))
                }
                ('O', v) => {
                    return Err(format!(
                        "line {n}: subprograms (O{}) are not supported: the moves of a subprogram cannot be levelled",
                        fmt(v)
                    ))
                }
                ('G', v)
                    if v == 90.0
                        || v == 21.0
                        || v == 17.0
                        || v == 40.0
                        || v == 49.0
                        || v == 61.0
                        || v == 64.0
                        || v == 80.0
                        || v == 94.0
                        || ((54.0..=59.0).contains(&v) && v.fract() == 0.0)
                        || v == 90.1
                        || v == 91.1 =>
                {
                    cancels |= v == 80.0;
                    if v == 90.1 {
                        self.arc_absolute = true;
                    } else if v == 91.1 {
                        self.arc_absolute = false;
                    }
                    if v == 17.0 {
                        self.plane = 17;
                    }
                    if (54.0..=59.0).contains(&v) {
                        self.take_origin(n, v as u32)?;
                    }
                    kept.push(format!("G{}", fmt(v)));
                }
                // the other two planes matter only to arcs, so they are taken only when arcs are cut
                ('G', v) if (v == 18.0 || v == 19.0) && opts.arcs == ArcMode::Cut => {
                    self.plane = v as u8;
                    kept.push(format!("G{}", fmt(v)));
                }
                // a dwell takes its time in P (or X on some controllers): the line is not a move
                ('G', 4.0) => dwell = true,
                ('G', 91.0) => {
                    return Err(format!(
                        "line {n}: relative distances (G91) are not supported (relative-distances = convert in the settings file converts them)"
                    ))
                }
                ('G', 20.0) => {
                    return Err(format!(
                        "line {n}: inches (G20) are not supported (inches = convert in the settings file converts them)"
                    ))
                }
                ('G', v) if v == 93.0 || v == 95.0 => {
                    return Err(format!(
                        "line {n}: G{} is not supported: it changes what F means [{}]",
                        fmt(v),
                        codes::FEED_MODE_UNSUPPORTED
                    ))
                }
                ('G', 2.0 | 3.0) if opts.arcs != ArcMode::Cut => {
                    return Err(format!(
                    "line {n}: arcs (G2, G3) are not supported: they cannot be cut in pieces here (arcs = cut in the settings file cuts them)"
                ))
                }
                ('G', v) if v == 0.0 || v == 1.0 || v == 2.0 || v == 3.0 => mode = Some(v as u32),
                // every other code changes the origin, the offsets or the way the machine moves (G10, G28, G30, G38, G43, G53, G92...):
                // turning it into a plain move would be wrong, and dropping it would change the program
                ('G', v) => {
                    return Err(format!(
                        "line {n}: G{} is not supported (only G0, G1, G2, G3, G18 and G19 with arcs = cut, G4, G17, G21, G40, G49, G54-G59, G61, G64, G80, G90, G90.1, G91.1 and G94 are)",
                        fmt(v)
                    ))
                }
                ('X' | 'Y' | 'Z', _) => moves_here = true,
                _ => {}
            }
        }
        if dwell {
            // a controller dwells and then makes the move of the same line: passing the line on would leave that move without its correction
            // X alone with a G4 is the time on some controllers; with a P the time is there already, and Y or Z are never a time: those words move
            // the machine in the modal move even when the line names none
            let has = |c: char| w.iter().any(|&(l, _)| l == c);
            let axes_move = has('Y') || has('Z') || (has('X') && has('P'));
            if moves_here && (has_motion || axes_move) {
                return Err(format!(
                    "line {n}: a dwell (G4) and a move on the same line are not supported: write the dwell on a line of its own"
                ));
            }
            moves_here = false;
        }
        // after G80 there is no modal move: axis words alone must not become a cutting move
        if cancels {
            mode = None;
        }
        // the two words that give the centre of an arc in the plane in force, and the one that does not belong to it
        let (offset_u, offset_v, stray) = match self.plane {
            18 => ('K', 'I', Some('J')),
            19 => ('J', 'K', Some('I')),
            _ => ('I', 'J', None),
        };
        if !dwell && matches!(mode, Some(2 | 3)) {
            if let Some(stray) = stray {
                if w.iter().any(|&(l, _)| l == stray) {
                    return Err(format!(
                        "line {n}: the word {stray} is not of the plane of the arc (G{})",
                        self.plane
                    ));
                }
            }
            // a full circle has no X or Y: its centre or radius is what says it is a move
            if w.iter()
                .any(|&(l, _)| l == offset_u || l == offset_v || l == 'R')
            {
                moves_here = true;
            }
        }
        if !moves_here {
            // a line with only rotary words (`G1 A30`) moves the rotary axes: the next cut starts where they stand
            let lifts = |rot: [f64; 3]| {
                (
                    if tilt {
                        a_axis_shift(opts.a_radius_mm, rot[0])
                    } else {
                        0.0
                    },
                    if tilt_b {
                        a_axis_shift(opts.b_radius_mm, rot[1])
                    } else {
                        0.0
                    },
                )
            };
            let before = lifts(self.rot);
            let moved_before = self.moved;
            if !dwell {
                for (k, &c) in ROTARY.iter().enumerate() {
                    if let Some((_, v)) = w.iter().rev().find(|(l, _)| *l == c) {
                        self.rot[k] = *v;
                        self.known_rot[k] = true;
                        self.moved = true;
                    }
                }
            }
            self.mode = mode;
            let after = lifts(self.rot);
            // with the compensation on, a turn changes the height of the cut: after a move, the Z of the new angle goes with it
            if moved_before && after != before {
                match mode {
                    Some(m @ (0 | 1)) => {
                        let pos = self.pos;
                        let shift =
                            self.at(pos.0, pos.1, n)? - self.zero + after.0 + after.1;
                        let z_out = within_limit(n, 'Z', pos.2 + shift)?;
                        self.track(shift, after.0, after.1);
                        self.standing = Some((z_out, after.0 + after.1));
                        let mut line = kept.clone();
                        line.push(format!("G{m}"));
                        line.extend(
                            w.iter()
                                .filter(|(l, _)| !matches!(l, 'G' | 'X' | 'Y' | 'Z'))
                                .map(|&(l, v)| format!("{l}{}", fmt(v))),
                        );
                        line.push(format!("Z{}", coord(z_out, d)));
                        self.note_realtime(n, raw);
                        out.push_str(&line.join(" "));
                        out.push('\n');
                        return Ok(());
                    }
                    Some(_) => {
                        return Err(format!(
                            "line {n}: a turn of the axis A or B on a line of its own, during an arc mode, cannot be compensated: write G1 before it"
                        ))
                    }
                    None => {}
                }
            }
            self.note_realtime(n, raw);
            out.push_str(&clean_comments(raw));
            out.push('\n');
            return Ok(());
        }
        let m = mode.ok_or_else(|| format!("line {n}: a move before any G0 or G1"))?;
        let pos = self.pos;
        let get = |c: char, default: f64| {
            w.iter()
                .rev()
                .find(|(l, _)| *l == c)
                .map(|(_, v)| *v)
                .unwrap_or(default)
        };
        let target = (get('X', pos.0), get('Y', pos.1), get('Z', pos.2));
        for v in [target.0, target.1, target.2] {
            if v.abs() > MAX_COORDINATE {
                return Err(format!(
                    "line {n}: the coordinate {v} is beyond {MAX_COORDINATE} mm"
                ));
            }
        }
        // the arc this line draws (the centre and the turn), when it is one
        let arc: Option<Arc> = if m >= 2 {
            let find = |c: char| w.iter().rev().find(|(l, _)| *l == c).map(|(_, v)| *v);
            if find('P').is_some() {
                return Err(format!(
                    "line {n}: the word P of an arc (several turns) is not supported"
                ));
            }
            Some(
                Arc::from_words(
                    in_plane(self.plane, pos),
                    in_plane(self.plane, target),
                    (find(offset_u), find(offset_v)),
                    find('R'),
                    m == 3,
                    self.arc_absolute,
                )
                .map_err(|e| {
                    let e = e
                        .replace("I and J", &format!("{offset_u} and {offset_v}"))
                        .replace("I or J", &format!("{offset_u} or {offset_v}"))
                        .replace("I nor J", &format!("{offset_u} nor {offset_v}"));
                    format!("line {n}: {e}")
                })?,
            )
        } else {
            None
        };
        // a cut is written with X and Y in every piece: one that nothing has set would send the tool to 0 while it cuts
        if m != 0 && opts.unknown_axis == UnknownAxis::Refuse {
            for (k, c) in ['X', 'Y'].into_iter().enumerate() {
                if !self.known[k] && !w.iter().any(|(l, _)| *l == c) {
                    return Err(format!(
                        "line {n}: the cut leaves out {c} and the program has not set it yet, so its place is not known (unknown-axis = refuse)"
                    ));
                }
            }
        }
        // the line is accepted from here on: what it sets is remembered
        for (k, c) in ['X', 'Y', 'Z'].into_iter().enumerate() {
            if w.iter().any(|(l, _)| *l == c) {
                self.known[k] = true;
            }
        }
        // the controller does the spindle and coolant words (M3 to M9) of a block BEFORE its motion, and the words that end or pause the program (M0, M1, M2, M30, ...) after it:
        // in a cut move the first go with the first piece and the second with the last piece
        let (m_words, others): (Vec<(char, f64)>, Vec<String>) = {
            let rest: Vec<(char, f64)> = w
                .iter()
                .filter(|(l, _)| !matches!(l, 'G' | 'X' | 'Y' | 'Z'))
                .filter(|(l, _)| arc.is_none() || !matches!(l, 'I' | 'J' | 'K' | 'R' | 'P'))
                .copied()
                .collect();
            let text = |&(l, v): &(char, f64)| format!("{l}{}", fmt(v));
            (
                rest.iter().filter(|(l, _)| *l == 'M').copied().collect(),
                rest.iter().filter(|(l, _)| *l != 'M').map(text).collect(),
            )
        };
        let (m_first, m_last): (Vec<String>, Vec<String>) = {
            let before_motion = |&&(_, v): &&(char, f64)| (3.0..10.0).contains(&v);
            let text = |&(l, v): &(char, f64)| format!("{l}{}", fmt(v));
            (
                m_words.iter().filter(before_motion).map(text).collect(),
                m_words
                    .iter()
                    .filter(|m| !before_motion(m))
                    .map(text)
                    .collect(),
            )
        };
        let has_z = w.iter().any(|(l, _)| *l == 'Z');
        // the rotary axes this line moves: (letter, where it stands, where it goes)
        let rot = self.rot;
        let rotary: Vec<(char, f64, f64)> = ROTARY
            .iter()
            .enumerate()
            .filter_map(|(k, &c)| {
                w.iter()
                    .rev()
                    .find(|(l, _)| *l == c)
                    .map(|(_, v)| (c, rot[k], *v))
            })
            .collect();
        // the correction of Z of the turn of A at the end of a piece (0 when it is off), written down in the report
        let a_from = rotary
            .iter()
            .find(|(c, _, _)| *c == 'A')
            .map(|&(_, f, t)| (f, t));
        let b_from = rotary
            .iter()
            .find(|(c, _, _)| *c == 'B')
            .map(|&(_, f, t)| (f, t));
        let b_shift_of = |b: f64| {
            if tilt_b {
                a_axis_shift(opts.b_radius_mm, b)
            } else {
                0.0
            }
        };
        let a_shift_of = |a: f64| {
            if tilt {
                a_axis_shift(opts.a_radius_mm, a)
            } else {
                0.0
            }
        };
        if m == 0 {
            let mut line = kept.clone();
            line.push("G0".to_string());
            for (l, v) in w.iter().filter(|(l, _)| matches!(l, 'X' | 'Y')) {
                line.push(format!("{l}{}", coord(*v, d)));
            }
            let from = self.standing.filter(|_| self.known[2]);
            if has_z {
                let a_shift = a_shift_of(a_from.map_or(rot[0], |(_, to)| to));
                let b_shift = b_shift_of(b_from.map_or(rot[1], |(_, to)| to));
                let (placed, counted) = (self.knows_place(), self.outside);
                let shift = self.at(target.0, target.1, n)? - self.zero + a_shift + b_shift;
                // a lift before X and Y are known is at no place of the job: it is not counted as outside the measured area
                if !placed {
                    self.outside = counted;
                }
                let z_out = within_limit(n, 'Z', target.2 + shift)?;
                if let Some((z_from, lift)) = from {
                    self.rapid_clear(
                        n,
                        (target.0, target.1),
                        (pos.2, target.2),
                        (z_from, z_out),
                        (lift, a_shift + b_shift),
                    )?;
                }
                self.track(shift, a_shift, b_shift);
                self.standing = Some((z_out, a_shift + b_shift));
                line.push(format!("Z{}", coord(z_out, d)));
                self.report.moves += 1;
            } else if let Some((z_from, lift)) = from {
                // without a Z the tool keeps the height of the last one written
                self.rapid_clear(
                    n,
                    (target.0, target.1),
                    (pos.2, pos.2),
                    (z_from, z_from),
                    (lift, lift),
                )?;
            }
            line.extend(others);
            line.extend(m_first);
            line.extend(m_last);
            out.push_str(&line.join(" "));
            out.push('\n');
        } else {
            let pieces = match &arc {
                Some(a) => a.pieces(opts.arc_tolerance_mm, opts.max_segment_mm),
                None => {
                    let length = (target.0 - pos.0).hypot(target.1 - pos.1);
                    ((length / opts.max_segment_mm).ceil().max(1.0)) as usize
                }
            };
            if pieces > MAX_PIECES {
                return Err(format!("line {n}: the move would be cut in {pieces} pieces (more than {MAX_PIECES}); use a longer piece"));
            }
            if n - 1 + self.report.pieces_added + pieces > opts.max_output_lines {
                return Err(format!("line {n}: the corrected program would have more than {} lines; use a longer piece (--segment) or raise the limit (--max-lines)", opts.max_output_lines));
            }
            // a move that is cut in pieces writes the rotary words itself; a move in one piece keeps its words as they are
            let others: Vec<String> = if pieces > 1 && !rotary.is_empty() {
                w.iter()
                    .filter(|(l, _)| !matches!(l, 'G' | 'X' | 'Y' | 'Z' | 'M' | 'A' | 'B' | 'C'))
                    .filter(|(l, _)| arc.is_none() || !matches!(l, 'I' | 'J' | 'K' | 'R' | 'P'))
                    .map(|&(l, v)| format!("{l}{}", fmt(v)))
                    .collect()
            } else {
                others
            };
            for k in 1..=pieces {
                let t = k as f64 / pieces as f64;
                let line_point = (
                    pos.0 + (target.0 - pos.0) * t,
                    pos.1 + (target.1 - pos.1) * t,
                    pos.2 + (target.2 - pos.2) * t,
                );
                // an arc draws two axes of its plane, the third goes in a straight line; the last piece ends exactly where the arc says
                let (x, y, z) = match &arc {
                    Some(a) if k < pieces => {
                        let (u, v) = a.point(t);
                        match self.plane {
                            18 => (v, line_point.1, u),
                            19 => (line_point.0, u, v),
                            _ => (u, v, line_point.2),
                        }
                    }
                    Some(_) => target,
                    None => line_point,
                };
                // the piece ends with A where the move puts it (interpolated when it is cut in pieces)
                let a_here = match a_from {
                    Some((_, to)) if k == pieces => to,
                    Some((from, to)) => from + (to - from) * t,
                    None => rot[0],
                };
                let a_shift = a_shift_of(a_here);
                let b_here = match b_from {
                    Some((_, to)) if k == pieces => to,
                    Some((from, to)) => from + (to - from) * t,
                    None => rot[1],
                };
                let b_shift = b_shift_of(b_here);
                // an arc of a huge radius may leave the limits that the end of a move may not pass
                within_limit(n, 'X', x)?;
                within_limit(n, 'Y', y)?;
                let shift = self.at(x, y, n)? - self.zero + a_shift + b_shift;
                let z_out = within_limit(n, 'Z', z + shift)?;
                self.track(shift, a_shift, b_shift);
                self.standing = Some((z_out, a_shift + b_shift));
                let mut line = format!("G1 X{} Y{} Z{}", coord(x, d), coord(y, d), coord(z_out, d));
                if pieces > 1 {
                    for &(c, from, to) in &rotary {
                        // the last piece ends exactly where the move says
                        let v = if k == pieces {
                            to
                        } else {
                            from + (to - from) * t
                        };
                        line.push_str(&format!(" {c}{}", coord(v, d)));
                    }
                }
                if k == 1 && !kept.is_empty() {
                    line = format!("{} {line}", kept.join(" "));
                }
                if k == 1 && !others.is_empty() {
                    line.push(' ');
                    line.push_str(&others.join(" "));
                }
                if k == 1 && !m_first.is_empty() {
                    line.push(' ');
                    line.push_str(&m_first.join(" "));
                }
                if k == pieces && !m_last.is_empty() {
                    line.push(' ');
                    line.push_str(&m_last.join(" "));
                }
                out.push_str(&line);
                out.push('\n');
            }
            self.report.moves += 1;
            self.report.pieces_added += pieces - 1;
            if arc.is_some() {
                self.report.arcs_cut += 1;
            }
        }
        self.moved = true;
        self.pos = target;
        self.mode = mode;
        for &(c, _, to) in &rotary {
            if let Some(k) = ROTARY.iter().position(|&r| r == c) {
                self.rot[k] = to;
                self.known_rot[k] = true;
            }
        }
        Ok(())
    }

    /// Takes the work origin a line names. The same one again is fine, and so is another one while nothing has moved. After a move, or when a start position was given (it is in the
    /// coordinates of one origin), a different one is refused: the heights of the map and the places the program left stand on the other origin.
    fn take_origin(&mut self, n: usize, code: u32) -> Result<(), String> {
        let same = self.origin == Some(code);
        let two_named = self.origin.is_some() && self.opts.start.is_some();
        if !same && (self.moved || two_named) {
            return Err(format!(
                "line {n}: G{code} changes the work origin and the height map holds for one origin only: name one origin (G54 to G59) before the first move, and level each origin as a program of its own with its own map"
            ));
        }
        self.origin = Some(code);
        Ok(())
    }

    /// The line `raw` rewritten in absolute millimetres when it is in inches or in relative distances that are converted; `None` when it is left as it is. A word that is a length
    /// (X, Y, Z, I, J, K, R and the feed F) is multiplied by 25.4 in inches; a relative X, Y, Z, A, B or C is added to the place the program stands at, which the program has to have
    /// set. The comments are kept after the words.
    fn converted(&mut self, n: usize, raw: &str) -> Result<Option<String>, String> {
        let (opt_relative, opt_inches) = (self.opts.convert_relative, self.opts.convert_inches);
        if !(opt_relative || opt_inches) {
            return Ok(None);
        }
        let w = words(raw, n)?;
        let has = |v: f64| w.iter().any(|&(l, x)| l == 'G' && x == v);
        for (a, b, on) in [(20.0, 21.0, opt_inches), (90.0, 91.0, opt_relative)] {
            if on && has(a) && has(b) {
                return Err(format!(
                    "line {n}: two codes of the same group on one line: a controller refuses it [word-repeated]"
                ));
            }
        }
        let code_here = (opt_inches && has(20.0)) || (opt_relative && has(91.0));
        if opt_inches && has(20.0) {
            (self.inches, self.was_inches) = (true, true);
        } else if opt_inches && has(21.0) {
            self.inches = false;
        }
        if opt_relative && has(91.0) {
            self.relative = true;
        } else if opt_relative && has(90.0) {
            self.relative = false;
        }
        if !(code_here || self.inches || self.relative) {
            return Ok(None);
        }
        // in a dwell, X is a time and not a length
        let dwell = has(4.0);
        let scale = if self.inches { MM_PER_INCH } else { 1.0 };
        let pos = [self.pos.0, self.pos.1, self.pos.2];
        let mut out = Vec::with_capacity(w.len());
        for &(letter, value) in &w {
            let value = match letter {
                'G' if opt_inches && value == 20.0 => 21.0,
                'G' if opt_relative && value == 91.0 => 90.0,
                'X' | 'Y' | 'Z' if !dwell => {
                    let k = match letter {
                        'X' => 0,
                        'Y' => 1,
                        _ => 2,
                    };
                    if !self.relative {
                        value * scale
                    } else if self.known[k] {
                        pos[k] + value * scale
                    } else {
                        return Err(unknown_start(n, letter));
                    }
                }
                'A' | 'B' | 'C' if self.relative && !dwell => {
                    let k = ROTARY.iter().position(|&r| r == letter).unwrap_or(0);
                    if !self.known_rot[k] {
                        return Err(unknown_start(n, letter));
                    }
                    self.rot[k] + value
                }
                'I' | 'J' | 'K' | 'R' | 'F' => value * scale,
                _ => value,
            };
            out.push(format!("{letter}{}", number(value)));
        }
        let mut line = out.join(" ");
        for comment in comments(raw) {
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(comment);
        }
        Ok(Some(line))
    }

    /// Counts a line that goes on as it is written, when its comment holds a character GRBL obeys at once.
    fn note_realtime(&mut self, n: usize, raw: &str) {
        if holds_realtime_comment(raw) {
            if self.report.realtime_lines == 0 {
                self.report.realtime_first_line = n;
            }
            self.report.realtime_lines += 1;
        }
    }

    /// Writes down the correction of one piece in the report.
    fn track(&mut self, shift: f64, a_shift: f64, b_shift: f64) {
        let report = &mut self.report;
        report.shift_min = report.shift_min.min(shift);
        report.shift_max = report.shift_max.max(shift);
        let table = shift - a_shift - b_shift;
        report.table_shift_min = report.table_shift_min.min(table);
        report.table_shift_max = report.table_shift_max.max(table);
        if a_shift != 0.0 {
            report.a_corrected += 1;
            if a_shift.abs() > report.a_shift_max.abs() {
                report.a_shift_max = a_shift;
            }
        }
        if b_shift != 0.0 {
            report.b_corrected += 1;
            if b_shift.abs() > report.b_shift_max.abs() {
                report.b_shift_max = b_shift;
            }
        }
        self.last_shift = shift;
    }
}

/// What `apply --json` prints: one JSON object with what the correction did (the fields of [`Report`]), whether it was a dry run and how many points of the map read
/// above or below their neighbours by more than the limit.
pub fn report_json(report: &Report, dry_run: bool, map_spikes: usize) -> String {
    use crate::surface::json_number as n;
    format!(
        "{{\"dry_run\":{},\"moves\":{},\"pieces_added\":{},\"shift_min\":{},\"shift_max\":{},\"a_corrected\":{},\"a_shift_max\":{},\"b_corrected\":{},\"b_shift_max\":{},\"outside_points\":{},\"outside_max_mm\":{},\"reference_outside_mm\":{},\"map_spikes\":{}}}",
        dry_run,
        report.moves,
        report.pieces_added,
        n(report.shift_min),
        n(report.shift_max),
        report.a_corrected,
        n(report.a_shift_max),
        report.b_corrected,
        n(report.b_shift_max),
        report.outside_points,
        n(report.outside_max_mm),
        n(report.reference_outside_mm),
        map_spikes
    )
}
