// =============================================================================
// EH3D-AUTOLEVEL - src/lib.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// EH3D-AUTOLEVEL - corrects the Z of a G-code program with the height map of the table.
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D). GPL-3.0-or-later.
#![forbid(unsafe_code)]
//! The height map itself (the grid, the probe readings and the bilinear surface) lives in `eh3d-levelling`, in EH3D-COMMON. This crate adds the bicubic surface and the
//! program that rewrites a G-code file so that the tool follows the table.

// the zoom and pan of a drawing, the list of files and the command line of the window: one copy in EH3D-COMMON
pub use eh3d_gui_kit::{browse, shot, viewport};
pub mod apply_limits;
pub mod arcs;
pub mod config;
pub mod eh3dfile;
pub mod gcode;
#[cfg(feature = "gui")]
pub mod gui;
pub mod lang;
pub mod probe;
pub mod report;
pub mod server;
pub mod start;
pub mod stream;
pub mod surface;
pub mod window;
