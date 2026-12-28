// =============================================================================
// EH3D-AUTOLEVEL - tests/convert.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! Relative distances (G91) and inches (G20) turned into absolute millimetres, arcs in the planes of G18 and G19, programs in Latin-1 and a height map opened from a `.eh3d` project in
//! the window. A converted program must give exactly the output of the same program written in absolute millimetres. Every file is made here from invented data. Tried on a computer
//! only: nothing has been run on a machine.

use eh3d_autolevel::eh3dfile::save_map;
use eh3d_autolevel::gcode::{correct, ArcMode, Options};
use eh3d_autolevel::lang::Lang;
use eh3d_autolevel::window::{Job, Window};
use eh3d_levelling::{Grid, HeightMap};
use eh3d_project::{NewProject, OpenOptions, Project, SaveOptions};
use std::path::{Path, PathBuf};
use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_eh3d-autolevel");

/// A table that rises 0.01 mm for every mm along X and 0.002 along Y.
fn table() -> HeightMap {
    let mut m = HeightMap::new(Grid::new((-100.0, -100.0, 100.0, 100.0), 5, 5));
    for i in 0..m.grid.len() {
        let (x, y) = m.grid.point(i);
        m.set(i, 0.01 * x + 0.002 * y).unwrap();
    }
    m
}

fn converting() -> Options {
    Options {
        convert_relative: true,
        convert_inches: true,
        decimals: 5,
        arcs: ArcMode::Cut,
        ..Options::default()
    }
}

fn output(program: &str, opts: &Options) -> String {
    correct(program, &table(), opts).unwrap().0
}

fn refusal(program: &str, opts: &Options) -> String {
    correct(program, &table(), opts).unwrap_err()
}

fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("convert_{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn a_program_in_inches_gives_the_output_of_the_same_program_in_millimetres() {
    let inches =
        "G20\nG90\n(a track)\nG0 X0.5 Y1 Z0.1\nG1 Z-0.004 F4\nG1 X1.5 Y1 ; along\nG2 X2 Y1.5 I0.5 J0\nG3 X1.5 Y1 R0.5\nG4 P1\nM2\n";
    let metric =
        "G21\nG90\n(a track)\nG0 X12.7 Y25.4 Z2.54\nG1 Z-0.1016 F101.6\nG1 X38.1 Y25.4 ; along\nG2 X50.8 Y38.1 I12.7 J0\nG3 X38.1 Y25.4 R12.7\nG4 P1\nM2\n";
    assert_eq!(output(inches, &converting()), output(metric, &converting()));
    // the decimals are raised for a program in inches, whatever the settings ask for
    let few = Options {
        decimals: 3,
        ..converting()
    };
    assert_eq!(output(inches, &few), output(metric, &converting()));
}

#[test]
fn a_relative_program_gives_the_output_of_the_same_program_in_absolute_distances() {
    let relative = "G90\nG0 X10 Y10 Z2\nG91\nG1 Z-2.1 F60\nG1 X20\nY5\nG2 X5 Y5 I5 J0\nG4 X1\nG1 X-5 Y-5 (back)\nG90\nG0 Z5\n";
    let absolute = "G90\nG0 X10 Y10 Z2\nG90\nG1 Z-0.1 F60\nG1 X30\nY15\nG2 X35 Y20 I5 J0\nG4 X1\nG1 X30 Y15 (back)\nG90\nG0 Z5\n";
    assert_eq!(
        output(relative, &converting()),
        output(absolute, &converting())
    );
    // both at once: relative distances in inches
    let both = "G90\nG0 X0 Y0 Z0.1\nG20 G91\nG1 X1\nG1 Y0.5\n";
    let plain = "G90\nG0 X0 Y0 Z0.1\nG21 G90\nG1 X25.4\nG1 Y12.7\n";
    assert_eq!(output(both, &converting()), output(plain, &converting()));
}

#[test]
fn nothing_is_converted_unless_it_is_asked_for_and_what_cannot_be_told_is_refused() {
    let plain = Options::default();
    let e = refusal("G0 X1\nG91\n", &plain);
    assert!(e.contains("line 2") && e.contains("G91") && e.contains("relative-distances"));
    let e = refusal("G20\n", &plain);
    assert!(
        e.contains("inches") && e.contains("inches = convert"),
        "{e}"
    );
    // a relative distance of an axis that the program has not set
    let e = refusal("G91\nG0 X5\n", &converting());
    assert!(
        e.contains("line 2") && e.contains("before the program has set"),
        "{e}"
    );
    let e = refusal("G0 X1\nG91\nG0 A5\n", &converting());
    assert!(e.contains("line 3") && e.contains("of A"), "{e}");
    for two in ["G20 G21\n", "G90 G91\n"] {
        let e = refusal(two, &converting());
        assert!(e.contains("word-repeated"), "{e}");
    }
    // where the tool stands may come from the start
    let started = Options {
        start: Some([1.0, 2.0, 3.0]),
        ..converting()
    };
    assert!(correct("G91\nG0 X5 Y5 Z1\n", &table(), &started).is_ok());
}

/// The (x, y, z) of the lines that are G1 moves.
fn moves(program: &str) -> Vec<(f64, f64, f64)> {
    let word = |line: &str, letter: char| -> f64 {
        line.split_whitespace()
            .find_map(|w| w.strip_prefix(letter))
            .and_then(|v| v.parse().ok())
            .unwrap()
    };
    program
        .lines()
        .filter(|l| l.contains("G1 ") && l.contains('X'))
        .map(|l| (word(l, 'X'), word(l, 'Y'), word(l, 'Z')))
        .collect()
}

/// The Z of the program, without the correction of the table.
fn program_z(p: (f64, f64, f64)) -> f64 {
    p.2 - 0.01 * p.0 - 0.002 * p.1
}

#[test]
fn an_arc_of_g18_is_a_circle_in_x_and_z_and_one_of_g19_in_y_and_z() {
    let o = converting();
    // G2 seen from the positive end of Y: from X0 to X10 by the side of negative Z
    let cut = moves(&output("G0 X0 Y0 Z0\nG18\nG2 X10 Z0 I5 K0 F100\n", &o));
    assert!(cut.len() > 4, "{cut:?}");
    for &p in &cut {
        let z = program_z(p);
        assert!(((p.0 - 5.0).hypot(z) - 5.0).abs() < 0.001, "{p:?}");
        assert!(z <= 0.001 && p.1 == 0.0, "{p:?}");
    }
    let last = cut[cut.len() - 1];
    assert!((last.0 - 10.0).abs() < 1e-9 && program_z(last).abs() < 0.001);
    // G2 seen from the positive end of X: from Y0 to Y10 by the side of positive Z, and X goes along in a straight line
    let cut = moves(&output("G0 X0 Y0 Z0\nG19\nG2 X2 Y10 J5 K0 F100\n", &o));
    for &p in &cut {
        let z = program_z(p);
        assert!(((p.1 - 5.0).hypot(z) - 5.0).abs() < 0.001, "{p:?}");
        assert!(z >= -0.001 && (-0.001..=2.001).contains(&p.0), "{p:?}");
    }
    assert!((cut[cut.len() - 1].0 - 2.0).abs() < 1e-9);
    // a full circle, then back to the plane of X and Y
    let out = output("G0 X0 Y0 Z0\nG18\nG3 I5 F100\nG17\nG2 X10 Y0 I5 J0\n", &o);
    assert!(out.contains("G18") && out.contains("G17"), "{out}");
}

#[test]
fn what_does_not_belong_to_the_plane_is_refused() {
    let o = converting();
    for (program, stray) in [
        ("G0 X0 Y0\nG18\nG2 X5 Z5 J2\n", "J"),
        ("G0 X0 Y0\nG19\nG2 Y5 Z5 I2\n", "I"),
    ] {
        let e = refusal(program, &o);
        assert!(
            e.contains("line 3") && e.contains(&format!("word {stray} is not of the plane")),
            "{e}"
        );
    }
    // the message names the two offsets of the plane
    let e = refusal("G0 X0 Y0\nG19\nG2 Y5 Z5\n", &o);
    assert!(e.contains("J and K"), "{e}");
    // without arcs the other planes stay refused
    let e = refusal("G18\n", &Options::default());
    assert!(e.contains("G18 is not supported"), "{e}");
}

#[test]
fn a_program_with_latin1_comments_is_levelled_and_anything_else_that_is_not_text_is_refused() {
    let dir = scratch("latin1");
    let map = dir.join("map.txt");
    std::fs::write(&map, table().to_text()).unwrap();
    let program = dir.join("job.nc");
    std::fs::write(
        &program,
        b"(Di\xe1metro 3 mm, \xd8)\nG0 X1 Y1 Z2\nG1 Z0 F50\n",
    )
    .unwrap();
    let out = dir.join("out.nc");
    let run = |input: &Path| {
        Command::new(BIN)
            .arg("apply")
            .arg(&map)
            .arg(input)
            .arg(&out)
            .output()
            .unwrap()
    };
    let done = run(&program);
    assert!(done.status.success(), "{done:?}");
    let written = std::fs::read_to_string(&out).unwrap();
    assert!(written.contains("(Di_metro 3 mm, _)"), "{written}");
    // a letter that is not ASCII outside a comment is refused with its line
    std::fs::write(&program, b"G0 X1\n\xe9 X2\n").unwrap();
    let refused = run(&program);
    let said = String::from_utf8_lossy(&refused.stderr).into_owned();
    assert!(
        !refused.status.success() && said.contains("line 2"),
        "{said}"
    );
    // UTF-16 and a file with a zero byte
    for bytes in [&b"\xff\xfeG\x000\x00"[..], &b"G0 X1\n\x00\xe9\n"[..]] {
        std::fs::write(&program, bytes).unwrap();
        let refused = run(&program);
        let said = String::from_utf8_lossy(&refused.stderr).into_owned();
        assert!(
            !refused.status.success() && said.contains("not text"),
            "{said}"
        );
    }
}

#[test]
fn the_command_line_converts_with_the_options_and_with_the_settings_file() {
    let dir = scratch("cli");
    let map = dir.join("map.txt");
    std::fs::write(&map, table().to_text()).unwrap();
    let program = dir.join("job.nc");
    std::fs::write(&program, "G20\nG0 X1 Y1 Z0.1\nG91\nG1 X0.5 F4\n").unwrap();
    let out = dir.join("out.nc");
    let settings = dir.join("autolevel.cfg");
    std::fs::write(
        &settings,
        "inches = convert\nrelative-distances = convert\n",
    )
    .unwrap();
    let run = |extra: &[&str]| {
        Command::new(BIN)
            .arg("apply")
            .args([&map, &program, &out])
            .args(extra)
            .output()
            .unwrap()
    };
    assert!(!run(&[]).status.success());
    assert!(run(&["--inches", "convert", "--relative", "convert"])
        .status
        .success());
    assert!(run(&["--config", settings.to_str().unwrap()])
        .status
        .success());
    let written = std::fs::read_to_string(&out).unwrap();
    assert!(
        written.contains("G21") && !written.contains("G20\n"),
        "{written}"
    );
    assert!(written.contains("X38.10000"), "{written}");
    let bad = run(&["--inches", "yes"]);
    assert_eq!(bad.status.code(), Some(2), "{bad:?}");
}

fn project(dir: &Path, maps: &[&str]) -> PathBuf {
    let path = dir.join("table.eh3d");
    let new = NewProject {
        id: "test-id".into(),
        name: "Invented table".into(),
        units: "millimetres".into(),
        created: None,
    };
    Project::create(
        &path,
        new,
        &OpenOptions::default(),
        &SaveOptions::default().atomic,
    )
    .unwrap();
    for name in maps {
        save_map(&path, name, &table().to_text(), 0.1, false).unwrap();
    }
    path
}

#[test]
fn the_window_opens_the_only_map_of_a_project_and_asks_when_there_are_several() {
    let one = project(&scratch("window_one"), &["bed"]);
    let mut w = Window::new(Lang::En);
    assert!(Job::OpenMap.extensions().contains(&"eh3d"));
    assert!(!Job::ExportMap.extensions().contains(&"eh3d"));
    assert!(w.run_job(Job::OpenMap, &one), "{:?}", w.status);
    assert_eq!(w.map_name().as_deref(), Some("table.eh3d / bed.txt"));
    assert!(w.project_choice().is_none());

    let two = project(&scratch("window_two"), &["bed", "jig"]);
    let mut w = Window::new(Lang::En);
    assert!(w.open_dropped(&two));
    assert!(w.map.is_none());
    let (asked, names) = w.project_choice().unwrap();
    assert!(asked.contains("table.eh3d"), "{asked}");
    assert_eq!(names, ["bed.txt", "jig.txt"]);
    assert!(w.open_project_map("jig.txt"), "{:?}", w.status);
    assert_eq!(w.map_name().as_deref(), Some("table.eh3d / jig.txt"));

    let none = project(&scratch("window_none"), &[]);
    let mut w = Window::new(Lang::En);
    assert!(!w.open_map(&none));
    assert!(w.status.is_problem() && w.map.is_none());
}

#[test]
fn the_window_never_writes_over_a_project_and_opens_a_latin1_program() {
    let dir = scratch("window_over");
    let kept = project(&dir, &["bed"]);
    let before = std::fs::read(&kept).unwrap();
    let program = dir.join("job.nc");
    std::fs::write(&program, b"(\xf1)\nG0 X1 Y1 Z2\nG1 Z0 F50\n").unwrap();
    let mut w = Window::new(Lang::En);
    assert!(w.open_program(&program), "{:?}", w.status);
    assert!(w.simulate());
    assert!(!w.export_program(&kept));
    assert!(!w.export_map(&kept));
    assert!(w.status.is_problem());
    assert_eq!(std::fs::read(&kept).unwrap(), before);
    assert!(w.export_program(&dir.join("out.nc")), "{:?}", w.status);
}
