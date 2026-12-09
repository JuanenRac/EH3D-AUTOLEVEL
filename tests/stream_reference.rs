// =============================================================================
// EH3D-AUTOLEVEL - tests/stream_reference.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! `stream` refuses a reference point that lies outside the measured area, as `apply` does, unless `--allow-reference-outside` is given: nothing is kept (`--out` is not written) and the
//! run does not pass.

use std::path::Path;
use std::process::Command;

const PROGRAM: &str = "G90 G21\nG0 Z5\nG0 X0 Y0\nM3 S1000\nG1 Z-0.5 F100\nG1 X60 Y0 F300\nG1 X60 Y40\nG0 Z5\nM5\nM2\n";

fn run(args: &[&str]) -> (Option<i32>, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_eh3d-autolevel"))
        .args(args)
        .env("LC_ALL", "en_US.UTF-8")
        .output()
        .expect("the program starts");
    (
        o.status.code(),
        String::from_utf8_lossy(&o.stdout).into_owned(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
    )
}

/// A map of 0..100 mm in both axes, a program and the name of an output file that does not exist.
fn files(tag: &str) -> (String, String, String) {
    let dir = env!("CARGO_TARGET_TMPDIR");
    let map = format!("{dir}/streamref-{tag}-map.txt");
    let prog = format!("{dir}/streamref-{tag}-in.nc");
    let out = format!("{dir}/streamref-{tag}-out.nc");
    assert_eq!(
        run(&["demo-map", &map, "0", "0", "100", "100", "5", "5"]).0,
        Some(0)
    );
    std::fs::write(&prog, PROGRAM).unwrap();
    let _ = std::fs::remove_file(&out);
    (map, prog, out)
}

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    /// A number from -50 to 150 with two decimals.
    fn coordinate(&mut self) -> f64 {
        (self.next() % 20_001) as f64 / 100.0 - 50.0
    }
}

#[test]
fn a_stream_with_the_reference_outside_is_refused_and_keeps_nothing() {
    let (map, prog, out) = files("refused");
    let (code, o, e) = run(&["stream", &map, &prog, "--ref", "150,50", "--out", &out]);
    assert_eq!(code, Some(1), "{o}{e}");
    assert!(e.contains("--allow-reference-outside"), "{e}");
    assert!(e.contains("50.00"), "it says how far outside: {e}");
    assert!(o.is_empty(), "no result is printed: {o}");
    assert!(!Path::new(&out).exists(), "nothing is written");
}

#[test]
fn a_json_stream_with_the_reference_outside_prints_no_report() {
    let (map, prog, _) = files("json");
    let (code, o, e) = run(&["stream", &map, &prog, "--ref", "-3,50", "--json"]);
    assert_eq!(code, Some(1), "{o}{e}");
    assert!(o.is_empty(), "{o}");
    assert!(e.contains("3.00"), "{e}");
}

#[test]
fn the_flag_lets_the_stream_run_and_it_is_still_inconclusive() {
    let (map, prog, out) = files("allowed");
    let args = [
        "stream",
        &map,
        &prog,
        "--ref",
        "150,50",
        "--allow-reference-outside",
        "--out",
        &out,
    ];
    let (code, o, e) = run(&args);
    assert_eq!(code, Some(2), "{o}{e}");
    assert!(e.contains("Inconclusive"), "{e}");
    assert!(
        Path::new(&out).exists(),
        "the lines that were sent are kept"
    );
    let (code, o, _) = run(&[
        "stream",
        &map,
        &prog,
        "--ref",
        "150,50",
        "--allow-reference-outside",
        "--json",
    ]);
    assert_eq!(code, Some(2));
    assert!(o.contains("\"not_checked\":1"), "{o}");
}

#[test]
fn a_reference_inside_the_area_needs_no_flag_and_the_flag_changes_nothing() {
    let (map, prog, _) = files("inside");
    let plain = run(&["stream", &map, &prog, "--ref", "50,50", "--json"]);
    assert_eq!(plain.0, Some(0), "{}{}", plain.1, plain.2);
    let flagged = run(&[
        "stream",
        &map,
        &prog,
        "--ref",
        "50,50",
        "--json",
        "--allow-reference-outside",
    ]);
    assert_eq!(plain, flagged);
}

#[test]
fn the_edge_and_the_corners_are_inside_and_a_hair_beyond_is_outside() {
    let (map, prog, _) = files("edge");
    for r in ["0,0", "100,100", "0,100", "100,0", "100,50", "50,0"] {
        let (code, o, e) = run(&["stream", &map, &prog, "--ref", r, "--json"]);
        assert_ne!(code, Some(1), "--ref {r} is on the edge: {o}{e}");
        assert!(!e.contains("--allow-reference-outside"), "{r}: {e}");
    }
    for r in [
        "100.001,50",
        "-0.001,50",
        "50,100.001",
        "50,-0.001",
        "100.001,100.001",
        "1e300,0",
        "-1e300,-1e300",
    ] {
        let (code, o, e) = run(&["stream", &map, &prog, "--ref", r, "--json"]);
        assert_eq!(code, Some(1), "--ref {r}: {o}{e}");
        assert!(e.contains("--allow-reference-outside"), "{r}: {e}");
    }
}

#[test]
fn a_reference_that_is_not_a_number_is_an_error_and_not_a_panic() {
    let (map, prog, _) = files("nan");
    for r in ["nan,0", "0,inf", "abc", "1,2,3", ",", "5,", ""] {
        let (code, o, e) = run(&["stream", &map, &prog, "--ref", r]);
        assert_eq!(code, Some(1), "--ref {r:?}: {o}{e}");
        assert!(!e.contains("panicked"), "{e}");
    }
}

#[test]
fn the_refusal_comes_before_a_stop_of_the_stream() {
    // the program also leaves the measured area, which would stop the stream with 2: the guess of the reference is what is said
    let (map, _, out) = files("both");
    let prog = format!("{}/streamref-both-far.nc", env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(
        &prog,
        "G90 G21\nG0 Z5\nG0 X0 Y0\nG1 Z-0.5 F100\nG1 X500 Y0 F300\nM2\n",
    )
    .unwrap();
    let (code, o, e) = run(&["stream", &map, &prog, "--ref", "150,50", "--out", &out]);
    assert_eq!(code, Some(1), "{o}{e}");
    assert!(e.contains("--allow-reference-outside"), "{e}");
    assert!(!Path::new(&out).exists());
}

#[test]
fn the_message_is_in_every_language() {
    let (map, prog, _) = files("lang");
    for lang in [
        "en_US.UTF-8",
        "es_ES.UTF-8",
        "de_DE.UTF-8",
        "fr_FR.UTF-8",
        "it_IT.UTF-8",
        "ja_JP.UTF-8",
        "zh_CN.UTF-8",
        "pt_PT.UTF-8",
    ] {
        let o = Command::new(env!("CARGO_BIN_EXE_eh3d-autolevel"))
            .args(["stream", &map, &prog, "--ref", "150,50"])
            .env("LC_ALL", lang)
            .output()
            .unwrap();
        let e = String::from_utf8_lossy(&o.stderr);
        assert_eq!(o.status.code(), Some(1), "{lang}: {e}");
        assert!(e.contains("--allow-reference-outside"), "{lang}: {e}");
        assert!(e.contains("50.00"), "{lang}: {e}");
        assert!(!e.contains("{0}"), "{lang}: {e}");
    }
}

#[test]
fn stream_and_apply_agree_on_every_reference_point_of_a_seeded_run() {
    let (map, prog, _) = files("fuzz");
    let applied = format!("{}/streamref-fuzz-applied.nc", env!("CARGO_TARGET_TMPDIR"));
    let mut rng = Rng(0x5EED_A17E_0037);
    let (mut outside, mut inside) = (0, 0);
    for _ in 0..60 {
        let (x, y) = (rng.coordinate(), rng.coordinate());
        let r = format!("{x},{y}");
        let is_outside = !(0.0..=100.0).contains(&x) || !(0.0..=100.0).contains(&y);
        let s = run(&["stream", &map, &prog, "--ref", &r, "--json"]);
        let a = run(&["apply", &map, &prog, &applied, "--ref", &r]);
        let refused = |e: &str| e.contains("--allow-reference-outside");
        assert_eq!(
            refused(&s.2),
            is_outside,
            "stream --ref {r}: {}{}",
            s.1,
            s.2
        );
        assert_eq!(refused(&a.2), is_outside, "apply --ref {r}: {}{}", a.1, a.2);
        if is_outside {
            outside += 1;
            assert_eq!(s.0, Some(1), "{r}");
            assert!(s.1.is_empty(), "{r}: {}", s.1);
            // the flag always lets it through, to the inconclusive end
            let f = run(&[
                "stream",
                &map,
                &prog,
                "--ref",
                &r,
                "--json",
                "--allow-reference-outside",
            ]);
            assert!(f.0 == Some(2) || f.0 == Some(0), "{r}: {:?}", f);
            assert!(!refused(&f.2), "{r}: {}", f.2);
        } else {
            inside += 1;
            assert_ne!(s.0, Some(1), "{r}: {}{}", s.1, s.2);
        }
    }
    assert!(
        outside > 10 && inside > 10,
        "{outside} outside, {inside} inside"
    );
}
