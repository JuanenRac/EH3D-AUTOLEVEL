// =============================================================================
// EH3D-AUTOLEVEL - src/surface.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The height of the table between the measured points: bilinear (the one of the map) or bicubic (Catmull-Rom, smooth across the points).

use eh3d_levelling::HeightMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    Bilinear,
    Bicubic,
}

/// Catmull-Rom between `p1` and `p2` at `t` (0..1), with `p0` and `p3` as the neighbours.
fn catmull_rom(p0: f64, p1: f64, p2: f64, p3: f64, t: f64) -> f64 {
    0.5 * (2.0 * p1
        + (p2 - p0) * t
        + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t * t
        + (3.0 * p1 - p0 - 3.0 * p2 + p3) * t * t * t)
}

/// The height at `(x, y)` by bicubic interpolation; outside the grid it is the one of the nearest edge. `None` when a point that is needed was not measured.
pub fn bicubic(map: &HeightMap, x: f64, y: f64) -> Option<f64> {
    let g = &map.grid;
    let (sx, sy) = g.step();
    if !(x.is_finite() && y.is_finite()) {
        return None;
    }
    // an area with no width (or no height) has all its points in one column (or row): the way the bilinear height takes it, and not a 0/0 that is not a number
    let fx = if sx > 0.0 {
        ((x - g.x0) / sx).clamp(0.0, (g.cols - 1) as f64)
    } else {
        0.0
    };
    let fy = if sy > 0.0 {
        ((y - g.y0) / sy).clamp(0.0, (g.rows - 1) as f64)
    } else {
        0.0
    };
    let (c1, r1) = (
        (fx.floor() as usize).min(g.cols - 2),
        (fy.floor() as usize).min(g.rows - 2),
    );
    let (tx, ty) = (fx - c1 as f64, fy - r1 as f64);
    let at = |c: isize, r: isize| {
        // at the edge the missing neighbour is the edge point itself
        let c = c.clamp(0, g.cols as isize - 1) as usize;
        let r = r.clamp(0, g.rows as isize - 1) as usize;
        map.get(r * g.cols + c)
    };
    let mut column = [0.0; 4];
    for (k, slot) in column.iter_mut().enumerate() {
        let r = r1 as isize + k as isize - 1;
        let c = c1 as isize;
        *slot = catmull_rom(at(c - 1, r)?, at(c, r)?, at(c + 1, r)?, at(c + 2, r)?, tx);
    }
    Some(catmull_rom(column[0], column[1], column[2], column[3], ty))
}

/// The height at `(x, y)` with the chosen method.
pub fn height(map: &HeightMap, x: f64, y: f64, method: Method) -> Option<f64> {
    match method {
        Method::Bilinear => map.height_at(x, y),
        Method::Bicubic => bicubic(map, x, y),
    }
}

/// A measured point that differs from what its neighbours say it should be: a reading that is probably wrong (the probe slipped, a chip lay under it) or a sharp step of the table.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spike {
    /// The number of the point in the grid (`row * cols + col`).
    pub index: usize,
    pub col: usize,
    pub row: usize,
    /// Where the point is, in mm.
    pub x: f64,
    pub y: f64,
    /// What was measured and what the neighbours give, in mm.
    pub z: f64,
    pub expected: f64,
}

impl Spike {
    /// How far above (positive) or below (negative) the neighbours the reading is, in mm.
    pub fn deviation(&self) -> f64 {
        self.z - self.expected
    }
}

/// The height the neighbours of a point give: along each axis where both neighbours were measured, the mean of the two, and then the mean of those (for a plane, or any
/// straight slope, it is exactly the height of the point). A corner has no such pair on either axis: there each axis gives the height that the next two points in line
/// carry on to (`2 * a - b`), which for a plane is exactly the height of the corner too. `None` when no axis gives a height (points that were not measured, or a map too
/// small to have two points in line beside a corner).
fn expected_from_neighbours(map: &HeightMap, col: usize, row: usize) -> Option<f64> {
    let g = &map.grid;
    let at = |c: usize, r: usize| map.get(r * g.cols + c);
    let mut sums = Vec::with_capacity(2);
    if col > 0 && col + 1 < g.cols {
        if let (Some(a), Some(b)) = (at(col - 1, row), at(col + 1, row)) {
            sums.push((a + b) / 2.0);
        }
    }
    if row > 0 && row + 1 < g.rows {
        if let (Some(a), Some(b)) = (at(col, row - 1), at(col, row + 1)) {
            sums.push((a + b) / 2.0);
        }
    }
    let corner = (col == 0 || col + 1 == g.cols) && (row == 0 || row + 1 == g.rows);
    if corner && g.cols >= 3 && g.rows >= 3 {
        // the two points in line along X and along Y, nearest first
        let (c1, c2) = if col == 0 { (1, 2) } else { (col - 1, col - 2) };
        let (r1, r2) = if row == 0 { (1, 2) } else { (row - 1, row - 2) };
        if let (Some(a), Some(b)) = (at(c1, row), at(c2, row)) {
            sums.push(2.0 * a - b);
        }
        if let (Some(a), Some(b)) = (at(col, r1), at(col, r2)) {
            sums.push(2.0 * a - b);
        }
    }
    (!sums.is_empty()).then(|| sums.iter().sum::<f64>() / sums.len() as f64)
}

/// The numbers (from 1) of the measured points that no neighbour can say anything about: on a small map the check of doubtful readings has nothing to compare them with.
pub fn unjudged(map: &HeightMap) -> Vec<usize> {
    let cols = map.grid.cols;
    (0..map.grid.len())
        .filter(|&i| {
            map.get(i).is_some() && expected_from_neighbours(map, i % cols, i / cols).is_none()
        })
        .map(|i| i + 1)
        .collect()
}

/// The points that read more than `limit_mm` above or below what their neighbours give, in the order of the grid. A limit of 0 (or one that is not a number) finds none: it
/// is the way to switch the check off. A corner is judged by the points in line beside it (see [`expected_from_neighbours`]). The neighbours of a bad reading are off from
/// what their own neighbours give too, so only the point that is furthest off of the ones its expected height comes from is listed; when two points next to each other are off by the same amount
/// (a bad edge point and the good corner beside it), the one that lies further from the plane closest to the table is listed.
pub fn spikes(map: &HeightMap, limit_mm: f64) -> Vec<Spike> {
    if !(limit_mm.is_finite() && limit_mm > 0.0) {
        return Vec::new();
    }
    let g = &map.grid;
    let deviation: Vec<Option<(f64, f64, f64)>> = (0..g.len())
        .map(|index| {
            let (col, row) = (index % g.cols, index / g.cols);
            let z = map.get(index)?;
            let expected = expected_from_neighbours(map, col, row)?;
            Some((z, expected, (z - expected).abs()))
        })
        .collect();
    let off = |col: isize, row: isize| -> f64 {
        if col < 0 || row < 0 || col >= g.cols as isize || row >= g.rows as isize {
            return 0.0;
        }
        deviation[row as usize * g.cols + col as usize].map_or(0.0, |d| d.2)
    };
    // how far each point lies from the plane closest to the table: what settles a tie between two neighbours that are off by the same amount
    let plane = map.plane();
    let from_plane = |index: usize| -> f64 {
        match (plane, map.get(index)) {
            (Some(p), Some(z)) => {
                let (x, y) = g.point(index);
                (z - (p.a * x + p.b * y + p.c)).abs()
            }
            _ => 0.0,
        }
    };
    // two deviations closer than this are taken as the same
    const SAME: f64 = 1e-9;
    let mut out = Vec::new();
    for (index, d) in deviation.iter().enumerate() {
        let Some((z, expected, dev)) = *d else {
            continue;
        };
        let (col, row) = (index % g.cols, index / g.cols);
        let (c, r) = (col as isize, row as isize);
        if dev <= limit_mm {
            continue;
        }
        let mine = from_plane(index);
        let inside = |nc: isize, nr: isize| {
            nc >= 0 && nr >= 0 && (nc as usize) < g.cols && (nr as usize) < g.rows
        };
        // the points its expected height comes from: the four beside it and, for a corner, the second point in line along X and along Y as well
        let mut around = vec![(c - 1, r), (c + 1, r), (c, r - 1), (c, r + 1)];
        let corner = (col == 0 || col + 1 == g.cols) && (row == 0 || row + 1 == g.rows);
        if corner && g.cols >= 3 && g.rows >= 3 {
            let step_c = if col == 0 { 2 } else { -2 };
            let step_r = if row == 0 { 2 } else { -2 };
            around.push((c + step_c, r));
            around.push((c, r + step_r));
        }
        let beaten = around
            .into_iter()
            .filter(|&(nc, nr)| inside(nc, nr))
            .any(|(nc, nr)| {
                let other = off(nc, nr);
                if other > dev + SAME {
                    return true;
                }
                // a tie: the neighbour that lies further from the plane is the bad one
                (other - dev).abs() <= SAME
                    && from_plane(nr as usize * g.cols + nc as usize) > mine + SAME
            });
        if !beaten {
            let (x, y) = g.point(index);
            out.push(Spike {
                index,
                col,
                row,
                x,
                y,
                z,
                expected,
            });
        }
    }
    out
}

/// The line `apply` and `info` show for a spike.
pub fn spike_text(s: &Spike) -> String {
    format!(
        "point {} of the map (column {}, row {}, at X{:.3} Y{:.3}) reads {:+.4} mm against the {:+.4} mm that its neighbours give: {:+.4} mm off",
        s.index + 1,
        s.col + 1,
        s.row + 1,
        s.x,
        s.y,
        s.z,
        s.expected,
        s.deviation()
    )
}

/// The root mean square of the distance, in mm, from the measured points to the plane that is closest to the table (0 for a map that is a plane); `None` when the plane
/// cannot be fitted (fewer than three points measured, or points in a line).
pub fn rms_from_plane(map: &HeightMap) -> Option<f64> {
    let plane = map.plane()?;
    let mut sum = 0.0;
    let mut n = 0usize;
    for i in 0..map.grid.len() {
        if let Some(z) = map.get(i) {
            let (x, y) = map.grid.point(i);
            let d = z - (plane.a * x + plane.b * y + plane.c);
            sum += d * d;
            n += 1;
        }
    }
    (n > 0).then(|| (sum / n as f64).sqrt())
}

/// The numbers (from 1) of the points of the grid that were not measured.
pub fn missing(map: &HeightMap) -> Vec<usize> {
    (0..map.grid.len())
        .filter(|&i| map.get(i).is_none())
        .map(|i| i + 1)
        .collect()
}

/// A number as JSON: `null` when it is not finite (JSON has no way to write it).
pub fn json_number(v: f64) -> String {
    if v.is_finite() {
        format!("{v}")
    } else {
        "null".into()
    }
}

fn json_option(v: Option<f64>) -> String {
    v.map_or_else(|| "null".to_string(), json_number)
}

/// What `info --json` prints: one JSON object with the grid, how many points were measured and which not, the spread, the tilt, the distance from the plane and the points that
/// read above or below their neighbours by more than `spike_limit_mm`.
pub fn map_json(map: &HeightMap, spike_limit_mm: f64) -> String {
    let g = &map.grid;
    let (sx, sy) = g.step();
    let spread = map.spread();
    let tilt = map.tilt_mm_per_m();
    let missing_items: Vec<String> = missing(map).iter().map(|i| i.to_string()).collect();
    let spike_items: Vec<String> = spikes(map, spike_limit_mm)
        .iter()
        .map(|s| {
            format!(
                "{{\"point\":{},\"column\":{},\"row\":{},\"x\":{},\"y\":{},\"z\":{},\"expected\":{}}}",
                s.index + 1,
                s.col + 1,
                s.row + 1,
                json_number(s.x),
                json_number(s.y),
                json_number(s.z),
                json_number(s.expected)
            )
        })
        .collect();
    format!(
        "{{\"cols\":{},\"rows\":{},\"points\":{},\"measured\":{},\"x0\":{},\"y0\":{},\"x1\":{},\"y1\":{},\"step_x\":{},\"step_y\":{},\"lowest\":{},\"highest\":{},\"spread\":{},\"tilt_x_mm_per_m\":{},\"tilt_y_mm_per_m\":{},\"rms_from_plane\":{},\"missing\":[{}],\"spikes\":[{}]}}",
        g.cols,
        g.rows,
        g.len(),
        map.measured(),
        json_number(g.x0),
        json_number(g.y0),
        json_number(g.x1),
        json_number(g.y1),
        json_number(sx),
        json_number(sy),
        json_option(spread.map(|s| s.0)),
        json_option(spread.map(|s| s.1)),
        json_option(spread.map(|s| s.2)),
        json_option(tilt.map(|t| t.0)),
        json_option(tilt.map(|t| t.1)),
        json_option(rms_from_plane(map)),
        missing_items.join(","),
        spike_items.join(",")
    )
}
