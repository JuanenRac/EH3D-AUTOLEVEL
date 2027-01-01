// =============================================================================
// EH3D-AUTOLEVEL - tests/window_settings.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The window keeps the limits of the settings file that is opened in it, as `apply --config` does.

use eh3d_autolevel::lang::Lang;
use eh3d_autolevel::window::{Status, Window};
use eh3d_levelling::{Grid, HeightMap};

#[test]
fn the_window_keeps_the_limits_of_a_settings_file() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("window_settings");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let mut map = HeightMap::new(Grid::new((0.0, 0.0, 20.0, 20.0), 3, 3));
    for i in 0..map.grid.len() {
        map.set(i, 0.0).unwrap();
    }
    let (cfg, table, program) = (dir.join("my.cfg"), dir.join("map.txt"), dir.join("job.nc"));
    std::fs::write(&cfg, "apply-outside-mm = 0\n").unwrap();
    std::fs::write(&table, map.to_text()).unwrap();
    // half a millimetre outside: inside the default of 1 mm, outside a limit of 0
    std::fs::write(
        &program,
        "G21\nG90\nG0 Z2\nG0 X0 Y0\nG1 Z-0.1 F100\nG1 X20.5 Y0 F300\nG0 Z2\nM2\n",
    )
    .unwrap();

    let mut window = Window::new(Lang::En);
    assert!(window.open_dropped(&cfg), "{:?}", window.status);
    assert_eq!(window.status, Status::SettingsOpened("my.cfg".to_string()));
    assert!(window.open_dropped(&table), "{:?}", window.status);
    assert!(window.open_dropped(&program), "{:?}", window.status);
    let out = dir.join("out.nc");
    assert!(!window.export_program(&out));
    assert!(
        matches!(window.status, Status::Refused(_)),
        "{:?}",
        window.status
    );
    assert!(!out.exists());

    std::fs::write(&cfg, "no-such-key = 1\n").unwrap();
    assert!(!window.open_dropped(&cfg));
    assert!(
        matches!(window.status, Status::Failed(_)),
        "{:?}",
        window.status
    );
}
