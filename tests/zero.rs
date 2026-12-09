// =============================================================================
// EH3D-AUTOLEVEL - tests/zero.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The zero of the correction is the same in EH3D-AUTOLEVEL and in EH3D-ISOCAM: Z is the depth of the program plus the height of the map at the point less its height at the
//! point where Z zero was set. A program that already follows a height map is not corrected a second time.

use eh3d_autolevel::config;
use eh3d_autolevel::gcode::{correct, isocam_levelled_line, Options};
use eh3d_levelling::HeightMap;

/// The same map and the same figures are in the tests of EH3D-ISOCAM: a table that rises 0.01 mm every 10 mm in X.
const SLOPE: &str = "levelling 1\ngrid 0 0 20 10 3 2\n0.0000 0.0100 0.0200\n0.0000 0.0100 0.0200\n";

/// As EH3D-ISOCAM writes a program that follows a map.
const FROM_ISOCAM: &str =
    "(Z follows the height map table.map)\nG21\nG90\nG0 Z2\nG0 X0 Y0\nG1 Z-0.1 F50\n";

#[test]
fn the_zero_of_the_correction_is_the_height_at_the_point_where_z_was_set() {
    let map = HeightMap::from_text(SLOPE).unwrap();
    let opts = Options {
        reference: (10.0, 5.0),
        max_segment_mm: 100.0,
        ..Options::default()
    };
    let (out, _) = correct(
        "G90\nG21\nG1 X20 Y0 Z-0.1 F50\nG1 X0 Y0 Z-0.1\n",
        &map,
        &opts,
    )
    .unwrap();
    assert!(out.contains("X20.000 Y0.000 Z-0.090"), "{out}");
    assert!(out.contains("X0.000 Y0.000 Z-0.110"), "{out}");
}

#[test]
fn a_program_that_isocam_made_follow_a_map_is_not_corrected_again() {
    let map = HeightMap::from_text(SLOPE).unwrap();
    assert_eq!(isocam_levelled_line(FROM_ISOCAM), Some(1));
    let e = correct(FROM_ISOCAM, &map, &Options::default()).unwrap_err();
    assert!(
        e.contains("line 1") && e.contains("already levelled"),
        "{e}"
    );
    let opts = Options {
        accept_isocam_levelled: true,
        ..Options::default()
    };
    correct(FROM_ISOCAM, &map, &opts).unwrap();
}

#[test]
fn the_setting_is_refuse_unless_the_file_says_accept() {
    assert!(!config::Settings::default().accept_isocam_levelled);
    let s = config::parse("isocam-levelled = accept\n").unwrap();
    let mut opts = Options::default();
    s.apply_to(&mut opts);
    assert!(opts.accept_isocam_levelled);
    assert!(
        !config::parse("isocam-levelled = refuse\n")
            .unwrap()
            .accept_isocam_levelled
    );
    assert!(config::parse("isocam-levelled = yes\n").is_err());
    assert!(config::parse("isocam-levelled = accept\nisocam-levelled = accept\n").is_err());
}
