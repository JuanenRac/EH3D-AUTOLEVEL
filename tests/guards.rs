// =============================================================================
// EH3D-AUTOLEVEL - tests/guards.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! What must not get through unsaid: rapid moves that cross the table, subprograms, arcs with a wrong end, a stream that skips the checks of `apply`, files written over and maps that cannot be judged.

use eh3d_autolevel::arcs::Arc;
use eh3d_autolevel::gcode::{correct, ArcMode, Options};
use eh3d_autolevel::lang::Lang;
use eh3d_autolevel::report::{self, Check};
use eh3d_autolevel::stream::{send_program, SimMachine, StreamLimits};
use eh3d_autolevel::surface::Method;
use eh3d_autolevel::window::{Status, Window};
use eh3d_levelling::{Grid, HeightMap};
use std::path::PathBuf;
use std::process::Command;

/// A table 100 x 100 mm that rises `slope` mm for every mm along X.
fn slope(slope: f64) -> HeightMap {
    let mut m = HeightMap::new(Grid::new((0.0, 0.0, 100.0, 100.0), 5, 5));
    for i in 0..m.grid.len() {
        let (x, _) = m.grid.point(i);
        m.set(i, slope * x).unwrap();
    }
    m
}

fn scratch(tag: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("guards-{tag}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn file(dir: &std::path::Path, name: &str, text: &str) -> String {
    let path = dir.join(name);
    std::fs::write(&path, text).unwrap();
    path.to_string_lossy().into_owned()
}

fn run(args: &[&str]) -> (Option<i32>, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_eh3d-autolevel"))
        .args(args)
        .env("LC_ALL", "en_US.UTF-8")
        .output()
        .expect("the program runs");
    (
        o.status.code(),
        String::from_utf8_lossy(&o.stdout).into_owned(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
    )
}

#[test]
fn a_rapid_move_that_would_cross_the_table_is_refused_with_its_line() {
    let map = slope(0.01);
    let opts = Options::default();
    // the tool keeps the height of X0 and the table is 1 mm higher at X100
    let e = correct("G0 X0 Y0\nG0 Z0.5\nG0 X100\n", &map, &opts).unwrap_err();
    assert!(e.contains("line 3") && e.contains("cross the table"), "{e}");
    // with a Z on the line too: both ends are fine, the path between them is judged
    let mut bump = slope(0.0);
    let top = (0..bump.grid.len())
        .find(|&i| bump.grid.point(i) == (50.0, 0.0))
        .unwrap();
    bump.set(top, 1.0).unwrap();
    let e = correct("G0 X0 Y0 Z0.5\nG0 X100 Z0.6\n", &bump, &opts).unwrap_err();
    assert!(e.contains("line 2"), "{e}");
    // high enough, or downhill, it passes; so does a rapid move the program itself keeps at the surface or below
    assert!(correct("G0 X0 Y0\nG0 Z5\nG0 X100\n", &map, &opts).is_ok());
    assert!(correct("G0 X100 Y0\nG0 Z0.5\nG0 X0\n", &map, &opts).is_ok());
    assert!(correct("G0 X0 Y0\nG0 Z0\nG0 X100\n", &map, &opts).is_ok());
}

#[test]
fn a_subprogram_is_refused_with_its_line() {
    let map = slope(0.0);
    for line in ["M98 P100", "M97 P10", "O100"] {
        let program = format!("G0 X0 Y0\n{line}\nG1 X10\n");
        let e = correct(&program, &map, &Options::default()).unwrap_err();
        assert!(e.contains("line 2") && e.contains("subprogram"), "{e}");
    }
}

#[test]
fn the_end_of_a_large_arc_may_not_be_half_a_millimetre_off() {
    let off = |end_x: f64| {
        Arc::from_words(
            (100.0, 0.0),
            (end_x, 0.0),
            (Some(-100.0), Some(0.0)),
            None,
            true,
            false,
        )
    };
    assert!(off(-100.4).is_err());
    assert!(off(-100.01).is_ok());
    let cut = Options {
        arcs: ArcMode::Cut,
        ..Options::default()
    };
    let e = correct("G0 X100 Y0\nG3 X-100.4 Y0 I-100\n", &slope(0.0), &cut).unwrap_err();
    assert!(e.contains("not on the circle"), "{e}");
}

#[test]
fn a_stop_before_the_place_is_known_lifts_over_the_highest_point() {
    let map = slope(0.01);
    let mut machine = SimMachine::new(&map, (0.0, 0.0), Method::Bilinear);
    let outcome = send_program(
        "G0 Z5\nG1 X500 Y0 F100\n",
        &map,
        &Options::default(),
        StreamLimits::default(),
        &mut machine,
    )
    .unwrap();
    assert!(outcome.halt.is_some());
    assert_eq!(outcome.safe, ["M5", "G0 Z6.000"]);
}

#[test]
fn what_stream_keeps_cannot_be_levelled_again() {
    let dir = scratch("mark");
    let map = file(&dir, "map.txt", &slope(0.001).to_text());
    let program = file(&dir, "job.nc", "G0 Z5\nG0 X0 Y0\nG1 Z-0.1 F100\nG1 X10\n");
    let sent = dir.join("sent.nc").to_string_lossy().into_owned();
    let (code, o, e) = run(&["stream", &map, &program, "--out", &sent]);
    assert_eq!(code, Some(0), "{o}{e}");
    let again = dir.join("again.nc").to_string_lossy().into_owned();
    let (code, _, e) = run(&["apply", &map, &sent, &again]);
    assert_eq!(code, Some(1), "{e}");
    assert!(e.contains("already levelled"), "{e}");
}

#[test]
fn stream_keeps_the_rule_of_apply_for_doubtful_readings() {
    let dir = scratch("doubtful");
    let mut bad = slope(0.0);
    let middle = (0..bad.grid.len())
        .find(|&i| bad.grid.point(i) == (50.0, 50.0))
        .unwrap();
    bad.set(middle, 1.5).unwrap();
    let map = file(&dir, "map.txt", &bad.to_text());
    let program = file(&dir, "job.nc", "G0 Z5\nG0 X0 Y0\nG1 Z-0.1 F100\nG1 X10\n");
    let (code, o, e) = run(&["stream", &map, &program]);
    assert_eq!(code, Some(1), "{o}{e}");
    assert!(o.is_empty() && e.contains("--accept-doubtful"), "{o}{e}");
    let (code, o, e) = run(&["stream", &map, &program, "--accept-doubtful"]);
    assert_eq!(code, Some(0), "{o}{e}");
    let cfg = file(&dir, "a.cfg", "doubtful-readings = accept\n");
    let (code, _, e) = run(&["stream", &map, &program, "--config", &cfg]);
    assert_eq!(code, Some(0), "{e}");
}

#[test]
fn info_and_check_read_the_spike_limit_of_the_settings_file() {
    let dir = scratch("spike");
    let mut map = slope(0.0);
    let middle = (0..map.grid.len())
        .find(|&i| map.grid.point(i) == (50.0, 50.0))
        .unwrap();
    map.set(middle, 0.08).unwrap();
    let map = file(&dir, "map.txt", &map.to_text());
    let cfg = file(&dir, "a.cfg", "spike-mm = 0.05\n");
    let (_, out, _) = run(&["info", &map, "--config", &cfg]);
    assert!(out.contains("doubtful reading"), "{out}");
    assert_eq!(run(&["check", &map]).0, Some(0));
    let (code, o, e) = run(&["check", &map, "--config", &cfg]);
    assert_eq!(code, Some(1), "{o}{e}");
    // the option wins over the file
    let (code, o, e) = run(&["check", &map, "--config", &cfg, "--spike", "0.5"]);
    assert_eq!(code, Some(0), "{o}{e}");
}

#[test]
fn a_small_map_says_which_points_could_not_be_judged() {
    let mut map = HeightMap::new(Grid::new((0.0, 0.0, 10.0, 10.0), 2, 2));
    for (i, z) in [0.0, 0.0, 0.0, 3.0].into_iter().enumerate() {
        map.set(i, z).unwrap();
    }
    let check = Check::of(&map, 0.1);
    assert_eq!(check.unjudged, [1, 2, 3, 4]);
    for lang in Lang::ALL {
        let text = report::text("m", &map, &check, lang);
        assert!(text.contains('4') && !text.contains("{0}"), "{text}");
    }
    assert!(report::json("m", &check).contains("\"unjudged\":[1,2,3,4]"));
    // a map that is large enough says nothing about it, and neither does a check that is switched off
    assert!(Check::of(&slope(0.0), 0.1).unjudged.is_empty());
    assert!(Check::of(&map, 0.0).unjudged.is_empty());
}

#[test]
fn the_window_says_points_outside_the_map_and_marks_a_made_up_one() {
    let dir = scratch("window");
    let program = file(&dir, "job.nc", "G0 Z5\nG0 X0 Y0\nG1 Z-0.1 F100\nG1 X5000\n");
    let mut w = Window::new(Lang::En);
    assert!(w.open_program(program.as_ref()), "{:?}", w.status);
    assert!(w.simulate());
    let out = dir.join("out.nc");
    // this far outside nothing is written
    assert!(!w.export_program(&out), "{:?}", w.status);
    assert!(!out.exists());
    w.limits.outside_mm = 100_000.0;
    assert!(w.export_program(&out), "{:?}", w.status);
    let text = w.status.text(Lang::En);
    assert!(text.contains("outside the measured area"), "{text}");
    let written = std::fs::read_to_string(&out).unwrap();
    assert!(written.contains("SIMULATED height map"), "{written}");
}

#[test]
fn the_window_asks_before_it_replaces_a_file_that_is_not_its_own() {
    let dir = scratch("replace");
    let program = file(&dir, "job.nc", "G0 Z5\nG0 X0 Y0\nG1 Z-0.1 F100\nG1 X10\n");
    let other = file(&dir, "other.nc", "keep me\n");
    let notes = file(&dir, "notes.txt", "keep me too\n");
    let mut w = Window::new(Lang::En);
    assert!(w.open_program(program.as_ref()), "{:?}", w.status);
    assert!(w.simulate());
    assert!(!w.export_program(other.as_ref()));
    assert!(matches!(w.status, Status::Exists(_)), "{:?}", w.status);
    assert_eq!(std::fs::read_to_string(&other).unwrap(), "keep me\n");
    assert!(w.export_program(other.as_ref()), "{:?}", w.status);
    // its own result is replaced without a question
    assert!(w.export_program(other.as_ref()), "{:?}", w.status);
    assert!(!w.export_map(notes.as_ref()));
    assert_eq!(std::fs::read_to_string(&notes).unwrap(), "keep me too\n");
    assert!(w.export_map(notes.as_ref()), "{:?}", w.status);
}
