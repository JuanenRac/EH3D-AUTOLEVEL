// =============================================================================
// EH3D-AUTOLEVEL - tests/project_maps.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The height maps inside a `.eh3d` project: kept in the folder `heightmaps/` of the branch `autolevel/` only, checked before they are kept and when they are read back, with a limit
//! on how many, and a doubtful map is not kept unless it is accepted. Every file is made here from invented data.

use eh3d_autolevel::eh3dfile::{list_maps, map_name, read_map, save_map, MAX_MAPS};
use eh3d_levelling::{Grid, HeightMap};
use eh3d_project::{NewProject, OpenOptions, Project, SaveOptions};
use std::path::{Path, PathBuf};
use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_eh3d-autolevel");

fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("project_maps_{name}"));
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

fn map_text() -> String {
    flat().to_text()
}

fn doubtful_text() -> String {
    let mut m = flat();
    m.set(12, 1.5).unwrap();
    m.to_text()
}

#[test]
fn names_are_plain_and_always_end_in_txt() {
    assert_eq!(map_name("bed").unwrap(), "bed.txt");
    assert_eq!(map_name("fixture-2.v1.txt").unwrap(), "fixture-2.v1.txt");
    for bad in [
        "",
        ".txt",
        ".hidden",
        "a/b",
        "a\\b",
        "..",
        "a b",
        "caf\u{e9}",
        &"x".repeat(80),
    ] {
        assert!(map_name(bad).is_err(), "{bad:?}");
    }
}

#[test]
fn a_map_is_kept_in_the_folder_of_its_branch_and_comes_back_byte_for_byte() {
    let dir = scratch("roundtrip");
    let path = project(&dir);
    let text = map_text();
    save_map(&path, "bed", &text, 0.1, false).unwrap();
    assert_eq!(read_map(&path, "bed").unwrap(), text);
    assert_eq!(read_map(&path, "bed.txt").unwrap(), text);
    let listed = list_maps(&path).unwrap();
    assert_eq!(listed, vec![("bed.txt".to_string(), 25, 25)]);
    let mut open = Project::open(&path, &OpenOptions::default()).unwrap();
    assert!(open.branch("autolevel").is_some());
    let bytes = open.read_entry("autolevel", "heightmaps/bed.txt").unwrap();
    assert_eq!(bytes, text.as_bytes());
}

#[test]
fn another_branch_of_the_project_is_not_touched() {
    use eh3d_project::{BranchUpdate, Writer};
    let dir = scratch("other_branch");
    let path = project(&dir);
    let mut update = BranchUpdate::new("pcb", "1.0", "0.1.0");
    update
        .entries
        .insert("board.json".to_string(), b"{\"invented\":true}".to_vec());
    Project::open(&path, &OpenOptions::default())
        .unwrap()
        .save_branch(&Writer::for_app("pcb"), update, &SaveOptions::default())
        .unwrap();
    save_map(&path, "bed", &map_text(), 0.1, false).unwrap();
    let mut open = Project::open(&path, &OpenOptions::default()).unwrap();
    assert_eq!(
        open.read_entry("pcb", "board.json").unwrap(),
        b"{\"invented\":true}"
    );
}

#[test]
fn a_map_of_the_same_name_is_replaced_and_another_name_is_added() {
    let dir = scratch("replace");
    let path = project(&dir);
    save_map(&path, "bed", &map_text(), 0.1, false).unwrap();
    let other = HeightMap::flat(Grid::new((0.0, 0.0, 10.0, 10.0), 3, 3), 0.2).to_text();
    save_map(&path, "bed", &other, 0.1, false).unwrap();
    save_map(&path, "fixture", &map_text(), 0.1, false).unwrap();
    assert_eq!(read_map(&path, "bed").unwrap(), other);
    assert_eq!(list_maps(&path).unwrap().len(), 2);
}

#[test]
fn something_that_is_not_a_map_is_refused_and_nothing_is_kept() {
    let dir = scratch("not_a_map");
    let path = project(&dir);
    assert!(save_map(&path, "bed", "hello\n", 0.1, false).is_err());
    assert!(save_map(&path, "bed", "", 0.1, false).is_err());
    assert!(list_maps(&path).unwrap().is_empty());
}

#[test]
fn a_doubtful_map_is_refused_unless_it_is_accepted_and_then_it_says_so() {
    let dir = scratch("doubtful");
    let path = project(&dir);
    let text = doubtful_text();
    let why = save_map(&path, "bed", &text, 0.1, false)
        .unwrap_err()
        .to_string();
    assert!(why.contains("doubtful"), "{why}");
    assert!(list_maps(&path).unwrap().is_empty());
    let told = save_map(&path, "bed", &text, 0.1, true).unwrap();
    assert!(told.iter().any(|l| l.contains("doubtful")), "{told:?}");
    assert_eq!(read_map(&path, "bed").unwrap(), text);
    // a limit of 0 gives no check
    save_map(&path, "bed2", &text, 0.0, false).unwrap();
}

#[test]
fn a_project_that_is_not_there_is_not_created() {
    let dir = scratch("missing");
    let path = dir.join("nothing.eh3d");
    let why = save_map(&path, "bed", &map_text(), 0.1, false)
        .unwrap_err()
        .to_string();
    assert!(why.contains("no such project"), "{why}");
    assert!(!path.exists());
}

#[test]
fn a_map_that_is_not_in_the_project_is_told() {
    let dir = scratch("absent");
    let path = project(&dir);
    let why = read_map(&path, "bed").unwrap_err().to_string();
    assert!(why.contains("no map called bed.txt"), "{why}");
}

#[test]
fn the_project_keeps_a_limited_number_of_maps() {
    let dir = scratch("limit");
    let path = project(&dir);
    let tiny = HeightMap::flat(Grid::new((0.0, 0.0, 1.0, 1.0), 2, 2), 0.1).to_text();
    for i in 0..MAX_MAPS {
        save_map(&path, &format!("m{i}"), &tiny, 0.1, false).unwrap();
    }
    let why = save_map(&path, "one-more", &tiny, 0.1, false)
        .unwrap_err()
        .to_string();
    assert!(why.contains("the most there can be"), "{why}");
    // replacing one that is there is not adding
    save_map(&path, "m0", &tiny, 0.1, false).unwrap();
    assert_eq!(list_maps(&path).unwrap().len(), MAX_MAPS);
}

fn run(args: &[&str]) -> (i32, String, String) {
    let out = Command::new(BIN).args(args).output().expect("it runs");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

#[test]
fn the_command_line_keeps_lists_and_writes_back_a_map() {
    let dir = scratch("cli");
    let path = project(&dir);
    let map = dir.join("probe.txt");
    std::fs::write(&map, map_text()).unwrap();
    let (p, m) = (path.to_str().unwrap(), map.to_str().unwrap());
    let (code, out, err) = run(&["project", "save-map", p, m, "--name", "bed"]);
    assert_eq!(code, 0, "{err}");
    assert!(
        out.contains("bed.txt kept in autolevel/heightmaps/"),
        "{out}"
    );
    let (code, out, _) = run(&["project", "maps", p]);
    assert_eq!(code, 0);
    assert!(out.contains("bed.txt: 25 of 25 points measured"), "{out}");
    let (code, out, _) = run(&["project", "maps", p, "--json"]);
    assert_eq!(code, 0);
    assert_eq!(
        out.trim(),
        "{\"maps\":[{\"name\":\"bed.txt\",\"measured\":25,\"points\":25}]}"
    );
    let back = dir.join("back.txt");
    let (code, _, err) = run(&["project", "load-map", p, "bed", back.to_str().unwrap()]);
    assert_eq!(code, 0, "{err}");
    assert_eq!(std::fs::read_to_string(&back).unwrap(), map_text());
    // the file that comes back is a map the other commands read
    let (code, out, _) = run(&["info", back.to_str().unwrap()]);
    assert_eq!(code, 0);
    assert!(out.contains("25 of 25 points measured"), "{out}");
}

#[test]
fn the_command_line_refuses_a_doubtful_map_a_project_as_output_and_a_map_that_is_the_project() {
    let dir = scratch("cli_refuse");
    let path = project(&dir);
    let map = dir.join("slipped.txt");
    std::fs::write(&map, doubtful_text()).unwrap();
    let (p, m) = (path.to_str().unwrap(), map.to_str().unwrap());
    let (code, _, err) = run(&["project", "save-map", p, m]);
    assert_eq!(code, 1);
    assert!(err.contains("doubtful"), "{err}");
    assert!(list_maps(&path).unwrap().is_empty());
    let (code, _, err) = run(&["project", "save-map", p, m, "--accept-doubtful"]);
    assert_eq!(code, 0, "{err}");
    let (code, _, err) = run(&["project", "load-map", p, "slipped", p]);
    assert_eq!(code, 1);
    assert!(err.contains("is the project"), "{err}");
    let (code, _, err) = run(&["project", "save-map", p, p]);
    assert_eq!(code, 1);
    assert!(err.contains("the map is the project"), "{err}");
    let (code, _, err) = run(&["project", "frobnicate"]);
    assert_eq!(code, 2);
    assert!(err.contains("unknown"), "{err}");
}
