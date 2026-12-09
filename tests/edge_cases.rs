// =============================================================================
// EH3D-AUTOLEVEL - tests/edge_cases.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! Edge cases found by looking for what breaks: a map with no width or no height with the bicubic method, heights so large that the program that is written has numbers nobody can send,
//! files that start with the mark of a UTF-8 file of Windows, the seed of `demo-map` that works out to 0 and the places of a template that a value can fill again. Random cases use a fixed seed.

use eh3d_autolevel::gcode::{correct, words, ArcMode, Options};
use eh3d_autolevel::lang::fill;
use eh3d_autolevel::stream::{HaltReason, StreamLimits, Streamer};
use eh3d_autolevel::surface::{bicubic, height, Method};
use eh3d_autolevel::window::read_limited;
use eh3d_levelling::{Grid, HeightMap};
use std::process::Command;

/// A small generator of numbers (xorshift64): the same sequence on every machine.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
}

fn run(args: &[&str]) -> (bool, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_eh3d-autolevel"))
        .args(args)
        .output()
        .expect("the program starts");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

fn map_of(
    area: (f64, f64, f64, f64),
    cols: usize,
    rows: usize,
    z: impl Fn(f64, f64) -> f64,
) -> HeightMap {
    let mut m = HeightMap::new(Grid::new(area, cols, rows));
    for i in 0..m.grid.len() {
        let (x, y) = m.grid.point(i);
        m.set(i, z(x, y)).unwrap();
    }
    m
}

// ---- a map with no width or no height ----

#[test]
fn a_map_with_no_width_is_read_by_the_bicubic_method_as_by_the_bilinear_one() {
    // probed along one line: X is the same everywhere
    let m = map_of((10.0, 0.0, 10.0, 40.0), 2, 5, |_, y| 0.01 * y);
    for y in [0.0, 5.0, 17.3, 40.0, -9.0, 80.0] {
        for x in [10.0, 0.0, 99.0, -4.5] {
            let cubic = bicubic(&m, x, y).unwrap_or(f64::NAN);
            let linear = height(&m, x, y, Method::Bilinear).unwrap();
            assert!(cubic.is_finite(), "({x}, {y}) -> {cubic}");
            if y == 0.0 || y == 40.0 {
                assert!(
                    (cubic - linear).abs() < 1e-9,
                    "({x}, {y}): {cubic} against {linear}"
                );
            }
        }
    }
}

#[test]
fn a_map_with_no_height_and_a_map_that_is_a_point_have_a_bicubic_height_too() {
    let row = map_of((0.0, 5.0, 60.0, 5.0), 4, 2, |x, _| 0.002 * x);
    assert!(bicubic(&row, 30.0, 5.0).unwrap().is_finite());
    assert!(bicubic(&row, 30.0, -100.0).unwrap().is_finite());
    let point = map_of((3.0, 3.0, 3.0, 3.0), 2, 2, |_, _| 0.2);
    for (x, y) in [(3.0, 3.0), (0.0, 0.0), (9.0, -9.0)] {
        assert!((bicubic(&point, x, y).unwrap() - 0.2).abs() < 1e-12);
    }
}

#[test]
fn a_program_is_levelled_with_the_bicubic_method_along_a_map_with_no_width() {
    let m = map_of((10.0, 0.0, 10.0, 40.0), 2, 5, |_, y| 0.01 * y);
    let opts = Options {
        method: Method::Bicubic,
        reference: (10.0, 0.0),
        ..Options::default()
    };
    let (out, r) = correct("G90 G21\nG0 X10 Y0\nG1 Z-1 F100\nG1 Y40\nM2\n", &m, &opts).unwrap();
    assert_eq!(r.moves, 2);
    assert!(out.contains("G1 X10.000 Y40.000 Z-0.600"), "{out}");
}

#[test]
fn a_point_that_is_not_a_number_has_no_bicubic_height() {
    let m = map_of((0.0, 0.0, 10.0, 10.0), 3, 3, |_, _| 0.0);
    for (x, y) in [
        (f64::NAN, 1.0),
        (1.0, f64::NAN),
        (f64::INFINITY, 1.0),
        (1.0, f64::NEG_INFINITY),
    ] {
        assert_eq!(bicubic(&m, x, y), None, "({x}, {y})");
        assert_eq!(height(&m, x, y, Method::Bilinear), None, "({x}, {y})");
    }
}

#[test]
fn random_maps_of_any_shape_have_a_finite_height_and_the_measured_one_at_their_points() {
    let mut rng = Rng(0x00C0_FFEE_1234_5678);
    for _ in 0..300 {
        let cols = 2 + rng.below(4);
        let rows = 2 + rng.below(4);
        let x0 = rng.below(50) as f64;
        let y0 = rng.below(50) as f64;
        let width = if rng.below(3) == 0 {
            0.0
        } else {
            10.0 + rng.below(90) as f64
        };
        let depth = if rng.below(3) == 0 {
            0.0
        } else {
            10.0 + rng.below(90) as f64
        };
        let mut m = HeightMap::new(Grid::new((x0, y0, x0 + width, y0 + depth), cols, rows));
        for i in 0..m.grid.len() {
            m.set(i, (rng.below(2001) as f64 - 1000.0) / 1000.0)
                .unwrap();
        }
        for _ in 0..8 {
            let x = (rng.below(2001) as f64 - 500.0) / 10.0;
            let y = (rng.below(2001) as f64 - 500.0) / 10.0;
            for method in [Method::Bilinear, Method::Bicubic] {
                let h = height(&m, x, y, method);
                assert!(
                    h.is_some_and(f64::is_finite),
                    "{method:?} at ({x}, {y}): {h:?}"
                );
            }
            if width == 0.0 {
                // every column is the same place
                assert_eq!(
                    bicubic(&m, x, y),
                    bicubic(&m, x0, y),
                    "no width, at ({x}, {y})"
                );
            }
            if depth == 0.0 {
                assert_eq!(
                    bicubic(&m, x, y),
                    bicubic(&m, x, y0),
                    "no height, at ({x}, {y})"
                );
            }
        }
        for i in 0..m.grid.len() {
            let (x, y) = m.grid.point(i);
            let (col, row) = (i % cols, i / cols);
            // with no width every point of a row is read as the one of the first column, and with no height every column as the one of the first row
            let (c, r) = (
                if width == 0.0 { 0 } else { col },
                if depth == 0.0 { 0 } else { row },
            );
            let want = m.get(r * cols + c).unwrap();
            for method in [Method::Bilinear, Method::Bicubic] {
                let got = height(&m, x, y, method).unwrap();
                assert!(
                    (got - want).abs() < 1e-9,
                    "{method:?} at point {i}: {got} against {want}"
                );
            }
        }
    }
}

// ---- heights and radii that no program can carry ----

/// 2 x 2 points over 10 x 10 mm: the row of Y0 at 0 and the row of Y10 at `high`.
fn tall_map(high: f64) -> HeightMap {
    map_of((0.0, 0.0, 10.0, 10.0), 2, 2, |_, y| {
        if y > 5.0 {
            high
        } else {
            0.0
        }
    })
}

#[test]
fn a_correction_beyond_the_limit_of_the_coordinates_is_refused_and_not_written_with_300_digits() {
    let program = "G90 G21\nG0 X0 Y0\nG1 Z-1 F100\nG1 Y10\nM2\n";
    for high in [1.0e300, -1.0e300, 2.0e6, -2.0e6, f64::MAX] {
        let err = correct(program, &tall_map(high), &Options::default()).unwrap_err();
        assert!(
            err.contains("line 4") && err.contains("beyond"),
            "{high}: {err}"
        );
    }
    // a rapid move that has a Z gets the same check
    let rapid = "G90 G21\nG0 X0 Y10 Z5\nM2\n";
    let err = correct(rapid, &tall_map(1.0e300), &Options::default()).unwrap_err();
    assert!(err.contains("line 2") && err.contains("beyond"), "{err}");
}

#[test]
fn a_correction_that_still_fits_in_the_limit_is_written() {
    let program = "G90 G21\nG0 X0 Y0\nG1 Z-1 F100\nG1 Y10\nM2\n";
    let (out, _) = correct(program, &tall_map(5.0e5), &Options::default()).unwrap();
    assert!(out.contains("G1 X0.000 Y10.000 Z499999.000"), "{out}");
}

#[test]
fn an_arc_of_a_huge_radius_that_leaves_the_limit_of_the_coordinates_is_refused() {
    let m = tall_map(0.0);
    let opts = Options {
        arcs: ArcMode::Cut,
        max_segment_mm: 100.0,
        ..Options::default()
    };
    let program = "G90 G21\nG0 X0 Y0\nG1 Z-1 F100\nG3 X0 Y0 I1000000 J0\nM2\n";
    let err = correct(program, &m, &opts).unwrap_err();
    assert!(err.contains("line 4") && err.contains("beyond"), "{err}");
}

#[test]
fn the_stream_stops_on_a_correction_beyond_the_limit_and_sends_nothing_of_the_line() {
    let m = tall_map(1.0e300);
    let opts = Options::default();
    let mut s = Streamer::new(&m, &opts, StreamLimits::default()).unwrap();
    for line in ["G90 G21", "G0 X0 Y0", "G1 Z-1 F100"] {
        s.line(line).unwrap();
    }
    let sent = s.lines_sent();
    let halt = s.line("G1 Y10").unwrap_err();
    assert_eq!(halt.line, 4);
    assert!(
        matches!(&halt.reason, HaltReason::Refused(why) if why.contains("beyond")),
        "{halt:?}"
    );
    assert_eq!(s.lines_sent(), sent);
    // a stopped stream stays stopped
    assert_eq!(s.line("G0 Z5").unwrap_err(), halt);
}

// ---- random programs over maps with all kinds of heights ----

const XS: [&str; 8] = [
    "X10", "X-3", "X50", "X99", "X0", "X40.25", "X999999", "X1000001",
];
const YS: [&str; 8] = [
    "Y0", "Y12.5", "Y-3", "Y77", "Y100", "Y40.25", "Y-999999", "Y1000001",
];
const ZS: [&str; 8] = [
    "Z-0.1",
    "Z5",
    "Z0",
    "Z-2.5",
    "Z1",
    "Z-1000000",
    "Z999999",
    "Z-1000001",
];
const JUNK: [&str; 12] = [
    "G90", "G21", "G91", "F100", "M3", "M5", "S1000", "N12", "(a note)", "G1", "X5", "G0",
];

fn pick<'a>(rng: &mut Rng, list: &[&'a str]) -> &'a str {
    list[rng.below(list.len())]
}

fn random_program(rng: &mut Rng) -> String {
    let mut text = String::from("G90 G21\nG0 X0 Y0\n");
    for _ in 0..2 + rng.below(5) {
        let line = match rng.below(10) {
            // a straight move with the axes it has
            0..=6 => {
                let mut words = vec![pick(rng, &["G0", "G1", "G1"])];
                for list in [&XS, &YS, &ZS] {
                    if rng.below(2) == 0 {
                        words.push(pick(rng, list));
                    }
                }
                words.join(" ")
            }
            // an arc, by its centre or by its radius
            7..=8 => {
                let mut words = vec![pick(rng, &["G2", "G3"]), pick(rng, &XS), pick(rng, &YS)];
                if rng.below(2) == 0 {
                    words.push(pick(rng, &["I5", "J-5", "I1000000", "J20"]));
                } else {
                    words.push(pick(rng, &["R10", "R-3", "R60", "R0"]));
                }
                words.join(" ")
            }
            // words that have nothing to do with each other
            _ => (0..1 + rng.below(3))
                .map(|_| pick(rng, &JUNK))
                .collect::<Vec<_>>()
                .join(" "),
        };
        text.push_str(&line);
        text.push('\n');
    }
    text
}

#[test]
fn nothing_that_is_written_is_beyond_the_limit_whatever_the_heights_of_the_map() {
    let calm = [0.0, 0.3, -0.2, 0.1];
    let wild = [0.0, 3.0e5, -3.0e5, 9.0e5, -9.0e5, 1.0e300, -1.0e300];
    let mut rng = Rng(0x00DD_BA11_DEAD_BEEF);
    let (mut written, mut refused) = (0, 0);
    for _ in 0..200 {
        let mut m = HeightMap::new(Grid::new((0.0, 0.0, 100.0, 100.0), 3, 3));
        let heights: &[f64] = if rng.below(3) == 0 { &wild } else { &calm };
        for i in 0..m.grid.len() {
            m.set(i, heights[rng.below(heights.len())]).unwrap();
        }
        let opts = Options {
            method: if rng.below(2) == 0 {
                Method::Bilinear
            } else {
                Method::Bicubic
            },
            arcs: if rng.below(2) == 0 {
                ArcMode::Cut
            } else {
                ArcMode::Refuse
            },
            max_segment_mm: [250.0, 500.0, 1000.0, 2000.0][rng.below(4)],
            reference: (rng.below(100) as f64, rng.below(100) as f64),
            ..Options::default()
        };
        match correct(&random_program(&mut rng), &m, &opts) {
            Err(_) => refused += 1,
            Ok((out, _)) => {
                written += 1;
                assert!(!out.contains("inf") && !out.contains("NaN"), "{out}");
                for (n, line) in out.lines().enumerate() {
                    let Ok(w) = words(line, n + 1) else { continue };
                    for (letter, value) in w {
                        if matches!(letter, 'X' | 'Y' | 'Z') {
                            assert!(
                                value.is_finite() && value.abs() <= 1.0e6,
                                "line {}: {line}",
                                n + 1
                            );
                        }
                    }
                }
            }
        }
    }
    assert!(
        written > 10 && refused > 10,
        "{written} written, {refused} refused"
    );
}

// ---- the mark of a UTF-8 file of Windows ----

fn tmp(name: &str) -> String {
    format!("{}/edge-{name}", env!("CARGO_TARGET_TMPDIR"))
}

fn with_mark(from: &str, to: &str) {
    let text = std::fs::read_to_string(from).unwrap();
    std::fs::write(to, format!("\u{feff}{text}")).unwrap();
}

#[test]
fn a_file_that_starts_with_the_utf8_mark_is_read_without_it() {
    let plain = tmp("plain.txt");
    let marked = tmp("marked.txt");
    std::fs::write(&plain, "levelling 1\n").unwrap();
    with_mark(&plain, &marked);
    assert_eq!(
        read_limited(std::path::Path::new(&marked), 1000).unwrap(),
        "levelling 1\n"
    );
    assert_eq!(
        read_limited(std::path::Path::new(&plain), 1000).unwrap(),
        "levelling 1\n"
    );
    // a mark in the middle of a file is not touched
    std::fs::write(&marked, "a\u{feff}b").unwrap();
    assert_eq!(
        read_limited(std::path::Path::new(&marked), 1000).unwrap(),
        "a\u{feff}b"
    );
}

#[test]
fn a_map_and_a_program_with_the_utf8_mark_are_read_by_the_commands() {
    let map = tmp("map.txt");
    let prog = tmp("prog.nc");
    let marked_map = tmp("map-marked.txt");
    let marked_prog = tmp("prog-marked.nc");
    let (ok, _, e) = run(&["demo-map", &map, "0", "0", "100", "100", "3", "3"]);
    assert!(ok, "{e}");
    std::fs::write(&prog, "G90 G21\nG0 X0 Y0\nG1 Z-0.1 F100\nG1 X50 Y0\nM2\n").unwrap();
    with_mark(&map, &marked_map);
    with_mark(&prog, &marked_prog);
    let (ok, out, e) = run(&["info", &marked_map]);
    assert!(ok, "{e}");
    assert!(out.contains("9 of 9 points measured"), "{out}");
    let (ok, out, e) = run(&["apply", "--dry-run", &marked_map, &marked_prog]);
    assert!(ok, "{e}");
    assert!(out.contains("dry run, nothing written"), "{out}");
    let (ok, _, e) = run(&["stream", &marked_map, &marked_prog]);
    assert!(ok, "{e}");
}

#[test]
fn a_map_with_a_single_column_is_an_error_and_not_a_panic() {
    let bad = tmp("one-column.txt");
    std::fs::write(&bad, "levelling 1\ngrid 0 0 10 10 1 3\n0.0\n0.1\n0.2\n").unwrap();
    let (ok, _, e) = run(&["info", &bad]);
    assert!(!ok);
    assert!(e.starts_with("error:") && !e.contains("panicked"), "{e}");
}

// ---- demo-map ----

fn demo_values(name: &str, extra: &[&str]) -> HeightMap {
    let path = tmp(name);
    let mut args = vec!["demo-map", path.as_str(), "0", "0", "40", "40", "4", "4"];
    args.extend_from_slice(extra);
    let (ok, _, e) = run(&args);
    assert!(ok, "{e}");
    HeightMap::from_text(&std::fs::read_to_string(&path).unwrap()).unwrap()
}

#[test]
fn the_seed_that_works_out_to_zero_still_gives_a_noise_that_changes_from_point_to_point() {
    // 11400714819323198485 is the constant that the seed is mixed with: the generator would start at 0 and stay there
    let plain = demo_values("noise-none.txt", &[]);
    let noisy = demo_values(
        "noise-zero-state.txt",
        &["--noise", "0.5", "--seed", "11400714819323198485"],
    );
    let diffs: Vec<f64> = (0..plain.grid.len())
        .map(|i| noisy.get(i).unwrap() - plain.get(i).unwrap())
        .collect();
    let lo = diffs.iter().copied().fold(f64::INFINITY, f64::min);
    let hi = diffs.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    assert!(
        hi - lo > 0.1,
        "the noise is the same at every point: {diffs:?}"
    );
    assert!(diffs.iter().all(|d| d.abs() <= 0.5001), "{diffs:?}");
}

#[test]
fn the_same_seed_gives_the_same_map_and_another_seed_another() {
    let a = demo_values("seed-a.txt", &["--noise", "0.2", "--seed", "7"]);
    let b = demo_values("seed-b.txt", &["--noise", "0.2", "--seed", "7"]);
    let c = demo_values("seed-c.txt", &["--noise", "0.2", "--seed", "8"]);
    assert_eq!(a, b);
    assert_ne!(a, c);
}

// ---- the places of a template ----

#[test]
fn a_value_that_looks_like_a_place_is_not_filled_again() {
    assert_eq!(fill("{0} {1}", &["{1}", "x"]), "{1} x");
    assert_eq!(fill("{1} {0}", &["a{1}", "b"]), "b a{1}");
    assert_eq!(fill("{0}{0}", &["a"]), "aa");
}

#[test]
fn a_place_without_a_value_and_what_is_not_a_place_stay_as_they_are() {
    assert_eq!(fill("{2}", &["a"]), "{2}");
    assert_eq!(fill("{", &[]), "{");
    assert_eq!(fill("}{", &[]), "}{");
    assert_eq!(fill("{x} {0}", &["a"]), "{x} a");
    assert_eq!(fill("{+0}{ 0}{}", &["a"]), "{+0}{ 0}{}");
    assert_eq!(fill("{{0}}", &["a"]), "{a}");
    assert_eq!(fill("é{0}日{1}", &["a", "b"]), "éa日b");
    assert_eq!(fill("", &["a"]), "");
}
