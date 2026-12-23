// =============================================================================
// EH3D-AUTOLEVEL - tests/map_reports.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The validation of a map and of the maps of a project (`check`), its report in the eight languages, a map of a project used by the other commands and a map taken out of a
//! project. Every file is made here from invented data.

use eh3d_autolevel::eh3dfile::{self, list_maps, map_of, remove_map, save_map};
use eh3d_autolevel::lang::{Lang, Msg};
use eh3d_autolevel::report::{self, Check};
use eh3d_levelling::{Grid, HeightMap};
use eh3d_project::appbranch::Identity;
use eh3d_project::{NewProject, OpenOptions, Project, SaveOptions};
use std::path::{Path, PathBuf};
use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_eh3d-autolevel");
const PROGRAM: &str = "G90 G21\nG0 Z2\nG0 X1 Y1\nG1 Z-0.1 F60\nG1 X19 Y19 F200\nG0 Z2\nM2\n";

fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("map_reports_{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn project(dir: &Path) -> PathBuf {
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
    path
}

fn flat() -> HeightMap {
    HeightMap::flat(Grid::new((0.0, 0.0, 20.0, 20.0), 5, 5), 0.10)
}

fn doubtful() -> HeightMap {
    let mut m = flat();
    m.set(12, 1.5).unwrap();
    m
}

fn run_in(lang: &str, args: &[&str]) -> (i32, String, String) {
    let out = Command::new(BIN)
        .args(args)
        .env("LC_ALL", lang)
        .output()
        .expect("it runs");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

fn run(args: &[&str]) -> (i32, String, String) {
    run_in("C", args)
}

fn write(dir: &Path, name: &str, text: &str) -> String {
    let path = dir.join(name);
    std::fs::write(&path, text).unwrap();
    path.to_str().unwrap().to_string()
}

#[test]
fn a_map_passes_only_when_it_is_complete_and_nothing_is_doubtful() {
    assert!(Check::of(&flat(), 0.1).passed());
    let bad = Check::of(&doubtful(), 0.1);
    assert!(!bad.passed());
    assert_eq!(bad.doubtful.len(), 1);
    assert!(Check::of(&doubtful(), 0.0).passed());
    let empty = HeightMap::new(Grid::new((0.0, 0.0, 20.0, 20.0), 3, 3));
    let none = Check::of(&empty, 0.1);
    assert!(!none.passed());
    assert_eq!(none.missing.len(), 9);
}

#[test]
fn the_report_says_the_verdict_in_each_of_the_eight_languages() {
    let map = doubtful();
    let check = Check::of(&map, 0.1);
    for lang in Lang::ALL {
        let text = report::text("bed.txt", &map, &check, lang);
        assert!(text.contains("bed.txt"), "{text}");
        assert!(text.ends_with(Msg::ReportFailed.tr(lang)), "{text}");
        assert!(!text.contains('{'), "{text}");
        let good = report::text("bed.txt", &flat(), &Check::of(&flat(), 0.1), lang);
        assert!(good.ends_with(Msg::ReportPassed.tr(lang)), "{good}");
        let off = report::text("bed.txt", &map, &Check::of(&map, 0.0), lang);
        assert!(off.contains(Msg::ReportNoDoubtCheck.tr(lang)), "{off}");
    }
}

#[test]
fn check_ends_with_0_for_a_good_map_1_for_a_map_that_does_not_pass_and_2_for_a_wrong_use() {
    let dir = scratch("codes");
    let good = write(&dir, "good.txt", &flat().to_text());
    let bad = write(&dir, "bad.txt", &doubtful().to_text());
    let half = write(
        &dir,
        "half.txt",
        &HeightMap::new(Grid::new((0.0, 0.0, 20.0, 20.0), 3, 3)).to_text(),
    );
    let not = write(&dir, "not.txt", "hello\n");
    assert_eq!(run(&["check", &good]).0, 0);
    let (code, out, _) = run(&["check", &bad]);
    assert_eq!(code, 1);
    assert!(out.contains("Doubtful reading: point 13"), "{out}");
    assert_eq!(run(&["check", &bad, "--spike", "0"]).0, 0);
    let (code, out, _) = run(&["check", &half]);
    assert_eq!(code, 1);
    assert!(out.contains("Points not measured"), "{out}");
    assert_eq!(run(&["check", &not]).0, 1);
    assert_eq!(run(&["check"]).0, 2);
    assert_eq!(run(&["check", &good, "--what"]).0, 2);
    assert_eq!(run(&["check", &good, "--map-name", "bed"]).0, 2);
}

#[test]
fn the_report_of_check_is_written_in_the_language_of_the_person_and_never_over_the_map() {
    let dir = scratch("report");
    let good = write(&dir, "good.txt", &flat().to_text());
    let out = dir.join("report.txt");
    let o = out.to_str().unwrap();
    let (code, shown, err) = run_in("pt_PT.UTF-8", &["check", &good, "--report", o]);
    assert_eq!(code, 0, "{err}");
    assert!(shown.contains("Resultado: o mapa é válido"), "{shown}");
    assert_eq!(std::fs::read_to_string(&out).unwrap(), shown);
    let (code, _, err) = run(&["check", &good, "--report", &good]);
    assert_eq!(code, 1);
    assert!(err.contains("written over"), "{err}");
    assert_eq!(std::fs::read_to_string(&good).unwrap(), flat().to_text());
    let (code, json, _) = run(&["check", &good, "--json"]);
    assert_eq!(code, 0);
    assert_eq!(
        json.trim(),
        "{\"passed\":true,\"maps\":[{\"name\":\"good.txt\",\"passed\":true,\"points\":25,\"measured\":25,\"missing\":[],\"doubtful\":[]}]}"
    );
}

#[test]
fn check_of_a_project_looks_at_every_map_and_tells_a_broken_one() {
    let dir = scratch("project");
    let path = project(&dir);
    let p = path.to_str().unwrap();
    let (code, _, err) = run(&["check", p]);
    assert_eq!(code, 1);
    assert!(err.contains("keeps no height map"), "{err}");
    save_map(&path, "a", &flat().to_text(), 0.1, false).unwrap();
    assert_eq!(run(&["check", p]).0, 0);
    save_map(&path, "b", &doubtful().to_text(), 0.1, true).unwrap();
    eh3dfile::KIT
        .update(&path, &Identity::default(), |_, copy| {
            copy.put("heightmaps/c.txt", b"not a map".to_vec())
        })
        .unwrap();
    let (code, out, _) = run(&["check", p, "--json"]);
    assert_eq!(code, 1);
    for part in [
        "\"name\":\"a.txt\",\"passed\":true",
        "\"name\":\"b.txt\",\"passed\":false",
        "\"name\":\"c.txt\",\"passed\":false,\"error\":",
    ] {
        assert!(out.contains(part), "{part}: {out}");
    }
    assert_eq!(run(&["check", p, "--map-name", "a"]).0, 0);
    assert_eq!(run(&["check", p, "--map-name", "b"]).0, 1);
    assert_eq!(run(&["check", p, "--map-name", "z"]).0, 1);
}

#[test]
fn the_only_map_of_a_project_is_taken_and_with_more_one_has_to_be_named() {
    let dir = scratch("map_of");
    let path = project(&dir);
    assert!(map_of(&path, None).is_err());
    save_map(&path, "bed", &flat().to_text(), 0.1, false).unwrap();
    assert_eq!(map_of(&path, None).unwrap().0, "bed.txt");
    save_map(&path, "jig", &flat().to_text(), 0.1, false).unwrap();
    let why = map_of(&path, None).unwrap_err().to_string();
    assert!(why.contains("bed.txt, jig.txt"), "{why}");
    assert_eq!(map_of(&path, Some("jig")).unwrap().0, "jig.txt");
    let p = path.to_str().unwrap();
    for lang in ["C", "es", "de", "fr", "it", "ja", "zh", "pt"] {
        assert_eq!(run_in(lang, &["info", p]).0, 2, "{lang}");
    }
}

#[test]
fn apply_stream_and_info_take_a_map_of_a_project_and_give_what_the_file_gives() {
    let dir = scratch("apply");
    let path = project(&dir);
    let mut tilted = flat();
    for i in 0..tilted.grid.len() {
        let (x, y) = tilted.grid.point(i);
        tilted.set(i, 0.002 * x + 0.001 * y).unwrap();
    }
    save_map(&path, "bed", &tilted.to_text(), 0.1, false).unwrap();
    let map = write(&dir, "bed.txt", &tilted.to_text());
    let program = write(&dir, "in.nc", PROGRAM);
    let p = path.to_str().unwrap();
    let from_file = dir.join("file.nc");
    let from_project = dir.join("project.nc");
    let before = std::fs::read(&path).unwrap();
    let (code, _, err) = run(&["apply", &map, &program, from_file.to_str().unwrap()]);
    assert_eq!(code, 0, "{err}");
    let (code, _, err) = run(&["apply", p, &program, from_project.to_str().unwrap()]);
    assert_eq!(code, 0, "{err}");
    assert_eq!(
        std::fs::read_to_string(&from_file).unwrap(),
        std::fs::read_to_string(&from_project).unwrap()
    );
    assert_eq!(run(&["stream", p, &program, "--map-name", "bed"]).0, 0);
    let (code, out, _) = run(&["info", p]);
    assert_eq!(code, 0);
    assert!(out.contains("25 of 25 points measured"), "{out}");
    assert_eq!(run(&["apply", p, &program, p]).0, 1);
    assert_eq!(std::fs::read(&path).unwrap(), before);
}

#[test]
fn a_map_is_taken_out_of_a_project_also_the_last_one_and_a_broken_one() {
    let dir = scratch("remove");
    let path = project(&dir);
    save_map(&path, "bed", &flat().to_text(), 0.1, false).unwrap();
    save_map(&path, "jig", &flat().to_text(), 0.1, false).unwrap();
    remove_map(&path, "jig").unwrap();
    assert_eq!(list_maps(&path).unwrap().len(), 1);
    assert!(remove_map(&path, "jig").is_err());
    assert!(remove_map(&path, "a/b").is_err());
    let p = path.to_str().unwrap();
    let (code, out, err) = run(&["project", "remove-map", p, "bed"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("bed.txt taken out"), "{out}");
    assert!(list_maps(&path).unwrap().is_empty());
    eh3dfile::KIT
        .update(&path, &Identity::default(), |_, copy| {
            copy.put("heightmaps/bad.txt", b"not a map".to_vec())
        })
        .unwrap();
    assert!(list_maps(&path).is_err());
    remove_map(&path, "bad").unwrap();
    assert!(list_maps(&path).unwrap().is_empty());
    assert_eq!(run(&["project", "remove-map", p]).0, 2);
    let missing = dir.join("none.eh3d");
    assert!(remove_map(&missing, "bed").is_err());
    assert!(!missing.exists());
}

#[test]
fn the_refusals_of_a_project_are_said_in_the_eight_languages() {
    let dir = scratch("languages");
    let path = project(&dir);
    let why = save_map(&path, "bed", &doubtful().to_text(), 0.1, false).unwrap_err();
    let missing = map_of(&dir.join("none.eh3d"), None).unwrap_err();
    let mut said = std::collections::BTreeSet::new();
    for lang in Lang::ALL {
        assert!(why.text(lang).contains("--accept-doubtful"));
        assert!(!missing.text(lang).contains('{'));
        said.insert(missing.text(lang));
    }
    assert_eq!(said.len(), 8);
    let p = dir.join("none.eh3d");
    let (code, _, err) = run_in("pt", &["project", "maps", p.to_str().unwrap()]);
    assert_eq!(code, 1);
    assert!(err.contains("esse projeto não existe"), "{err}");
}
