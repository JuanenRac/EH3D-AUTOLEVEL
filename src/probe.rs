// =============================================================================
// EH3D-AUTOLEVEL - src/probe.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! A probing session that measures the points of a grid, and a simulated probe to run it against. The session asks for the points in the order of the route of the map,
//! reads each answer as the line of the probe node (`Z x y z`), keeps a reading only when it is of the point that was asked, tries a point again when nothing comes or the
//! line is of no use, and can carry on with a map that was left half measured. Nothing here talks to a real probe: [`SimProbe`] reads a simulated table.

use crate::surface::spikes;
use eh3d_levelling::{parse_reading, simulated_table, Grid, HeightMap};

/// The most times one point is asked for.
pub const MAX_ATTEMPTS: usize = 10;

/// Where the readings come from.
pub trait ProbeSource {
    /// The line the probe sends when it is asked to measure `point` of the grid, or `None` when it did not touch.
    fn probe(&mut self, grid: &Grid, point: usize) -> Option<String>;
}

/// What goes wrong with one reading of the simulated probe.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Fault {
    /// The probe did not touch: no line comes.
    NoContact,
    /// A line that is not a reading.
    Garbled,
    /// The reading of the next point, as if the probe had moved on.
    WrongPoint,
    /// The right point with a height that is this many mm off (a chip under the probe, or a probe that slipped).
    Spike(f64),
}

/// A probe over the simulated table of the suite. The same seed gives the same readings; each fault given happens once, at the first reading of its point.
#[derive(Debug, Clone)]
pub struct SimProbe {
    seed: u64,
    noise_mm: f64,
    pending: Vec<(usize, Fault)>,
}

impl SimProbe {
    pub fn new(seed: u64, noise_mm: f64, faults: Vec<(usize, Fault)>) -> SimProbe {
        SimProbe {
            seed,
            noise_mm,
            pending: faults,
        }
    }

    /// A reading error of up to `noise_mm` either way that depends only on the seed and the point, so that measuring a point again gives the same figure.
    fn noise(&self, point: usize) -> f64 {
        if self.noise_mm <= 0.0 {
            return 0.0;
        }
        let mut z = self.seed ^ (point as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        ((z >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0) * self.noise_mm
    }

    fn line(&self, grid: &Grid, point: usize, extra: f64) -> String {
        let (x, y) = grid.point(point);
        format!(
            "Z {x} {y} {:.4}",
            simulated_table(x, y) + self.noise(point) + extra
        )
    }
}

impl ProbeSource for SimProbe {
    fn probe(&mut self, grid: &Grid, point: usize) -> Option<String> {
        let at = self.pending.iter().position(|(p, _)| *p == point);
        match at.map(|i| self.pending.remove(i).1) {
            None => Some(self.line(grid, point, 0.0)),
            Some(Fault::NoContact) => None,
            Some(Fault::Garbled) => Some("Z ? ? ?".to_string()),
            Some(Fault::WrongPoint) => Some(self.line(grid, (point + 1) % grid.len(), 0.0)),
            Some(Fault::Spike(mm)) => Some(self.line(grid, point, mm)),
        }
    }
}

/// What a session did.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Session {
    /// The readings that were kept.
    pub taken: usize,
    /// The times the probe did not touch.
    pub no_contact: usize,
    /// The lines that were not a reading.
    pub unreadable: usize,
    /// The readings of another point than the one asked for.
    pub wrong_point: usize,
    /// The doubtful points that were measured again.
    pub remeasured: usize,
    /// The point (from 0) that could not be measured in the attempts given, which ended the session.
    pub failed_at: Option<usize>,
}

/// One point, asked for up to `attempts` times; the height when a good reading of that point came.
fn measure<P: ProbeSource + ?Sized>(
    grid: &Grid,
    point: usize,
    probe: &mut P,
    attempts: usize,
    session: &mut Session,
) -> Option<f64> {
    for _ in 0..attempts.clamp(1, MAX_ATTEMPTS) {
        let Some(line) = probe.probe(grid, point) else {
            session.no_contact += 1;
            continue;
        };
        let Ok((x, y, z)) = parse_reading(&line) else {
            session.unreadable += 1;
            continue;
        };
        let (px, py) = grid.point(point);
        if (x - px).abs() > 1e-6 || (y - py).abs() > 1e-6 {
            session.wrong_point += 1;
            continue;
        }
        return Some(z);
    }
    None
}

/// Measures the points of `map` that have no height yet, in the order of the route, until the map is complete, a point cannot be measured or `stop_after` readings
/// were kept (a session that is cut).
pub fn run_session<P: ProbeSource + ?Sized>(
    map: &mut HeightMap,
    probe: &mut P,
    attempts: usize,
    stop_after: Option<usize>,
) -> Session {
    let mut session = Session::default();
    while let Some(point) = map.next_point() {
        if stop_after.is_some_and(|n| session.taken >= n) {
            break;
        }
        let stored = measure(&map.grid, point, probe, attempts, &mut session)
            .is_some_and(|z| map.set(point, z).is_ok());
        if !stored {
            session.failed_at = Some(point);
            break;
        }
        session.taken += 1;
    }
    session
}

/// Measures once more every point that reads more than `spike_mm` from what its neighbours give. A point that cannot be measured keeps its reading, and a step of the
/// table that is real reads the same again: both stay doubtful.
pub fn remeasure_doubtful<P: ProbeSource + ?Sized>(
    map: &mut HeightMap,
    probe: &mut P,
    spike_mm: f64,
    attempts: usize,
    session: &mut Session,
) {
    for spike in spikes(map, spike_mm) {
        if let Some(z) = measure(&map.grid, spike.index, probe, attempts, session) {
            if map.set(spike.index, z).is_ok() {
                session.remeasured += 1;
            }
        }
    }
}
