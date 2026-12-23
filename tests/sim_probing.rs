// =============================================================================
// EH3D-AUTOLEVEL - tests/sim_probing.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The probing session of the program against its simulated probe, from the library and from `probe-sim`: the faults and the way back from them, a session that is cut
//! and carried on, the doubtful point measured again, the report and the files it never writes over. Nothing here has run on a real probe.

use eh3d_autolevel::probe::{remeasure_doubtful, run_session, Fault, SimProbe};
use eh3d_autolevel::report::Check;
use eh3d_levelling::{simulated_table, Grid, HeightMap};
use std::path::{Path, PathBuf};
use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_eh3d-autolevel");
const AREA: [&str; 6] = ["0", "0", "200", "160", "5", "5"];

fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("sim_probing_{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn empty() -> HeightMap {
    HeightMap::new(Grid::new((0.0, 0.0, 200.0, 160.0), 5, 5))
}

fn run(args: &[&str]) -> (i32, String, String) {
    let out = Command::new(BIN)
        .args(args)
        .env("LC_ALL", "C")
        .output()
        .expect("it runs");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

fn probe_sim(out: &Path, extra: &[&str]) -> (i32, String, String) {
    let mut args = vec!["probe-sim", out.to_str().unwrap()];
    args.extend(AREA);
    args.extend(extra);
    run(&args)
}

#[test]
fn a_clean_session_measures_the_simulated_table() {
    let mut map = empty();
    let mut probe = SimProbe::new(1, 0.002, Vec::new());
    let session = run_session(&mut map, &mut probe, 1, None);
    assert_eq!((session.taken, session.failed_at), (25, None));
    for i in 0..map.grid.len() {
        let (x, y) = map.grid.point(i);
        assert!((map.get(i).unwrap() - simulated_table(x, y)).abs() < 0.0021);
    }
    assert!(Check::of(&map, 0.1).passed());
}

#[test]
fn a_bad_answer_is_counted_and_the_point_is_asked_again() {
    let faults = vec![
        (2, Fault::NoContact),
        (3, Fault::Garbled),
        (11, Fault::WrongPoint),
    ];
    let mut map = empty();
    let session = run_session(&mut map, &mut SimProbe::new(1, 0.0, faults), 2, None);
    assert_eq!(
        (session.no_contact, session.unreadable, session.wrong_point),
        (1, 1, 1)
    );
    assert!(map.is_complete());
}

#[test]
fn a_spike_is_measured_again_and_one_that_stays_is_still_doubtful() {
    for (times, passes) in [(1, true), (2, false)] {
        let faults = vec![(12, Fault::Spike(1.0)); times];
        let mut probe = SimProbe::new(1, 0.0, faults);
        let mut map = empty();
        let mut session = run_session(&mut map, &mut probe, 1, None);
        remeasure_doubtful(&mut map, &mut probe, 0.1, 1, &mut session);
        assert_eq!(session.remeasured, 1);
        assert_eq!(Check::of(&map, 0.1).passed(), passes);
    }
}

#[test]
fn a_session_stops_at_the_point_that_cannot_be_measured_or_where_it_is_cut() {
    let mut map = empty();
    let mut probe = SimProbe::new(1, 0.0, vec![(7, Fault::NoContact)]);
    let session = run_session(&mut map, &mut probe, 1, None);
    assert_eq!((session.taken, session.failed_at), (7, Some(7)));
    let mut map = empty();
    let session = run_session(&mut map, &mut SimProbe::new(1, 0.0, Vec::new()), 1, Some(0));
    assert_eq!((session.taken, map.measured()), (0, 0));
}

#[test]
fn probe_sim_writes_a_map_that_apply_takes_and_says_it_is_simulated() {
    let dir = scratch("clean");
    let out = dir.join("map.txt");
    let report = dir.join("report.txt");
    let (code, shown, err) = probe_sim(&out, &["--report", report.to_str().unwrap()]);
    assert_eq!(code, 0, "{err}");
    assert!(shown.contains("Simulated probing"), "{shown}");
    assert!(shown.contains("Result: the map passes"), "{shown}");
    assert_eq!(std::fs::read_to_string(&report).unwrap(), shown);
    assert_eq!(run(&["check", out.to_str().unwrap()]).0, 0);
}

#[test]
fn a_cut_session_is_carried_on_to_the_same_map_and_a_file_is_not_written_over_without_resume() {
    let dir = scratch("resume");
    let whole = dir.join("whole.txt");
    let half = dir.join("half.txt");
    let noise = ["--noise", "0.01", "--seed", "4"];
    assert_eq!(probe_sim(&whole, &noise).0, 0);
    let (code, out, _) = probe_sim(&half, &[&noise[..], &["--stop-after", "10"]].concat());
    assert_eq!(code, 1);
    assert!(out.contains("10 of 25 points measured"), "{out}");
    let kept = std::fs::read_to_string(&half).unwrap();
    let (code, _, err) = probe_sim(&half, &noise);
    assert_eq!(code, 1);
    assert!(err.contains("--resume"), "{err}");
    assert_eq!(std::fs::read_to_string(&half).unwrap(), kept);
    let (code, out, err) = probe_sim(&half, &[&noise[..], &["--resume"]].concat());
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("15 readings taken"), "{out}");
    assert_eq!(
        std::fs::read_to_string(&half).unwrap(),
        std::fs::read_to_string(&whole).unwrap()
    );
    let other = [
        "probe-sim",
        half.to_str().unwrap(),
        "0",
        "0",
        "100",
        "100",
        "3",
        "3",
        "--resume",
    ];
    let (code, _, err) = run(&other);
    assert_eq!(code, 1);
    assert!(err.contains("another grid"), "{err}");
}

#[test]
fn faults_of_the_command_line_end_the_session_or_are_recovered_from() {
    let dir = scratch("faults");
    let out = dir.join("a.txt");
    let (code, json, _) = probe_sim(
        &out,
        &["--fault", "3,2,no-contact", "--attempts", "1", "--json"],
    );
    assert_eq!(code, 1);
    assert!(json.contains("\"evidence\":\"simulator\""), "{json}");
    assert!(json.contains("\"failed_at\":8"), "{json}");
    let out = dir.join("b.txt");
    let (code, json, err) = probe_sim(
        &out,
        &["--fault", "3,3,spike,2", "--fault", "1,1,garbled", "--json"],
    );
    assert_eq!(code, 0, "{err}");
    assert!(json.contains("\"remeasured\":1"), "{json}");
    assert!(json.contains("\"unreadable\":1"), "{json}");
}

#[test]
fn probe_sim_refuses_a_wrong_use_and_a_project_as_output() {
    let dir = scratch("usage");
    let out = dir.join("map.txt");
    for bad in [
        &["--noise", "2"][..],
        &["--attempts", "0"],
        &["--fault", "9,1,garbled"],
        &["--fault", "1,1,melted"],
        &["--fault", "1,1,spike,inf"],
        &["--what"],
    ] {
        assert_eq!(probe_sim(&out, bad).0, 2, "{bad:?}");
        assert!(!out.exists(), "{bad:?}");
    }
    assert_eq!(run(&["probe-sim"]).0, 2);
    let project = dir.join("table.eh3d");
    std::fs::write(&project, "not touched").unwrap();
    let (code, _, err) = probe_sim(&project, &["--resume"]);
    assert_eq!(code, 1);
    assert!(err.contains("is the project"), "{err}");
    assert_eq!(std::fs::read_to_string(&project).unwrap(), "not touched");
}
