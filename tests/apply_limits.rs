// =============================================================================
// EH3D-AUTOLEVEL - tests/apply_limits.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The limits `apply` keeps before it writes a levelled program: a map with a reading millimetres off (a probe that slipped) is refused, and so is a correction beyond
//! `apply-max-shift-mm` or a Z below `apply-min-z-mm`; a bad corner of the map is the point that is told, not its good neighbours. The library check and the command line.

use eh3d_autolevel::apply_limits::{
    check, parse_doubtful, parse_max_shift, parse_min_z, ApplyLimits, Doubtful, Refusal,
    DEFAULT_APPLY_MAX_SHIFT_MM, DEFAULT_APPLY_MIN_Z_MM,
};
use eh3d_autolevel::config::{default_file, parse};
use eh3d_autolevel::gcode::{correct, AAxisCompensation, Options};
use eh3d_autolevel::lang::Lang;
use eh3d_autolevel::surface::spikes;
use eh3d_levelling::{Grid, HeightMap};
use std::process::Command;

/// A cut along the diagonal of a 20 x 20 mm board, 0.1 mm deep.
const PROGRAM: &str = "G21\nG90\nG0 Z2\nG0 X0 Y0\nG1 Z-0.1 F100\nG1 X20 Y20 F300\nG0 Z2\nM2\n";

/// A flat 3 x 3 map of 20 x 20 mm whose point `bad` (from 0) reads `z`.
fn map_with(bad: usize, z: f64) -> HeightMap {
    let mut m = HeightMap::new(Grid::new((0.0, 0.0, 20.0, 20.0), 3, 3));
    for i in 0..m.grid.len() {
        m.set(i, if i == bad { z } else { 0.0 }).unwrap();
    }
    m
}

fn run(args: &[&str]) -> (Option<i32>, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_eh3d-autolevel"))
        .args(args)
        .env("LANG", "en")
        .output()
        .expect("the program runs");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

fn scratch(name: &str) -> std::path::PathBuf {
    let dir =
        std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("apply_limits_{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

// ---- the check ----

#[test]
fn a_probe_that_slipped_is_refused_as_a_doubtful_reading_before_anything_else() {
    let map = map_with(4, -3.0);
    let (out, r) = correct(PROGRAM, &map, &Options::default()).unwrap();
    let doubtful = spikes(&map, 0.1);
    let refusal = check(&r, &out, &doubtful, &ApplyLimits::default()).unwrap_err();
    assert!(
        matches!(refusal, Refusal::Doubtful { count: 1, first } if first.index == 4),
        "{refusal:?}"
    );
}

#[test]
fn accepted_doubtful_readings_still_meet_the_limit_of_the_correction() {
    let map = map_with(4, -3.0);
    let (out, r) = correct(PROGRAM, &map, &Options::default()).unwrap();
    let limits = ApplyLimits {
        doubtful: Doubtful::Accept,
        ..ApplyLimits::default()
    };
    let refusal = check(&r, &out, &spikes(&map, 0.1), &limits).unwrap_err();
    match refusal {
        Refusal::ShiftTooLarge { shift_mm, limit_mm } => {
            assert!(shift_mm < -2.0, "{shift_mm}");
            assert_eq!(limit_mm, DEFAULT_APPLY_MAX_SHIFT_MM);
        }
        other => panic!("{other:?}"),
    }
    // with no limit of the correction, the floor of Z is the last guard
    let deep = ApplyLimits {
        doubtful: Doubtful::Accept,
        max_shift_mm: 0.0,
        min_z_mm: -1.0,
        ..ApplyLimits::default()
    };
    let refusal = check(&r, &out, &[], &deep).unwrap_err();
    assert!(
        matches!(refusal, Refusal::TooDeep { z_mm, limit_mm, .. } if z_mm < -1.0 && limit_mm == -1.0),
        "{refusal:?}"
    );
    // and with every limit open the program passes
    let open = ApplyLimits {
        doubtful: Doubtful::Accept,
        max_shift_mm: 0.0,
        min_z_mm: -1000.0,
        ..ApplyLimits::default()
    };
    assert!(check(&r, &out, &[], &open).is_ok());
}

#[test]
fn a_good_map_passes_with_the_defaults() {
    let map = map_with(4, 0.05);
    let (out, r) = correct(PROGRAM, &map, &Options::default()).unwrap();
    assert!(check(&r, &out, &spikes(&map, 0.1), &ApplyLimits::default()).is_ok());
}

#[test]
fn the_refusals_are_told_in_the_eight_languages() {
    let map = map_with(4, -3.0);
    let first = spikes(&map, 0.1)[0];
    for refusal in [
        Refusal::OutsideMap {
            distance_mm: 3.0,
            limit_mm: 1.0,
        },
        Refusal::Doubtful { count: 1, first },
        Refusal::ShiftTooLarge {
            shift_mm: -2.5,
            limit_mm: 2.0,
        },
        Refusal::TooDeep {
            line: 6,
            z_mm: -12.0,
            limit_mm: -10.0,
        },
    ] {
        let english = refusal.text(Lang::En);
        for lang in Lang::ALL {
            let text = refusal.text(lang);
            assert!(!text.contains('{'), "{lang:?}: {text}");
            if lang != Lang::En {
                assert_ne!(text, english, "{lang:?}");
            }
        }
    }
}

// ---- the settings ----

#[test]
fn the_keys_have_conservative_defaults_and_ranges() {
    let d = ApplyLimits::default();
    assert_eq!(
        (d.max_shift_mm, d.min_z_mm, d.doubtful),
        (
            DEFAULT_APPLY_MAX_SHIFT_MM,
            DEFAULT_APPLY_MIN_Z_MM,
            Doubtful::Refuse
        )
    );
    let s = parse("apply-max-shift-mm = 0.5\napply-min-z-mm = -3\ndoubtful-readings = accept\n")
        .unwrap();
    assert_eq!(
        (s.apply.max_shift_mm, s.apply.min_z_mm, s.apply.doubtful),
        (0.5, -3.0, Doubtful::Accept)
    );
    assert_eq!(parse_max_shift("0").unwrap(), 0.0);
    for bad in ["-1", "0.0001", "101", "x", "NaN"] {
        assert!(parse_max_shift(bad).is_err(), "{bad}");
    }
    for bad in ["1", "-1001", "inf", ""] {
        assert!(parse_min_z(bad).is_err(), "{bad}");
    }
    assert!(parse_doubtful("maybe").is_err());
    assert!(parse("apply-max-shift-mm = 1\napply-max-shift-mm = 2\n").is_err());
    let file = default_file();
    assert!(file.contains("\napply-max-shift-mm = 2\n"), "{file}");
    assert!(file.contains("\napply-min-z-mm = -10\n"), "{file}");
    assert!(file.contains("\ndoubtful-readings = refuse\n"), "{file}");
    assert_eq!(parse(&file).unwrap().apply, ApplyLimits::default());
}

// ---- the command line ----

#[test]
fn apply_writes_nothing_with_a_reading_that_would_drive_the_tool_into_the_board() {
    let dir = scratch("slipped");
    let (map, prog, out) = (dir.join("map.txt"), dir.join("in.nc"), dir.join("out.nc"));
    std::fs::write(&map, map_with(4, -3.0).to_text()).unwrap();
    std::fs::write(&prog, PROGRAM).unwrap();
    let (m, p, o) = (
        map.to_str().unwrap(),
        prog.to_str().unwrap(),
        out.to_str().unwrap(),
    );
    let (code, _, err) = run(&["apply", m, p, o, "--ref", "0,0"]);
    assert_ne!(code, Some(0), "{err}");
    assert!(
        err.contains("doubtful readings (the first is point 5"),
        "{err}"
    );
    assert!(!out.exists());
    // accepted: the correction is still beyond the limit
    let (code, _, err) = run(&["apply", m, p, o, "--ref", "0,0", "--accept-doubtful"]);
    assert_ne!(code, Some(0), "{err}");
    assert!(err.contains("beyond the limit of 2 mm"), "{err}");
    assert!(!out.exists());
    // a dry run fails the same way
    let (code, _, _) = run(&[
        "apply",
        m,
        p,
        "--ref",
        "0,0",
        "--accept-doubtful",
        "--dry-run",
    ]);
    assert_ne!(code, Some(0));
    // the floor of Z when the correction has no limit
    let (code, _, err) = run(&[
        "apply",
        m,
        p,
        o,
        "--ref",
        "0,0",
        "--accept-doubtful",
        "--max-shift",
        "0",
        "--min-z",
        "-1",
    ]);
    assert_ne!(code, Some(0), "{err}");
    assert!(
        err.contains("below the deepest Z allowed of -1 mm"),
        "{err}"
    );
    assert!(!out.exists());
    // every limit opened on purpose: written
    let (code, _, err) = run(&[
        "apply",
        m,
        p,
        o,
        "--ref",
        "0,0",
        "--accept-doubtful",
        "--max-shift",
        "5",
    ]);
    assert_eq!(code, Some(0), "{err}");
    assert!(out.exists());
    let (code, _, err) = run(&["apply", m, p, o, "--max-shift", "200"]);
    assert_ne!(code, Some(0));
    assert!(err.contains("--max-shift"), "{err}");
}

#[test]
fn a_bad_corner_is_the_point_told_and_the_program_is_not_written() {
    let dir = scratch("corner");
    let (map, prog, out) = (dir.join("map.txt"), dir.join("in.nc"), dir.join("out.nc"));
    std::fs::write(&map, map_with(8, -3.0).to_text()).unwrap();
    std::fs::write(&prog, PROGRAM).unwrap();
    let (m, p, o) = (
        map.to_str().unwrap(),
        prog.to_str().unwrap(),
        out.to_str().unwrap(),
    );
    let (code, _, err) = run(&["apply", m, p, o, "--ref", "0,0"]);
    assert_ne!(code, Some(0), "{err}");
    assert!(err.contains("warning: point 9 of the map"), "{err}");
    assert!(
        !err.contains("point 6 of the map") && !err.contains("point 8 of the map"),
        "{err}"
    );
    assert!(!out.exists());
    let (_, info, _) = run(&["info", m]);
    assert!(info.contains("point 9"), "{info}");
    assert!(
        !info.contains("point 6 ") && !info.contains("point 8 "),
        "{info}"
    );
}

#[test]
fn the_turn_of_the_rotary_axes_does_not_count_against_the_limit_of_the_map() {
    let map = map_with(4, 0.0);
    let opts = Options {
        a_compensation: AAxisCompensation::Tilt,
        a_radius_mm: 50.0,
        ..Options::default()
    };
    let (out, r) = correct("G0 X0 Y0 Z1\nG1 X10 Y0 A90 F100\n", &map, &opts).unwrap();
    assert!(r.shift_max > 40.0, "{r:?}");
    assert!(r.table_shift_max.abs() < 1e-9, "{r:?}");
    assert!(check(&r, &out, &[], &ApplyLimits::default()).is_ok());
}

/// A cut to `end` mm in X over the flat map of 20 x 20 mm.
fn cut_to(end: f64) -> String {
    format!("G21\nG90\nG0 Z2\nG0 X0 Y0\nG1 Z-0.1 F100\nG1 X{end} Y0 F300\nG0 Z2\nM2\n")
}

#[test]
fn up_to_one_mm_outside_the_map_passes_and_more_is_refused_by_a_setting() {
    let map = map_with(4, 0.0);
    let limits = ApplyLimits::default();
    assert_eq!(limits.outside_mm, 1.0);
    for end in [20.5, 21.0] {
        let (out, r) = correct(&cut_to(end), &map, &Options::default()).unwrap();
        assert!(
            r.outside_points > 0,
            "{end}: it is still counted and warned"
        );
        assert!(check(&r, &out, &[], &limits).is_ok(), "{end}");
    }
    let (out, r) = correct(&cut_to(21.5), &map, &Options::default()).unwrap();
    let refusal = check(&r, &out, &[], &limits).unwrap_err();
    assert!(
        matches!(refusal, Refusal::OutsideMap { distance_mm, limit_mm } if (distance_mm - 1.5).abs() < 1e-9 && limit_mm == 1.0),
        "{refusal:?}"
    );
    let wide = parse("apply-outside-mm = 2\n").unwrap().apply;
    assert!(check(&r, &out, &[], &wide).is_ok());
    assert!(parse("apply-outside-mm = -1\n").is_err());
    assert!(parse("apply-outside-mm = 101\n").is_err());
    assert!(parse("apply-outside-mm = 1\napply-outside-mm = 1\n").is_err());
    assert!(default_file().contains("apply-outside-mm = 1\n"));
}

#[test]
fn a_lift_before_x_and_y_are_known_is_not_outside_the_map() {
    // a table that does not reach the origin of the program
    let mut map = HeightMap::new(Grid::new((50.0, 50.0, 70.0, 70.0), 3, 3));
    for i in 0..map.grid.len() {
        map.set(i, 0.0).unwrap();
    }
    let opts = Options {
        reference: (60.0, 60.0),
        ..Options::default()
    };
    let program = "G21\nG90\nG0 Z5\nG0 X55 Y55\nG1 Z-0.1 F100\nG1 X65 Y55\nM2\n";
    let (out, r) = correct(program, &map, &opts).unwrap();
    assert_eq!((r.outside_points, r.outside_max_mm), (0, 0.0), "{out}");
}

#[test]
fn apply_on_the_command_line_writes_nothing_more_than_the_limit_outside_the_map() {
    let dir = scratch("outside");
    let (map, program, out) = (dir.join("map.txt"), dir.join("job.nc"), dir.join("out.nc"));
    std::fs::write(&map, map_with(4, 0.0).to_text()).unwrap();
    let (map, program, out) = (
        map.to_str().unwrap(),
        program.to_str().unwrap(),
        out.to_str().unwrap(),
    );
    std::fs::write(program, cut_to(20.8)).unwrap();
    let (code, _, err) = run(&["apply", map, program, out]);
    assert_eq!(code, Some(0), "{err}");
    assert!(err.contains("outside the measured area"), "{err}");
    std::fs::remove_file(out).unwrap();
    std::fs::write(program, cut_to(25.0)).unwrap();
    let (code, _, err) = run(&["apply", map, program, out]);
    assert_eq!(code, Some(1), "{err}");
    assert!(err.contains("apply-outside-mm"), "{err}");
    assert!(!std::path::Path::new(out).exists());
    let (code, _, err) = run(&["apply", map, program, out, "--max-outside", "5"]);
    assert_eq!(code, Some(0), "{err}");
}
