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

use crate::surface::{spike_text, spikes};
use eh3d_levelling::HeightMap;
use eh3d_project::appbranch::{self, BranchError, BranchKit, Identity};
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

/// The name of a map as it is kept: letters, digits, `.`, `_` and `-`, not starting with a dot, and always ending in `.txt`. Anything else (a folder, a space, `..`) is refused.
pub fn map_name(name: &str) -> Result<String, String> {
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
        Err(format!(
            "'{name}' is not a name for a map: use letters, digits, . _ - (at most {MAX_NAME} characters, not starting with a dot)"
        ))
    }
}

fn failed(e: impl ToString) -> String {
    e.to_string()
}

/// The names of the maps a project keeps, with the points of each one that were measured and the points it has.
pub fn list_maps(project: &Path) -> Result<Vec<(String, usize, usize)>, String> {
    let mut open = appbranch::open_project(project).map_err(failed)?;
    let copy = KIT.load(&mut open).map_err(failed)?;
    let mut out = Vec::new();
    for (rel, bytes) in copy.files() {
        let Some(name) = rel.strip_prefix(MAPS_DIR) else {
            continue;
        };
        let text = String::from_utf8_lossy(bytes);
        let map = HeightMap::from_text(&text).map_err(|e| {
            format!(
                "{}: the map {name} of the project is not a map: {e}",
                project.display()
            )
        })?;
        out.push((name.to_string(), map.measured(), map.grid.len()));
    }
    Ok(out)
}

/// The text of a map of a project; it has to be a map, whatever another program may have put in the file.
pub fn read_map(project: &Path, name: &str) -> Result<String, String> {
    let name = map_name(name)?;
    let mut open = appbranch::open_project(project).map_err(failed)?;
    let copy = KIT.load(&mut open).map_err(failed)?;
    let bytes = copy.file(&format!("{MAPS_DIR}{name}")).ok_or_else(|| {
        format!(
            "{}: the project keeps no map called {name}",
            project.display()
        )
    })?;
    let text = String::from_utf8(bytes.to_vec())
        .map_err(|_| format!("{name}: the map of the project is not text"))?;
    HeightMap::from_text(&text)
        .map_err(|e| format!("{name}: the map of the project is not a map: {e}"))?;
    Ok(text)
}

/// Keeps the text of a map in the project under `name` (replacing a map of that name). It is refused, with nothing written, when the text is not a map, when the project already
/// has [`MAX_MAPS`] other maps, or when the map has a doubtful reading (`spike_mm` is the limit, 0 for no check) and `accept_doubtful` is off. Returns what a person should be told.
pub fn save_map(
    project: &Path,
    name: &str,
    text: &str,
    spike_mm: f64,
    accept_doubtful: bool,
) -> Result<Vec<String>, String> {
    let name = map_name(name)?;
    if !project.is_file() {
        return Err(format!("{}: there is no such project", project.display()));
    }
    let map = HeightMap::from_text(text).map_err(|e| format!("the map {name}: {e}"))?;
    let mut told = Vec::new();
    let doubtful = spikes(&map, spike_mm);
    if !doubtful.is_empty() {
        let mut lines: Vec<String> = doubtful.iter().take(5).map(spike_text).collect();
        if doubtful.len() > 5 {
            lines.push(format!("and {} more", doubtful.len() - 5));
        }
        if !accept_doubtful {
            return Err(format!(
                "the map {name} has doubtful readings and nothing was kept (--accept-doubtful keeps it all the same): {}",
                lines.join("; ")
            ));
        }
        told.push(format!(
            "the map {name} was kept with doubtful readings: {}",
            lines.join("; ")
        ));
    }
    let rel = format!("{MAPS_DIR}{name}");
    KIT.check_name(&rel).map_err(failed)?;
    let bytes = text.as_bytes().to_vec();
    let (_, notices) = KIT
        .update(project, &Identity::default(), |_, copy| {
            let others = copy
                .files()
                .keys()
                .filter(|k| k.starts_with(MAPS_DIR) && **k != rel)
                .count();
            if others >= MAX_MAPS {
                return Err(BranchError::Refused(format!(
                    "the project keeps {others} maps, the most there can be ({MAX_MAPS}): take one out first"
                )));
            }
            copy.put(&rel, bytes)
        })
        .map_err(failed)?;
    told.extend(notices.iter().map(ToString::to_string));
    Ok(told)
}
