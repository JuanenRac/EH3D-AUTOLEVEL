// =============================================================================
// EH3D-AUTOLEVEL - tests/unknown_axis.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! A cut before the program has said where X and Y are: refused by the program unless the setting says to take them as 0.

use eh3d_autolevel::config::{default_file, parse, parse_unknown_axis, Settings};
use eh3d_autolevel::gcode::{correct, Options, UnknownAxis};
use eh3d_levelling::{Grid, HeightMap};

fn flat() -> HeightMap {
    let mut m = HeightMap::new(Grid::new((0.0, 0.0, 100.0, 100.0), 3, 3));
    for i in 0..m.grid.len() {
        m.set(i, 0.0).unwrap();
    }
    m
}

fn refusing() -> Options {
    Options {
        unknown_axis: UnknownAxis::Refuse,
        ..Options::default()
    }
}

#[test]
fn the_program_refuses_by_default_and_the_library_takes_zero_when_told_nothing() {
    assert_eq!(Settings::default().unknown_axis, UnknownAxis::Refuse);
    assert_eq!(Options::default().unknown_axis, UnknownAxis::AssumeZero);
    let program = "G90 G21\nG1 X10 F100\nM2\n";
    assert!(correct(program, &flat(), &Options::default()).is_ok());
}

#[test]
fn with_refuse_a_cut_that_leaves_out_an_axis_not_set_yet_is_refused_with_its_line() {
    let program = "G90 G21\nG1 X10 F100\nM2\n";
    let error = correct(program, &flat(), &refusing()).unwrap_err();
    assert!(
        error.contains("line 2") && error.contains("leaves out Y"),
        "{error}"
    );
}

#[test]
fn with_refuse_a_program_that_sets_every_axis_first_is_corrected() {
    let program = "G90 G21\nG0 X0 Y0 Z5\nG1 X10 F100\nG1 Z-1\nM2\n";
    assert!(correct(program, &flat(), &refusing()).is_ok());
}

#[test]
fn with_refuse_a_lift_and_a_rapid_that_leave_out_axes_pass_and_a_cut_before_x_and_y_does_not() {
    let program = "G90 G21\nG0 Z5\nG0 X10 Y10\nG1 Z-0.1 F100\nG1 X20\nM2\n";
    let (out, _) = correct(program, &flat(), &refusing()).unwrap();
    assert!(out.starts_with("G90 G21\nG0 Z5.000\n"), "{out}");
    let error = correct("G90 G21\nG1 Z-0.1 F100\n", &flat(), &refusing()).unwrap_err();
    assert!(
        error.contains("line 2") && error.contains("leaves out X"),
        "{error}"
    );
}

#[test]
fn the_command_line_refuses_a_first_cut_without_x_and_y_unless_told_to_take_zero() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("unknown_axis_cli");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let (map, program, out) = (dir.join("map.txt"), dir.join("job.nc"), dir.join("out.nc"));
    std::fs::write(&map, flat().to_text()).unwrap();
    std::fs::write(&program, "G90 G21\nG1 Z-0.1 F100\nM2\n").unwrap();
    let run = |extra: &[&str]| {
        std::process::Command::new(env!("CARGO_BIN_EXE_eh3d-autolevel"))
            .arg("apply")
            .args([&map, &program, &out])
            .args(extra)
            .env("LANG", "en")
            .output()
            .unwrap()
    };
    let refused = run(&[]);
    let said = String::from_utf8_lossy(&refused.stderr).into_owned();
    assert!(
        !refused.status.success() && said.contains("unknown-axis"),
        "{said}"
    );
    assert!(!out.exists());
    assert!(run(&["--unknown-axis", "assume-zero"]).status.success());
}

#[test]
fn the_setting_reads_and_writes_back() {
    assert_eq!(parse_unknown_axis("Refuse").unwrap(), UnknownAxis::Refuse);
    assert!(parse_unknown_axis("guess").is_err());
    assert_eq!(
        parse("unknown-axis = refuse\n").unwrap().unknown_axis,
        UnknownAxis::Refuse
    );
    assert!(parse("unknown-axis = refuse\nunknown-axis = refuse\n").is_err());
    assert_eq!(parse(&default_file()).unwrap(), Settings::default());
    assert!(default_file().contains("unknown-axis = refuse\n"));
}
