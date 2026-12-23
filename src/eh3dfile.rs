// =============================================================================
// EH3D-AUTOLEVEL - src/eh3dfile.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The height maps of a table inside a `.eh3d` project of the suite. The maps live in the branch `autolevel/`, in the folder `heightmaps/`, one file for each table (or each
//! fixture) with the text of the map exactly as the probe wrote it. Only this branch changes: the job, the other programs' branches and everything else in the project stay as they are,
//! and nothing in a project is run. A map is read and checked before it is kept (it has to be a map, and a probe that slipped is refused unless the person accepts it), and a map that is
//! read back is checked again, because the file may have been changed by another program; the checks of `apply` (doubtful readings, limits of the correction) are made when the program
//! is levelled, as with any other map.

use crate::lang::{fill, Lang, Msg};
use crate::report::doubtful_line;
use crate::surface::{spikes, Spike};
use eh3d_levelling::HeightMap;
use eh3d_project::appbranch::{self, BranchError, BranchKit, Identity};
use std::fmt;
use std::path::Path;

/// The branch of this program.
pub const KIT: BranchKit<'static> = BranchKit::new(
    "autolevel",
    "1.0",
    "autolevel.json",
    env!("CARGO_PKG_VERSION"),
);

/// The folder of the branch that holds the maps.
pub const MAPS_DIR: &str = "heightmaps/";

/// The most maps a project keeps.
pub const MAX_MAPS: usize = 64;

/// The most characters of the name of a map.
pub const MAX_NAME: usize = 64;

/// Why something with the maps of a project was not done; [`MapError::text`] says it in a language, and `to_string` in English.
#[derive(Debug, Clone, PartialEq)]
pub enum MapError {
    /// A refusal of this program, with the values its sentence holds.
    Said(Msg, Vec<String>),
    /// A map with doubtful readings that was not accepted.
    Doubtful(String, Vec<Spike>),
    /// What the container of the project or the file system says.
    Other(String),
}

fn doubtful_text(found: &[Spike], lang: Lang) -> String {
    let mut lines: Vec<String> = found
        .iter()
        .take(5)
        .map(|s| doubtful_line(s, lang))
        .collect();
    if found.len() > 5 {
        lines.push("...".to_string());
    }
    lines.join("; ")
}

impl MapError {
    pub fn text(&self, lang: Lang) -> String {
        match self {
            MapError::Said(msg, values) => {
                let values: Vec<&str> = values.iter().map(String::as_str).collect();
                fill(msg.tr(lang), &values)
            }
            MapError::Doubtful(name, found) => fill(
                Msg::ProjectDoubtful.tr(lang),
                &[name, &doubtful_text(found, lang)],
            ),
            MapError::Other(text) => text.clone(),
        }
    }
}

impl fmt::Display for MapError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text(Lang::En))
    }
}

impl std::error::Error for MapError {}

fn said(msg: Msg, values: &[&str]) -> MapError {
    MapError::Said(msg, values.iter().map(ToString::to_string).collect())
}

/// The name of a map as it is kept: letters, digits, `.`, `_` and `-`, not starting with a dot, and always ending in `.txt`. Anything else (a folder, a space, `..`) is refused.
pub fn map_name(name: &str) -> Result<String, MapError> {
    let full = if name.to_ascii_lowercase().ends_with(".txt") {
        name.to_string()
    } else {
        format!("{name}.txt")
    };
    let stem = &full[..full.len() - 4];
    let good = !stem.is_empty()
        && !full.starts_with('.')
        && full.chars().count() <= MAX_NAME
        && full
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'));
    if good {
        Ok(full)
    } else {
        Err(said(Msg::MapNameBad, &[name, &MAX_NAME.to_string()]))
    }
}

fn failed(e: impl ToString) -> MapError {
    MapError::Other(e.to_string())
}

fn existing(project: &Path) -> Result<(), MapError> {
    if project.is_file() {
        Ok(())
    } else {
        Err(said(Msg::ProjectMissing, &[&project.display().to_string()]))
    }
}

fn parsed(project: &Path, name: &str, text: &str) -> Result<HeightMap, MapError> {
    HeightMap::from_text(text).map_err(|e| {
        said(
            Msg::ProjectBadMap,
            &[&project.display().to_string(), name, &e.to_string()],
        )
    })
}

/// The names of the files the folder of the maps holds, in order, whether each of them is a map or not.
pub fn map_names(project: &Path) -> Result<Vec<String>, MapError> {
    existing(project)?;
    let mut open = appbranch::open_project(project).map_err(failed)?;
    let copy = KIT.load(&mut open).map_err(failed)?;
    Ok(copy
        .files()
        .keys()
        .filter_map(|rel| rel.strip_prefix(MAPS_DIR))
        .map(str::to_string)
        .collect())
}

/// The names of the maps a project keeps, with the points of each one that were measured and the points it has.
pub fn list_maps(project: &Path) -> Result<Vec<(String, usize, usize)>, MapError> {
    existing(project)?;
    let mut open = appbranch::open_project(project).map_err(failed)?;
    let copy = KIT.load(&mut open).map_err(failed)?;
    let mut out = Vec::new();
    for (rel, bytes) in copy.files() {
        let Some(name) = rel.strip_prefix(MAPS_DIR) else {
            continue;
        };
        let text = String::from_utf8_lossy(bytes);
        let map = parsed(project, name, &text)?;
        out.push((name.to_string(), map.measured(), map.grid.len()));
    }
    Ok(out)
}

/// The text of a map of a project; it has to be a map, whatever another program may have put in the file.
pub fn read_map(project: &Path, name: &str) -> Result<String, MapError> {
    let name = map_name(name)?;
    existing(project)?;
    let mut open = appbranch::open_project(project).map_err(failed)?;
    let copy = KIT.load(&mut open).map_err(failed)?;
    let shown = project.display().to_string();
    let bytes = copy
        .file(&format!("{MAPS_DIR}{name}"))
        .ok_or_else(|| said(Msg::ProjectNoMap, &[&shown, &name]))?;
    // bytes that are not text do not start a map either
    let text = String::from_utf8_lossy(bytes).into_owned();
    parsed(project, &name, &text)?;
    Ok(text)
}

/// The map of a project a command works with: the one called `name`, or the only one when no name is given. Returns its name too.
pub fn map_of(project: &Path, name: Option<&str>) -> Result<(String, HeightMap), MapError> {
    let shown = project.display().to_string();
    let name = match name {
        Some(name) => map_name(name)?,
        None => {
            let mut names = map_names(project)?;
            match names.len() {
                0 => return Err(said(Msg::ProjectNoMaps, &[&shown])),
                1 => names.remove(0),
                n => {
                    return Err(said(
                        Msg::ProjectMapNameNeeded,
                        &[&shown, &n.to_string(), &names.join(", ")],
                    ))
                }
            }
        }
    };
    let map = parsed(project, &name, &read_map(project, &name)?)?;
    Ok((name, map))
}

/// Takes the map called `name` out of the project, whether it reads as a map or not. Only the branch `autolevel/` is written. Returns what a person should be told.
pub fn remove_map(project: &Path, name: &str) -> Result<Vec<String>, MapError> {
    let name = map_name(name)?;
    let rel = format!("{MAPS_DIR}{name}");
    if !map_names(project)?.contains(&name) {
        return Err(said(
            Msg::ProjectNoMap,
            &[&project.display().to_string(), &name],
        ));
    }
    let (_, notices) = KIT
        .update(project, &Identity::default(), |_, copy| {
            copy.remove(&rel);
            Ok(())
        })
        .map_err(failed)?;
    Ok(notices.iter().map(ToString::to_string).collect())
}

/// Keeps the text of a map in the project under `name` (replacing a map of that name). It is refused, with nothing written, when the text is not a map, when the project already
/// has [`MAX_MAPS`] other maps, or when the map has a doubtful reading (`spike_mm` is the limit, 0 for no check) and `accept_doubtful` is off. Returns what a person should be told.
pub fn save_map(
    project: &Path,
    name: &str,
    text: &str,
    spike_mm: f64,
    accept_doubtful: bool,
) -> Result<Vec<String>, MapError> {
    let name = map_name(name)?;
    existing(project)?;
    let map =
        HeightMap::from_text(text).map_err(|e| MapError::Other(format!("the map {name}: {e}")))?;
    let mut told = Vec::new();
    let doubtful = spikes(&map, spike_mm);
    if !doubtful.is_empty() {
        if !accept_doubtful {
            return Err(MapError::Doubtful(name, doubtful));
        }
        told.push(fill(
            Msg::ProjectDoubtfulKept.tr(Lang::from_env()),
            &[&name, &doubtful_text(&doubtful, Lang::from_env())],
        ));
    }
    let rel = format!("{MAPS_DIR}{name}");
    KIT.check_name(&rel).map_err(failed)?;
    let bytes = text.as_bytes().to_vec();
    let mut full = None;
    let written = KIT.update(project, &Identity::default(), |_, copy| {
        let others = copy
            .files()
            .keys()
            .filter(|k| k.starts_with(MAPS_DIR) && **k != rel)
            .count();
        if others >= MAX_MAPS {
            full = Some(others);
            return Err(BranchError::Refused(String::new()));
        }
        copy.put(&rel, bytes)
    });
    if let Some(others) = full {
        return Err(said(
            Msg::ProjectFull,
            &[&others.to_string(), &MAX_MAPS.to_string()],
        ));
    }
    let (_, notices) = written.map_err(failed)?;
    told.extend(notices.iter().map(ToString::to_string));
    Ok(told)
}
