// =============================================================================
// EH3D-AUTOLEVEL - tests/more.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! More tests: the mark of a levelled program, the bicubic surface at the edges and on a plane, and the methods side by side.

use eh3d_autolevel::gcode::{correct, levelled_line, mark, realtime_warning, Options, MARK};
use eh3d_autolevel::stream::{HaltReason, StreamLimits, Streamer};
use eh3d_autolevel::surface::{bicubic, height, Method};
use eh3d_levelling::{Grid, HeightMap};

fn plane(a: f64, b: f64) -> HeightMap {
    // z = a * x + b * y over a 100 x 100 table, 5 x 5 points
    let mut m = HeightMap::new(Grid::new((0.0, 0.0, 100.0, 100.0), 5, 5));
    for i in 0..m.grid.len() {
        let (x, y) = m.grid.point(i);
        m.set(i, a * x + b * y).unwrap();
    }
    m
}

#[test]
fn a_program_without_the_mark_has_no_levelled_line() {
    assert_eq!(levelled_line(""), None);
    assert_eq!(levelled_line("G0 X0 Y0\nM2\n"), None);
    // the word in the middle of a line is not the mark
    assert_eq!(levelled_line("G0 X0 (eh3d-autolevel x)\n"), None);
}

#[test]
fn the_mark_is_found_on_its_line_even_with_blanks_before_it() {
    assert_eq!(levelled_line(&format!("{MARK} 1)\nG0 X0\n")), Some(1));
    assert_eq!(levelled_line(&format!("%\n{MARK} 1)\nG0 X0\n")), Some(2));
    assert_eq!(levelled_line(&format!("G90\nG21\n   {MARK} 1)\n")), Some(3));
}

#[test]
fn marking_puts_the_comment_first_or_after_the_percent_and_keeps_the_program() {
    let map = plane(0.001, 0.0);
    let opts = Options::default();
    let plain = mark("G0 X0 Y0\nM2\n", &map, &opts);
    assert!(plain.starts_with(MARK), "{plain}");
    assert!(plain.ends_with("G0 X0 Y0\nM2\n"));
    assert_eq!(levelled_line(&plain), Some(1));
    let with_percent = mark("%\nG0 X0 Y0\nM2\n%\n", &map, &opts);
    assert!(
        with_percent.starts_with("%\n(eh3d-autolevel"),
        "{with_percent}"
    );
    assert!(with_percent.ends_with("G0 X0 Y0\nM2\n%\n"));
    assert_eq!(levelled_line(&with_percent), Some(2));
}

#[test]
fn the_mark_names_the_map_and_changes_with_it_and_not_with_anything_else() {
    let opts = Options::default();
    let a = mark("M2\n", &plane(0.001, 0.0), &opts);
    let a_again = mark("M2\n", &plane(0.001, 0.0), &opts);
    let b = mark("M2\n", &plane(0.002, 0.0), &opts);
    assert_eq!(a, a_again);
    assert_ne!(a, b);
    assert!(a.contains("map="), "{a}");
    assert!(a.contains(env!("CARGO_PKG_VERSION")), "{a}");
}

#[test]
fn a_program_that_carries_the_mark_is_refused_and_so_is_levelling_it_twice() {
    let map = plane(0.001, 0.0);
    let opts = Options::default();
    let marked = mark("G0 X0 Y0\nG1 Z-0.1 F100\nG1 X50 Y0\nM2\n", &map, &opts);
    let e = correct(&marked, &map, &opts).unwrap_err();
    assert!(!e.is_empty());
    assert!(e.to_lowercase().contains("level"), "{e}");
}

#[test]
fn bicubic_on_a_flat_table_is_that_height_everywhere_and_outside_the_table_too() {
    let flat = HeightMap::flat(Grid::new((0.0, 0.0, 100.0, 100.0), 4, 4), 0.25);
    for (x, y) in [
        (0.0, 0.0),
        (33.0, 71.0),
        (100.0, 100.0),
        (-40.0, 500.0),
        (250.0, -9.0),
    ] {
        let z = bicubic(&flat, x, y).unwrap();
        assert!((z - 0.25).abs() < 1e-12, "{x},{y}: {z}");
    }
}

#[test]
fn bicubic_follows_a_tilted_plane_exactly_between_the_inner_points() {
    let m = plane(0.001, 0.0005);
    for (x, y) in [(25.0, 25.0), (37.5, 62.5), (50.0, 50.0), (74.0, 26.0)] {
        let z = bicubic(&m, x, y).unwrap();
        let want = 0.001 * x + 0.0005 * y;
        assert!((z - want).abs() < 1e-9, "{x},{y}: {z} vs {want}");
    }
}

#[test]
fn outside_the_table_the_height_is_the_one_of_the_nearest_edge() {
    let m = plane(0.001, 0.0);
    let edge = bicubic(&m, 0.0, 50.0).unwrap();
    assert!((bicubic(&m, -80.0, 50.0).unwrap() - edge).abs() < 1e-12);
    let far = bicubic(&m, 100.0, 50.0).unwrap();
    assert!((bicubic(&m, 900.0, 50.0).unwrap() - far).abs() < 1e-12);
}

#[test]
fn a_map_with_unmeasured_points_has_no_bicubic_height() {
    let m = HeightMap::new(Grid::new((0.0, 0.0, 100.0, 100.0), 3, 3));
    assert_eq!(bicubic(&m, 50.0, 50.0), None);
    assert_eq!(height(&m, 50.0, 50.0, Method::Bicubic), None);
    assert_eq!(height(&m, 50.0, 50.0, Method::Bilinear), None);
}

#[test]
fn both_methods_give_the_measured_height_at_the_points_and_agree_on_a_plane() {
    let m = plane(0.002, -0.001);
    for i in 0..m.grid.len() {
        let (x, y) = m.grid.point(i);
        let measured = m.get(i).unwrap();
        for method in [Method::Bilinear, Method::Bicubic] {
            let z = height(&m, x, y, method).unwrap();
            assert!((z - measured).abs() < 1e-9, "{method:?} at {x},{y}");
        }
    }
    let (lin, cub) = (
        height(&m, 41.0, 60.0, Method::Bilinear).unwrap(),
        height(&m, 41.0, 60.0, Method::Bicubic).unwrap(),
    );
    assert!((lin - cub).abs() < 1e-9);
}

#[test]
fn a_segment_length_that_is_not_more_than_zero_is_refused_and_so_is_an_incomplete_map() {
    let map = plane(0.001, 0.0);
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        let opts = Options {
            max_segment_mm: bad,
            ..Options::default()
        };
        let e = correct("G0 X0 Y0\nM2\n", &map, &opts).unwrap_err();
        assert!(e.contains("max_segment_mm"), "{bad}: {e}");
    }
    let empty = HeightMap::new(Grid::new((0.0, 0.0, 100.0, 100.0), 3, 3));
    assert!(correct("G0 X0 Y0\nM2\n", &empty, &Options::default()).is_err());
}

#[test]
fn the_percent_lines_of_a_postprocessor_are_kept_and_the_levelling_does_not_change_the_xy() {
    let map = plane(0.001, 0.0);
    let (out, _) = correct(
        "%\nG90 G21\nG0 X10 Y20\nG1 Z-0.1 F100\nG1 X30 Y20\nM2\n%\n",
        &map,
        &Options::default(),
    )
    .unwrap();
    assert!(out.starts_with("%\n") && out.ends_with("%\n"), "{out}");
    assert!(out.contains("X30.000 Y20.000"));
}

#[test]
fn a_command_of_grbl_that_can_move_the_machine_is_refused_and_one_that_asks_passes() {
    let map = plane(0.001, 0.0);
    let o = Options::default();
    for line in [
        "$J=G91 X10 F500",
        "$j=g91x10f500",
        "  $ J = G91 X10 F500",
        "$J(jog)=G91X10F500",
        "$H",
        "$HX",
        "$X",
        "$C",
        "$SLP",
        "$RST=*",
        "$100=250",
        "$N0=G0 X10",
        "$I=name",
        "$G$H",
    ] {
        let program = format!("G0 X0 Y0\n{line}\n");
        let e = correct(&program, &map, &o).unwrap_err();
        assert!(
            e.starts_with("line 2") && e.contains("refused"),
            "{line}: {e}"
        );
    }
    for line in [
        "$",
        "$$",
        "$#",
        "$G",
        "$I",
        "$N",
        " $g ; what is on",
        "$# (offsets)",
    ] {
        let program = format!("G0 X0 Y0\n{line}\n");
        let (out, _) = correct(&program, &map, &o).unwrap();
        assert!(out.lines().any(|l| l == line), "{line}: {out}");
    }
    // a carriage return in the middle of a line would hand the controller a second line
    for line in [
        "$G ;\r$J=G91 X10 F500",
        "M117 hello\r$H",
        "#1=5\rG0 X10",
        "G1 X1 (a\r$H)",
    ] {
        let program = format!("G0 X0 Y0\n{line}\n");
        let e = correct(&program, &map, &o).unwrap_err();
        assert!(e.contains("carriage return"), "{line:?}: {e}");
    }
    // the endings of Windows are not in the middle of a line
    assert!(correct("G0 X0 Y0\r\n$G\r\n", &map, &o).is_ok());
}

#[test]
fn lines_that_are_not_moves_pass_through_and_a_checksum_is_not_a_word() {
    let program =
        "$G\n#1=5\nM117 Hello world\nM118 text 1\nG21 G90\nG0 X0 Y0\nN10 G1 X10 Y0 F100*45\nM2\n";
    let (out, _) = correct(program, &plane(0.001, 0.0), &Options::default()).unwrap();
    for kept in ["$G", "#1=5", "M117 Hello world", "M118 text 1", "M2"] {
        assert!(out.lines().any(|l| l == kept), "{kept}: {out}");
    }
    assert!(
        out.lines()
            .any(|l| l.starts_with("G1 X") && l.contains("F100")),
        "{out}"
    );
    // a move that is not understood is still refused with its line
    let err = correct(
        "G0 X0 Y0\nG1 X[1+2] Y0\n",
        &plane(0.001, 0.0),
        &Options::default(),
    )
    .unwrap_err();
    assert!(err.starts_with("line 2"), "{err}");
}

#[test]
fn the_spindle_words_of_a_cut_move_go_with_its_first_piece_and_the_ending_words_with_the_last() {
    let opts = Options {
        max_segment_mm: 25.0,
        ..Options::default()
    };
    // the controller starts or stops the spindle of a block before the motion of that block
    let (out, _) = correct(
        "G0 X0 Y0\nG1 X50 F200 M3 S1000 M30\n",
        &plane(0.001, 0.0),
        &opts,
    )
    .unwrap();
    let cuts: Vec<&str> = out.lines().filter(|l| l.starts_with("G1")).collect();
    assert_eq!(cuts.len(), 2, "{out}");
    assert!(
        cuts[0].contains("F200") && cuts[0].contains("S1000") && cuts[0].contains("M3"),
        "{out}"
    );
    assert!(!cuts[0].contains("M30"), "{out}");
    assert!(
        cuts[1].ends_with("M30") && !cuts[1].contains("M3 ") && !cuts[1].contains("F200"),
        "{out}"
    );
    // a stop of the spindle in a cut move happens before the motion, as in the original block
    let (out, _) = correct("G0 X0 Y0\nG1 X50 F200 M5\n", &plane(0.001, 0.0), &opts).unwrap();
    let cuts: Vec<&str> = out.lines().filter(|l| l.starts_with("G1")).collect();
    assert!(cuts[0].contains("M5") && !cuts[1].contains("M5"), "{out}");
    // a move that is not cut has everything on its only line
    let (one, _) = correct("G0 X0 Y0\nG1 X5 F200 M5\n", &plane(0.001, 0.0), &opts).unwrap();
    assert!(
        one.lines().any(|l| l.contains("F200") && l.ends_with("M5")),
        "{one}"
    );
}

#[test]
fn a_program_with_too_many_output_lines_is_refused_before_the_pieces_are_made() {
    let opts = Options {
        max_segment_mm: 0.001,
        max_output_lines: 1000,
        ..Options::default()
    };
    let err = correct("G0 X0 Y0\nG1 X50 F200\n", &plane(0.001, 0.0), &opts).unwrap_err();
    assert!(err.contains("more than 1000 lines"), "{err}");
    // a program that fits is not touched by the limit
    let fits = Options {
        max_output_lines: 1000,
        ..Options::default()
    };
    assert!(correct("G0 X0 Y0\nG1 X50 F200\n", &plane(0.001, 0.0), &fits).is_ok());
}

#[test]
fn a_comment_grbl_would_obey_is_warned_about_and_stops_the_stream() {
    let map = plane(0.0, 0.0);
    let o = Options::default();
    let program = "G90 G21\nG0 X1 Y1 Z5\n(go!)\nM3 S100 ; \u{f1}\nG1 Z-1 F100 (ok?)\n";
    let (out, report) = correct(program, &map, &o).unwrap();
    // the comment of a move is not written again; the lines that pass keep theirs, and an accent in one is no command
    assert_eq!(
        (report.realtime_lines, report.realtime_first_line),
        (1, 3),
        "{out}"
    );
    let warning = realtime_warning(&report).unwrap();
    assert!(
        warning.contains("line 3") && warning.contains("[realtime-character]"),
        "{warning}"
    );
    let mut stream = Streamer::new(&map, &o, StreamLimits::default()).unwrap();
    stream.line("G90 G21").unwrap();
    stream.line("G0 X1 Y1 Z5").unwrap();
    let halt = stream.line("(go!)").unwrap_err();
    assert_eq!(halt.reason, HaltReason::RealtimeCharacter);
    assert_eq!((halt.line, halt.reason.code()), (3, "realtime-character"));
    assert!(stream.line("G0 X2").is_err());
    // a clean program has no warning
    let (_, clean) = correct("G90 G21\nG0 X1 Y1 Z5 (go)\n(fine)\n", &map, &o).unwrap();
    assert!(realtime_warning(&clean).is_none());
}

#[test]
fn accents_in_a_comment_go_on_as_underscores_and_outside_a_comment_stop_the_stream() {
    let map = plane(0.0, 0.0);
    let o = Options::default();
    let program = "G90 G21\n(fabricaci\u{f3}n \u{c4})\nM3 S100 ; a\u{f1}o\n";
    let (out, report) = correct(program, &map, &o).unwrap();
    assert!(out.is_ascii(), "{out}");
    assert!(
        out.contains("(fabricaci_n _)") && out.contains("M3 S100 ; a_o"),
        "{out}"
    );
    assert!(realtime_warning(&report).is_none(), "{report:?}");
    let mut stream = Streamer::new(&map, &o, StreamLimits::default()).unwrap();
    assert_eq!(stream.line("(dise\u{f1}o)").unwrap(), ["(dise_o)"]);
    // a message is not a comment: what it says would reach the controller as it is
    let halt = stream.line("M117 a\u{f1}o").unwrap_err();
    assert!(matches!(halt.reason, HaltReason::Refused(_)), "{halt}");
}

#[test]
fn the_refusals_that_the_reader_of_the_suite_names_carry_its_codes() {
    let map = plane(0.0, 0.0);
    let o = Options::default();
    for (line, code) in [
        ("G93 G1 X2 F1", "[feed-mode-unsupported]"),
        ("G95", "[feed-mode-unsupported]"),
        ("G1 X2 X3", "[word-repeated]"),
        ("M3 M5", "[word-repeated]"),
    ] {
        let program = format!("G90 G21\nG1 X1 Y1 Z1 F100\n{line}\n");
        let e = correct(&program, &map, &o).unwrap_err();
        assert!(e.starts_with("line 3:") && e.contains(code), "{line}: {e}");
    }
}
