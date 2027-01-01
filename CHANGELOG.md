# Changelog

All notable changes to this project are documented here.

## [Unreleased]

### Fixed

- **Settings in the window:** a settings file (`.cfg`) dropped on the window, or given with the files it opens, sets its limits (`apply-outside-mm`, `apply-max-shift-mm`, `apply-min-z-mm`, `doubtful-readings`, `spike-mm`) and its options, as `apply --config` does. Before, the window always kept the defaults.

## [0.2.6] - Stricter checks outside the measured area and safer rapid moves

### Changed

- **Before updating:** `apply` refuses a program that goes more than 1 mm outside the measured area, and a first cut without a known X and Y is refused unless the setting says otherwise.
- **Outside the measured area:** up to `apply-outside-mm` (1 mm by default, 0 to 100; `--max-outside`) `apply` and the window warn and write; farther than that nothing is written. A lift before X and Y are known is no longer counted as outside. The window keeps the default. Tried on a computer only.
- **A cut before X and Y are known** (G1, G2, G3) is refused by default (`unknown-axis = refuse`; `assume-zero` gives the old behaviour). Rapid moves are not refused, and with `refuse` they no longer are when an axis is missing.

### Fixed

- **Rapid moves over the table:** a `G0` that would cross the table where the program keeps the tool above it is refused with its line.
- **Subprograms and arcs:** `M97`, `M98` and `O` lines are refused, and the end of an arc may be at most 0.05 mm off its circle however large the radius is.
- **Rotary compensation:** a turn of A or B on a line of its own takes the Z of its new angle.
- **Stream:** a map with doubtful readings is refused as `apply` refuses it (`--spike`, `--accept-doubtful`); `--out` writes the header and the mark, so that it cannot be levelled twice; a stop before X and Y are known lifts over the highest point of the map.
- **Small maps:** `check` says how many points it has nothing to compare with.
- **Settings file:** `info` and `check --config` read `spike-mm`.
- **Window:** it says how many points lie outside the measured area, marks a program levelled with a simulated map, and asks before it replaces a file that is not its own.
- **build.bat:** ends with a code of failure when the build fails or Rust is missing.
- **Documents:** the exit code of an inconclusive stream, the number of settings, what may be written over and what the window has been seen doing now match the program.
- **A change of work origin is refused:** a program that names another origin (G54 to G59) after a move was levelled with the heights of the first one, and the rewritten moves could carry an X or a Y of the old origin into the new one. It is now refused with its line, also when no origin had been named before the first move. The same origin again, and a change before anything moves, are accepted; with a start position, two different origins are refused.
- **Window:** the bar of buttons goes to a second row when it does not fit; the options to write anyway no longer push the choice of language out of the window.
- **Register of requirements:** the totals in the register and in the status page count the new requirement about moves outside the measured area.

### Changed

- **Pictures of the README:** the window is taken again, wide enough to show the whole bar of buttons.
- **The shared libraries are pinned again:** the workflows build against EH3D-COMMON v0.5.7 and EH3D-CORE-LIBS v0.2.6.

## [0.2.5] - AutoLevel: new shared base and fixes

### Changed

- **The shared libraries are pinned again:** the workflows build against EH3D-COMMON v0.5.6 and EH3D-CORE-LIBS v0.2.4, and the check of the third-party notices uses the tool of EH3D-COMMON v0.5.6.

Tried on a computer only: none of this has been run on a machine.

### Added

- **Relative distances and inches, when asked:** `relative-distances = convert` (`--relative convert`) turns G91 into absolute distances and `inches = convert` (`--inches convert`) turns G20 into millimetres, written with 5 decimals at least. A converted program gives exactly the output of the same program written in absolute millimetres. Both are off by default: the program is then refused with its line, as before. A relative distance of an axis that the program has not set is refused.
- **Arcs in the planes of X and Z and of Y and Z (G18, G19):** with `arcs = cut` they are cut into straight pieces like the arcs of G17; the offsets are K and I in G18 and J and K in G19, and an offset of another plane is refused.
- **The window opens a `.eh3d` project** as the height map: its only map, or the one chosen from the list when it keeps several. The window never writes over a project.

### Fixed

- **A program with accents written in Latin-1 is read:** many CAM programs of Windows write their comments that way and were refused as "not text". The characters of a comment that are not ASCII are written as `_`; anywhere else they are refused with their line. UTF-16 and binary files stay refused.

## [0.2.4] - Stricter reading of .eh3d project files

**No macOS binaries in this release:** GitHub does not assign macOS machines at present. They come back when it does.

### Security

- **`.eh3d` project files are read more strictly:** this version is built with EH3D-COMMON 0.5.3, so the checks of a project file and the reading of it always apply to the same content. Update to this version.

## [0.2.3] - Built against the current shared libraries

**No macOS binaries in this release:** GitHub does not assign macOS machines at present. They come back when it does.

- The workflows build against the newest released versions of the sibling libraries of the suite.

### Fixed

- **`gui` with an unknown option is a wrong use (fix, changes behaviour):** the option was taken as the name of a file to open; it now ends with 2.

- The workflows build against the EH3D-CORE-LIBS whose file readers limit what a small hostile file can make them do.

### Changed

- **One word for one thing in the translations:** Spanish says "archivo" (it said "fichero" in places); Japanese says "スピンドル" for the spindle and "機械" for the machine; Chinese says "机器" for the machine. The term the suite already used most was taken; no native speaker reviewed it.

## [0.2.2] - Height maps of a project can be checked, used and probed on the simulated table

### Fixed

- **`--help` and `-h` after a command show the help and end with 0 (fix).** They were refused as a wrong use (exit code 2), although the convention of the suite says that `--help` ends with 0.

- **The tests also run as the 32-bit Windows release is built** (CI job `release-32bit`): the release profile with the overflow checks on, for `i686-pc-windows-msvc`, so that an integer that overflows or a size that does not fit in 32 bits fails the build.
- **A height map and the maps of a project can be validated (`check`):** `check MAP.txt` or `check PROJECT.eh3d` (every map it keeps, or the one named with `--map-name`) passes a map only when every point of the grid was measured and no reading is doubtful; a map that does not pass ends with the code 1 and a wrong use with 2, the convention of the suite. The result is a report (`--report FILE`, `--json`) with the grid, the points not measured, the spread, the tilt, the roughness, the doubtful readings and the verdict, in the eight languages.
- **The maps of a project are used where a map file is:** `apply`, `stream` and `info` take a `.eh3d` project as the map (its only one, or the one named with `--map-name`), and `project remove-map` takes a map out, also one that no longer reads as a map. The refusals about the maps of a project are said in the eight languages.
- **A probing session on the simulated table (`probe-sim`):** points are asked in the order of the route, a point that does not answer well is tried again, doubtful points are measured once more, a session that was cut is carried on with `--resume`, and faults can be injected with `--fault`. It never writes over a file without `--resume` and never over a project. Everything is simulated: no real probe has been read and no table has been probed.

## [0.2.1] - Current shared libraries and checksum list

- This release is built against EH3D-COMMON v0.5.0 and EH3D-CORE-LIBS v0.2.0.
- Releases carry a `SHA256SUMS` file with the SHA-256 of every file; the README files say so.

## [0.2.0] - Threat model and tidier CI

### Added

- **A threat model** (`docs/THREAT_MODEL.md`, linked from the README files in the eight languages and listed in the Repository Structure): what the program protects, what it does not trust, the entry points (the program and the map with their limits, what `apply` keeps before it writes, the arcs, the streaming emitter, the writing of the output, the project and the link to the server), the controls that stand and what stays open, among it that no machine has run a levelled program, that the program does not know where a machine stops and that the sending program does not call the emitter yet.

### Changed

- **The workflows are checked by zizmor, as advice:** `.github/workflows/zizmor.yml` calls the shared reusable workflow, pinned by its full commit; only a finding of high severity fails the run, and everything from low severity up is listed in the summary of the run.

- **A clone of a sibling repository is tried again, three times, when the network fails:** the steps of the workflows that clone or fetch a sibling (or the tool of the third-party notices) wait a few seconds and try again before they fail, so that a runner that is slow to reach GitHub does not turn the run red.

- **The Rust job says when the tests leave folders in the temporary folder:** a last step on Linux counts the folders named `eh3d*` or `p3dp_cli_*` that remain and writes a warning; it never fails the job.

- **A `release-checked` profile:** the release build with the checks of overflow on (`cargo test --profile release-checked`), so that an integer that overflows is a panic and not a wrap; the profile of the shipped release is unchanged.

- **`build-test.sh` and `build-test.bat`:** a build that is checked and not kept (`cargo build --release --locked` and `cargo test --no-run --locked`); they never change the version, the manifest or the CHANGELOG.

- **The shared checkers carry the e-mail of the author in their header** (`tools/status_lights.py` and `tools/universal_readme_check.py`), as the other tools do; the body of both is unchanged.

- The README now starts with the name and e-mail of the author.

- The third-party notices list every dependency of this version again.

- The Interfaces section of the README files lists the `server` and `gui --shot` commands, and the README files say that nothing goes over the network unless the server mode is asked for.

- The Repository Structure (text tree and picture) lists the server, project and limits modules, the third-party notices and every test file, and the README files link the third-party notices.

## [0.1.9] - Nothing is written from a doubtful height map, and the correction has limits

- The README files in the eight languages count the 338 tests that `cargo test --all-targets` runs, after the window moved to the shared kits.

- **The exit codes follow the one convention of the suite (changes exit codes):** a `stream` that stops, or that could not verify part of the job, now ends with 1, it was 2, like the refusal of a reference point outside the measured area and of a doubtful height map, so every check that is not passed has one code; a wrong use (an unknown command, option or setting, a value that does not make sense or something a command needs that is missing) now ends with 2, it was 1; a failure of the work (a map or a program that cannot be read) stays 1. A script that tests for 2 must be changed. The help, the settings example, the README files in the eight languages, the requirements and the tests say and check the new codes. Checked with the tests of the command line only; nothing was sent to a machine.

- **The height maps of a table can live inside a `.eh3d` project (`project save-map`, `project maps`, `project load-map`):** a map is kept in the folder `heightmaps/` of the branch `autolevel/` of a project that already exists, and only that branch is written. The text must be a map, a map with a doubtful reading is refused unless `--accept-doubtful` is given, a project keeps at most 64 maps, a name is plain (letters, digits, `.`, `_`, `-`) and a map is never written over the project. A map read back is checked again before it is written to a file. Nothing is levelled from the project: `apply` takes the file as with any other map and keeps its checks and limits. 11 more tests of the Rust code, for the above. Host-tested only; the folder `heightmaps/` is not yet named by the project crate of EH3D-COMMON (it is kept as a file of the branch of this program).

- The third-party notices list the crates the build now uses.

- **The lints are the same block in every Rust repository of the suite:** `[workspace.lints.rust]` refuses unsafe code and `[workspace.lints.clippy]` denies the default groups plus `dbg_macro`, `todo` and `unimplemented`; every package takes the block with `[lints] workspace = true`.

- **The zoom and pan, the list of files and the command line of the window come from the shared kit:** `browse`, `shot` and `viewport` are `eh3d-gui-kit` of EH3D-COMMON and the languages of the window are `eh3d_i18n::Lang`; the copies are removed and their 25 tests run in the kit. Nothing changes for the person who uses the program; the workflows build against EH3D-COMMON v0.4.8, the first release that has the kits.

- The workflows build against the current EH3D-COMMON and EH3D-CORE-LIBS; the older pinned versions no longer had every crate the code needs.

- **No workflow runs on a timer any more:** the scheduled triggers (and the notice sent to the central dashboard, where there was one) are removed, so GitHub Actions only works on the software of this repository when it changes or when a person starts it.

## [0.1.8] - Nothing is written from a doubtful height map, and the correction has limits

- **Every code file carries the header of authorship with the mail of the author:** the name of the repository and the path of the file, the author with his mail and the licence; `tools/headers.py` writes it (`--write`) and `tools/ci_validate.py` fails on a code file without it.
- **The validation of the repository refuses the address of a real machine of the workshop:** `tools/ci_validate.py` (the shared copy) fails when a tracked file holds it and asks for an address of the documentation range (192.0.2.0/24).
- **The readers are tried against the private collection of samples:** `tests/private_corpus.rs` reads every sample of its kind under `EH3D_CORPUS` with the reader of the program, prints its `CORPUS-COUNT` line and fails when there is no sample, when one cannot be read or when the reader panics on one (a sample is named by its number and a short hash, never by its name or content). Without the variable the test says `SKIPPED`; the private run of the suite offers this repository now.
- **`apply` writes nothing with a doubtful reading in the map (safety, changes what is written):** a probe that slipped, millimetres off, only gave a warning and the levelled program drove the tool into the board. `apply` (and its dry run, and the window) now writes nothing while the map has doubtful readings, unless the new option `--accept-doubtful` (key `doubtful-readings = accept`, a box in the window) is given.
- **Limits of the correction in `apply` (safety, changes what is written):** new keys `apply-max-shift-mm` (2 mm by default, 0 for no limit; `--max-shift MM`) and `apply-min-z-mm` (-10 mm by default; `--min-z MM`). A program whose correction of the map passes the first either way, or whose corrected Z goes below the second, is not written and the dry run fails, with the reason in the eight languages. The turn of the axes A and B does not count against the limit of the map.
- **A bad corner of the map is told (fix):** a corner has no pair of neighbours, so a corner that read millimetres off was never listed, and the good points beside it were listed instead. A corner is now judged by the two points in line beside it along X and along Y, and only the bad point is listed.
- **More tests** of the Rust code, for the above: a probe that slipped in the middle and in each corner, the order of the checks, the keys and their ranges, the command line with every limit, the eight languages and the turn of the rotary axes.

## [0.1.7] - A stream is refused when its reference point is outside the map, corrected coordinates are limited, and files with a byte order mark are read

- **A map probed along one line works with `--bicubic` (fix):** a map whose area has no width (or no height) gave the bicubic method a 0/0, so every point on that line had "no height" and the program was refused (and the points beside it read another column than the bilinear method does). The bicubic height now takes such an area as the bilinear one does, and a point that is not a number has none.
- **A corrected coordinate beyond 1000000 mm is refused (fix, changes what is written):** a map with absurd heights (or an arc of a huge radius) wrote Z, X or Y with hundreds of digits, or as `inf`; the program is now refused with the number of the line, and `stream` stops on it, as it does for a target beyond the limit.
- **A file that starts with the UTF-8 mark of Windows is read (fix):** a map or a program saved by an editor that puts the mark first was refused (`levelling 1` or `G21` were not what the first line said); the mark is left out, for the settings file of the server link too, which now also has the size limit of every other file.
- **`demo-map --noise` with the seed 11400714819323198485 (fix):** the generator started at 0 and stayed there, so every point got the same error instead of a noise. It starts at another number then.
- **A value that holds `{1}` is not filled twice in a message (fix):** a file name with such a text changed the sentence that holds it; the places of a template are filled in one pass.
- **17 more tests** of the Rust code, for the above: maps with no width, no height or a single point, heights and radii beyond the limit with `apply` and `stream`, a seeded run of random programs over calm and wild maps (nothing written passes the limit), the mark of a UTF-8 file in the three commands, the seeds of `demo-map` and the places of a template.

- **`stream` refuses a reference point outside the measured area (safety, changes the exit code):** it only ended as inconclusive with 2, after running, and `--out` kept lines whose every height was taken from a guess. It now stops with the distance, in the eight languages, exits with 1 and keeps nothing (`--out` is not written, `--json` prints no report), as `apply` does, unless the new option `--allow-reference-outside` is given; with it the run goes on and is still inconclusive.
- **8 more tests** of the Rust code, for the above: the edge and the corners, a hair beyond, huge and not-a-number references, the refusal before a stop of the stream, the eight languages and a seeded run that compares `stream` and `apply` on 60 reference points.

## [0.1.6] - A reference outside the map is refused in the window and in the dry run

- **A stream that could not verify part of the job is not a pass (fix, changes exit codes):** `stream` ended with 0 with a program that has no move, and with a reference point outside the measured area, where every height is taken from a place nobody measured (and without saying it). It now says that the result is inconclusive and ends with 2; `--json` carries `not_checked`. New setting `inconclusive-exit-zero` (no) gives the exit code 0 back.
- **1 more test** of the Rust code, for the above.

- **`apply` does not write a program whose reference point is outside the measured area (safety, changes what is written):** it only warned, and every height of such a program is taken from a guess. It now stops with the distance, in the eight languages, unless the new option `--allow-reference-outside` is given; `--dry-run` fails in the same way (exit code 1, nothing is reported as done) unless the option is given, and the window writes only when its box to write anyway is ticked.
- **9 more tests** of the Rust code, for the above.

- **A program that already follows a height map is not levelled again:** EH3D-ISOCAM can write its programs along a height map, and levelling such a program a second time doubled the correction of Z. `apply`, the window and `stream` now refuse it with the number of the line. The setting `isocam-levelled = accept` takes it all the same (the default is `refuse`). The zero of the correction is the same in both programs and a test with the same map says so.
- **3 more tests** of the Rust code, for the above.

## [0.1.5] - G80 with a move is refused and accents never reach the controller (not tried on a machine)

- **`G80` and a move on the same line are refused (safety, changes what is accepted):** `G80 G0 Z5` and `G0 G80 Z5` are two codes of one group, which a controller refuses and the shared G-code reader tells as `word-repeated`; they were taken as a move. Write `G80` on a line of its own.
- **Third-party notices in every package (`docs/THIRD_PARTY_NOTICES`):** the packages of the releases now carry the copyright notices and licence texts of the Rust crates and of the data the program is built with, and the CI fails when a new dependency or licence is not in the file.

- **Accents in a comment no longer stop the stream and never reach the controller:** `stream` stops and `apply` warns only for `!`, `~`, `?` and control characters in a comment. The lines that pass through carry the characters outside ASCII of their comments as `_`, because GRBL takes some of their bytes as commands; outside a comment such a character stops `stream`. 1 new test. Host-tested only.

## [0.1.4] - Real-time characters stop the stream and the input files are never written over (not tried on a machine)

- **Built against the tag v0.1.4 of EH3D-CORE-LIBS** (the build and the binaries of a release took its main branch).
- **A comment that GRBL would obey stops the stream and is warned about:** a line passed on as it was could hold `!`, `~`, `?` or a character outside ASCII in its comment, which GRBL obeys at once. `stream` stops before it (`realtime-character`), and `apply` and the window write the program and say how many lines have one and which is the first. 1 new test.
- **The refusals name their code:** a word written twice or two codes of one group say `word-repeated`, and `G93` and `G95` say `feed-mode-unsupported`. 1 new test. Host-tested only.
- **A line that was not read whole is refused:** a `*` that is not the checksum cut the rest of the line away, a word written twice or two codes of one group kept only the last one, a parameter line (`#1=5 G0 X100`) passed with its move uncorrected, and control characters reached the output. All of them stop the program with the number of the line. Host-tested only.

- **A jog in a program is refused (fix):** a line that starts with `$` was passed through whatever it said, so a jog (`$J=`) or a homing (`$H`) reached the machine without being read. Only the commands that ask pass now (`$`, `$$`, `$#`, `$G`, `$I`, `$N`); every other one is refused with its line, also by `stream`. A line with a carriage return in the middle, which a controller reads as two, is refused too.
- **The program that is read is never written over (fix):** `apply OUT.nc` and `stream --out` refuse an output that is the input program or the map, and so does the export of the window. Levelling a file in place is not possible any more: write to another file. Three new tests.

## [0.1.3] - Safer stop of a stream, stricter lines and atomic output

- **The lift after a stopped stream could take the tool down (fix):** the two lines given after a stop were worked out from the line that had just been refused, so a tool standing at Z50 could be sent down to Z5, and a map with a bad reading could send it deep into the table or far up. They now come from the last line that was given out, or from the start position when nothing moved yet.
- **A dwell with axis words of the modal move (fix):** `G4 P1 X50` or `G4 P1 Z-5` was passed on as it was, so the machine made that move without its correction. It is refused now; `G4 X2`, the dwell time on some controllers, goes through as before.
- **Files are written whole or not at all (fix):** `stream --out` and `demo-map` wrote over the target directly, and `apply` and the window used one fixed temporary name, so two runs could mix their text and a file of that name was lost. Every write now goes through a temporary file of its own and a rename.
- **The size limit of a file is on what is read (fix):** a device or a pipe tells no size and was read without end.
- **Two lines that could cut without the correction, or cut what was not asked (fixes):** a dwell and a move on the same line (`G4 P1 G1 X50`) was passed on as it was, so that move ran with no correction of Z; it is now refused with the number of the line. After `G80` the modal move is cancelled, so axis words alone are refused instead of being written as a cutting move. Two new tests.
- **Behaviour tests at the exact edge:** `tests/behaviour.rs` adds 18 deterministic tests without changing the behaviour: the words of a line (comments, checksum, signs and points, the line named in each error), the way a coordinate is written (a value that rounds to zero has no sign, read back within half a decimal), the correction of the axis A, the range of each setting with both ends, and the surface between the measured points (the bicubic surface goes through every measured point of seeded maps, a plane is reproduced exactly inside the grid, the nearest edge outside it, the doubtful readings with a strict limit and the distance from the plane).
- The shared workflow checker (`tools/workflow_hygiene.py`) is the current one of the documentation hub: the filters under a trigger (branches, paths, types) are no longer read as events.

## [0.1.2] - Arcs cut into pieces that follow the table, the program levelled line by line through a safe emitter and the start position taken from a report of the machine

- **The pictures of the README are new:** they were written again by the picture mode (`--shot`) of the published program.
- **Requirements with identifiers and tests that name them:** `docs/REQUIREMENTS.md` is the register of what the program must do, one row for each capability with an identifier (`ALVL-001` on), its state (planned, prototype, implemented or validated), how far it is (done, partial, pending or blocked), its evidence and the test that shows it; a capability that is not written names the test that will show it. `tests/reqs.rs` reads the table and fails when a test does not exist, when a state does not agree with the progress or the evidence, when `docs/STATUS.md` does not say the same numbers, when a README does not link the documents or when a document holds a date or a private reference. The five documents of the family (`docs/SCOPE.md`, `docs/REQUIREMENTS.md`, `docs/STATUS.md`, `docs/NOT_YET.md` and `AGENTS.md`) are in the repository and are linked from the eight READMEs.
- **Arcs can be cut into pieces:** with `arcs = cut` in the settings file (or `--arcs cut`) an arc (G2 or G3 in the plane of X and Y, with the offsets I and J, with the radius R, or as a full circle) is cut into straight pieces whose ends lie on the circle; `arc-tolerance-mm` (0.001 to 1 mm, 0.01 by default, or `--arc-tolerance`) is the most that a piece may stray from the arc, a piece is never longer than the segment either, each piece gets the Z that the map gives for its end, and the Z of the arc goes in a straight line from where it was to where it ends (a helix). The arc is modal like the other moves and G90.1 gives the centre as a place. An arc with no centre, a radius that is 0 or too small, an end that is not on the circle, R together with I or J, or the word P is refused with the number of the line. It is off by default: arcs are refused with their line as before. `apply` tells how many arcs were cut.
- **A stream that levels the program while it is sent:** `eh3d-autolevel stream MAP.txt IN.nc` runs the program through an emitter that levels it line by line, with the same result as `apply`, into a simulated machine. It stops in a safe state (the spindle off and the tool lifted, nothing more sent, not even the line that broke the rule) and exits with the code 2 when a line goes outside the measured area by more than `stream-outside-mm`, would take the tool below `stream-min-z-mm`, gets a correction of Z beyond `stream-max-shift-mm` or cannot be levelled (an arc while arcs are refused, a code that moves the origin, a program that is levelled already). `--out FILE` keeps the lines that were sent and `--json` prints the result as one object. The library has the emitter (`stream::Streamer`) and the simulated machine (`stream::SimMachine`); the sending program of the suite does not call it yet, and nothing is sent to a real machine.
- **The start position can be read from a machine:** `--start X,Y,Z`, or `--start-report FILE` with a saved status report of GRBL or the answer to `M114` of Marlin, says where the tool stands when the program starts, instead of assuming 0 on every axis (`apply` and `stream`). The reports are read with the readers of the controller crate of EH3D-COMMON, and the Z that a machine reports, which already carries the correction of the table, is turned back into the Z of the program. A machine that is moving, in alarm or silent, a report with only the position of the machine and no work offset, and a place that is not a number are refused with the reason; the tests use the simulated GRBL of the suite, also through a cable that cuts the answers and adds noise, and damaged reports never panic.
- **New settings:** `arcs`, `arc-tolerance-mm`, `stream-min-z-mm` (-10 by default), `stream-max-shift-mm` (2 by default, 0 for no limit), `stream-outside-mm` (0 by default) and `stream-safe-z-mm` (5 by default), each with its range and the line of its error; `examples/autolevel.cfg` is still the file that `eh3d-autolevel config` prints.
- **The register of requirements has 17 new rows:** the cutting of arcs and its checks, the stream and its limits, and the start position are in `docs/REQUIREMENTS.md` with a test each; `docs/STATUS.md`, `docs/SCOPE.md`, `docs/NOT_YET.md` and the eight READMEs say the same, with 267 tests.
- **The CI and the release build take `EH3D-COMMON` at `v0.3.0`:** the sibling that is checked out has the controller crate with the simulated machines, which the program now uses; the manifest asks for `min_common` 0.3.0.

## [0.1.1] - Send levelled programs and maps to the EH3D server

- **A server mode over the client of the suite:** the settings file takes the keys `server_address`, `server_token`, `server_machine`, `server_timeout_s` (1 to 120, 15 by default), `server_retries` (0 to 5, 2 by default), `server_mdns` (`off` by default) and `server_max_answer_mib` (1 to 256, 8 by default), read with their ranges by `eh3d-serverclient` of EH3D-COMMON; a value out of its range, a key given twice or a space in the address is an error that says its line; the mode is off until `server_address` is set and the local work never depends on it.
- **`eh3d-autolevel server status`:** shows the link (the token as `***`) and what the server answers at `/health`, with the refusals and the failures of the network told by their code in the language of the system (taken from `LC_ALL`, `LC_MESSAGES` or `LANG`).
- **`apply --to-server` keeps the corrected program on the server:** the G-code that `apply` writes is kept on the EH3D server as an artifact once it is written locally (one request, never repeated by the client), with the map, the program, the method, the moves, the pieces added, the shift of Z and the decimals as its parameters; the option is refused before any work when `--config` has no `server_address` or `server_token`, and with `--dry-run`, which writes nothing; a refusal of the server is told after the local file was written.
- **`info --json --to-server` keeps the JSON of the map:** the object that `info --json` prints is kept as the artifact `MAP.info.json`; `--to-server` is refused on `info` without `--json`.
- **`demo-map --to-server` keeps the map it writes:** the simulated map is kept as plain text next to the local file, so a program that reads a height map (ISOCAM does) can take it from the server.
- **The CI and the release build take `EH3D-COMMON` at `v0.2.5`:** the sibling that is checked out is the release that has the client of the server, and the manifest asks for `min_common` 0.2.5.

## [0.1.0] - Doubtful readings of the map, extra information and noisy demo maps

- **A point of the map that reads far from its neighbours is shown as a doubtful reading:** `apply` (on the error output, before it writes the program, which it writes all the same) and `info` list a point that reads more than `--spike MM` (or `spike-mm` in the settings file, from 0 to 10 mm, 0.1 by default, 0 for no check) above or below what its neighbours give: along each axis with both neighbours measured, the mean of the pair, then the mean of the axes, which is exact for any plane. A probe that slipped or a chip under the tip is the likely cause. Only the point that is furthest off of the ones around it is listed, a corner is never judged and a point whose neighbours were not measured is skipped.
- **`info` tells more about the map:** the grid (columns, rows, area and spacing), the roughness (the root mean square distance of the measured points from the closest plane, 0 for a plane) and the numbers of the points that were not measured (the first ten, with how many there are).
- **`--json` for `info` and `apply`:** one JSON object instead of the sentence, for other programs to read: the grid, the spread, the tilt, the roughness, the points not measured and the doubtful readings for `info`, and what the correction did (moves, pieces, the range of the shift, the rotary and outside counts, whether it was a dry run) with the number of doubtful readings for `apply`; a number that is not finite is `null`.
- **`demo-map` can make a map with reading errors:** `--noise MM` adds to every point of the simulated table an error of up to MM (0 to 1), `--seed N` makes the same map every time and `--bad COL,ROW,MM` adds MM to one point, so that the check of doubtful readings and the rest of the chain can be tried without a probe.
- **The CI and the release build take the shared libraries at their newest releases:** the pins of the sibling repositories in the workflows are raised to the releases the program now needs, so that the build and the binaries of a release use them.

## [0.0.9] - Refusal of moves that leave out an axis, warnings outside the measured area and a probing simulation

- **A setting to refuse a move that leaves out an axis the program has not set:** `unknown-axis = refuse` in the settings file (or `--unknown-axis refuse`) refuses, with the number of the line, a move that leaves out X, Y or Z before the program has set it; the default `assume-zero` is the way it always was (the program starts at 0 on every axis). Tests cover both, the reading of the setting and its place in the default file; the README says it in the eight languages.
- **The README says the maturity of the manifest:** the badge and the Maturity row of the eight READMEs read functional, as the manifest does, and the check of the status lights now fails when they differ.
- **A program that goes outside the measured area is warned about:** the report counts the corrected points that lie outside the grid (and the largest distance from it) and says how far the reference point is from it; `correct` and its dry run print one warning, because there the height is the one of the nearest edge, which was not measured.
- **The spindle and coolant words of a cut move go with its first piece:** the controller does `M3`, `M4`, `M5` and the coolant words (`M7` to `M9`) of a block before its motion, but they were written on the last piece, so the first pieces cut with the spindle (or the laser) off, or kept it on after a stop. They now go with the first piece, and the words that end or pause the program (`M0`, `M1`, `M2`, `M30`) stay with the last. README and tests follow.

- **Simulation of a probing session:** add `tests/probe_session.rs`, a twin of the probe node that sends the readings of a simulated table (the same seed gives the same readings) and fails once by plan: no contact, a garbled line, the reading of another point, a spike. A session driver stores only the reading of the point it asked for, tries a point again, stops when the map cannot be completed and resumes from a map saved as text after a cut. Seven tests cover the retry, the refusal of half a map, the lines that are not stored, the resumed session that gives the same map, the spike found by its distance from the plane and measured again, and a point that never touches. Nothing has run on a real probe.

- **The shared validation tools are updated:** the validator also runs the workflow and lessons checks of the suite with their latest rules, including a check to run before every push.
- **The CI validation checks the workflows and the lessons of past CI failures against a baseline:** `tools/workflow_hygiene.py` and `tools/lessons_lint.py` (copies of the shared tools) run in the validation, and only findings that are not in `tools/workflow_hygiene_baseline.json` and `tools/lessons_lint_baseline.json` fail it, so what exists today stays as it is and a new one is caught. `python tools/workflow_hygiene.py --root . --detail` and `python tools/lessons_lint.py --repo .` list the findings.
- **The validation of the CI is the reusable one of the documentation hub:** the job `validate` calls `validate.yml` of EH3D-DOCS (pinned by commit) and the check of the CHANGELOG is a job of its own.
- **The pins follow the new releases:** the CI and the release build take `EH3D-COMMON` at `v0.2.1` and `EH3D-CORE-LIBS` at `v0.0.9`, and the manifest asks for `min_common` 0.2.1. The picture of the window in the README is taken again with the program of today.

## [0.0.8] - Rotary axes A, B and C and the same size limit on the command line

- **Fuzz tests with a fixed seed:** 800 random programs (with the compensation of A and B on) are levelled or refused without a panic and without a number that is not finite, the same program gives the same levelling every time, and a program cut at any byte is levelled or refused.

- **The axes B and C complete the rotary axes:** the axis B has the same compensation of Z as A with its own radius (`b-axis-compensation`, `b-axis-radius-mm`, `--b-compensation`, `--b-radius`; the two add up and the notice names B), and C, which turns about Z, changes no height and is carried and interpolated like the others. `tests/rotary_axes.rs` walks the levelled program with a simulated machine and checks the depth below the table with A, B and C turning inside moves cut in pieces; nothing has run on a machine with rotary axes.

- A screenshot of the window in the README, taken with the published program: an example program over the height map of an example table.
- **The command line reads files with the same size limit as the window:** the height map, the settings file and the G-code program given to `apply`, `info` and the other commands are refused with their name when they are larger than 256 MiB, instead of being loaded into memory whole; two more tests (174).
- **Z correction for the turn of the axis A:** `a-axis-compensation = tilt` and `a-axis-radius-mm = r` in the settings file (or `--a-compensation tilt --a-radius r`, which win over the file) add `r * (1 - cos A)` to the Z of every written move after the height of the table, with A in degrees as the move leaves it (interpolated piece by piece, modal like the other axes). It is `off` by default, which changes no output; `tilt` with a radius of 0, or a radius beyond -1000 to 1000 mm, is an error that says its line (file) or names the option. `apply`, and `apply --dry-run`, show a notice on the error output with the number of moves and the largest correction when it was applied, and the shift is part of the `Z shifted from ... to ...` summary and of `warn-shift-mm`. The formula and worked values are in `docs/a-axis-compensation.md`; `examples/autolevel.cfg` carries the new keys and is the same file as `eh3d-autolevel config`.

## [0.0.7] - Rotary axes kept between moves, a warning when the correction of Z passes a limit and the picture mode

- **A warning when the correction of Z is large:** `warn-shift-mm` in the settings file (or `--warn-shift MM`, which wins over the file; 0 by default: no warning, otherwise from 0.001 to 100 mm) makes `apply`, and `apply --dry-run`, show on the error output the largest correction of Z, with its sign, when it passes the limit up or down; the corrected program is written all the same and the exit code does not change. `examples/autolevel.cfg` carries the new key and is the same file as `eh3d-autolevel config`. The tests use a table that rises 0.001 mm for every mm (0.05 mm at X = 50) and the range of the setting.
- **The rotary axes A, B and C are interpolated:** when a cutting move (G1) is cut in pieces, its `A`, `B` and `C` words go in a straight line from the value they had to the one the move gives, like X and Y, written with the configured decimals; the last piece ends exactly on the target and the Z of the table still comes from X and Y only. The axes are modal (a move with no `A` writes none, a line with only rotary words or a rapid move sets where they stand) and start at 0. A move that is not cut keeps its words as they were written, and a program with no A, B or C is written exactly as before.
- **`max-lines` in the settings file:** the most lines the levelled program may have (5000000 by default, from 1 to 100000000), a new strict key with the error of its line (not known, not valid, given twice); `--max-lines` on the command line wins over the file and `eh3d-autolevel config` prints it with the rest.
- **A picture mode for the window:** `--shot FILE.png` (built with `--features gui`) opens the window at the size of `--size WxH` (320 to 8192, 1180x760 by default), with `--theme forge|dark|light`, `--lang CODE` and the files of `--open FILE`, waits `--wait N` frames (0 to 3600, 6 by default), saves what it drew as a PNG file and closes by itself. An existing file is never replaced unless `--replace` is given, the window keeps no settings in this mode, the exit code is 0 when the file was written, 1 when it was not (also when the picture does not come back within 600 frames) and 2 for wrong arguments, and a build without the window says so. The arguments are read by plain code with its tests.

## [0.0.6] - The window with the height map, the standard header of the levelled program and the Windows icon

- **The coordinates of the levelled program have three decimals:** X, Y and Z are always written with the same number of decimals (`G1 X1.000 Y0.000 Z-0.100`) instead of as many as were needed up to four; the other words (`F`, `S`, `M`...) are written as before.
- **A settings file with the decimals:** `decimals` (3 by default, from 1 to 6) is read from a `key = value` file given with `--config FILE` or given on the command line with `--decimals N`, which wins over the file; `eh3d-autolevel config` prints the file with its defaults (`examples/autolevel.cfg`). A value that is not valid, a key that is not known or a key given twice is an error with the number of the line.
- **Binaries for every system:** `release-binaries.yml` builds the program with its window for Windows (64 and 32 bits), Linux and macOS (Apple silicon and Intel), packs each one with the licence, the readme, the icon and the examples, writes `SHA256SUMS` and a build manifest, attests their provenance, verifies the artifact as a stranger would, prepares a draft release only after the owner approves it (a dry run is the default) and opens an issue `build-failed` when anything does not finish.
- **The dependencies on the shared readers name the version that has what is used:** the G-code crate (and for ISOCAM the Excellon one) is required from 0.0.7, the version that brought the way of writing a number, the header of a program and the units given by the caller.
- **The levelled program starts with the standard header:** the generator and its version, the units, the program it came from with its SHA-256 and the tools, as comment lines before the mark (`mark_with_header`); the mark is found where it is, so a levelled program is still refused the second time.
- **The G-code is read back in the tests:** the levelled program and the file of the command line are read with the reader of the suite and walked the way the strict mode of the G-code debugger walks them; there is no warning, no rapid move into the material and no cut with the spindle off.
- **A window:** built with `--features gui`, `eh3d-autolevel` with no arguments (or with files, or `gui [FILE...]`) opens a window in the look of the other programs of the suite (amber on charcoal, the icon of the program). A G-code program and a height map are opened from the list of files of the window or dropped on it (the first line tells a map from a program); the table is drawn as a coloured mesh, the original path and the levelled path over it (coloured by the table under each piece), with zoom (wheel), pan (drag) and the height of the table under the pointer; the longest piece, the reference point, the surface (bilinear or bicubic) and the most output lines can be edited, a simulated table can be made, and the levelled program (with the mark that says it was levelled) and the map are exported. The command line works as before, and a build without the feature is only a command line.
- **The window speaks the eight languages:** English, Spanish, German, French, Italian, Japanese, Chinese and Portuguese of Portugal, chosen from the system and changeable in the window.
- **The logic of the window needs no screen:** `window` (program, map, settings, levelling, paths, colours, export, status), `viewport` (zoom and pan), `browse` (the list of files) and `lang` (the words) are plain code with their own tests; `gui` only draws them. `gcode::words` is public for the picture of the paths.
- **The Rust version needed is 1.88,** the one the window needs.
- **Lines that are not moves pass through:** `$` commands, `#` assignments and the messages `M117` and `M118` are written as they are, and the checksum of a numbered line is not read as a word.
- **The M words of a cut move go with its last piece:** `G1 X50 M5` stops the spindle at the end of the move and not at its first piece.
- **The size of the output is limited:** `--max-lines` (5000000 by default) refuses a program that would have more lines, before the pieces are made.

## [0.0.5] - Audit fixes, the new reading limits, tests and the application icon

- **The application icon and the logos of the program:** `images/brand/` holds the icon (SVG, PNG sizes, `.ico` and `.icns`), the horizontal and vertical logos in a light and a dark version and the social preview image.
- **Shared checks updated:** the validator also compares the badge and the Version row of the README with the manifest, fails when one of its checks cannot run, and the CHANGELOG step of the workflow reads the base branch from the environment.
- **The original is not overwritten:** `apply` refuses an output file that is also the map and writes the corrected program through a temporary file (levelling in place still works), and the level mark goes after the leading `%` of programs with Windows line ends too.
- **The workflows are hardened:** every action is pinned by its commit with its version in a comment, and the checkouts keep no credentials.
- **Modal words kept:** a move line that also carries G90, G54 or another allowed G word keeps it when the move is rewritten.
- **More tests:** the mark of a levelled program, the bicubic surface at the edges and on a plane, the methods side by side and the lines of a postprocessor.

## [0.0.4] - CI hardening and shared validator

- **Faster, bounded CI:** the Cargo build is cached, a run that a newer push supersedes is cancelled, every job has a time limit, and the Rust jobs live in their own workflow that is skipped when only documents or images change.
- **A fixed Rust toolchain:** `rust-toolchain.toml` names the compiler version (with rustfmt and clippy) that the CI installs, so a new stable release cannot turn the lints red without a change here.
- **Monthly dependency updates:** Dependabot opens one grouped pull request a month for the GitHub Actions.
- **A line for every change:** a pull request that changes code must add a line under `[Unreleased]` of this file (`tools/changelog_pr_check.py`; the label `no-changelog` skips it).
- **Shared checks updated:** the validator of the suite checks the text of the banner against the manifest and reads the files that git tracks.
- **More tests:** comments that name a forbidden code, tables of any level, the exact number of pieces of a move, modal moves, Windows line ends, numbers with signs and dots, the limits of the coordinates, the marks of a levelled program and every error of the command line.

## [0.0.3] - Dry run and shared argument helper
- **The CI builds against the tag of each sibling:** the sibling repositories are read from `depends_on` of the manifest (the ones they need in turn included) and checked out at the tag the repository is built from, so a build does not move when a sibling changes; a separate job, `Siblings at main`, builds against the main branch of every sibling to show a break before the sibling is tagged and does not hold a merge.

- **`apply --dry-run`:** corrects and counts what it would do, without writing the output file (which may then be left out).
- **One shared helper for the command-line arguments** (`src/cli_args.rs`: flag, switch, num and a strict finish), the same file in every small utility of the suite; the copies this program had behaved the same, so nothing changes for a person.
- **Tests that run what the README and the scripts promise:** the sample of `run.sh`, `run.bat` and the README is the same command, and it is run on the files of `examples/`.
- **The banner of the README** shows the role and the technologies of this program (it showed the text of the shared library).

## [0.0.2] - A program is never levelled twice, a strict command line and the versions of the sibling repositories

- **Each dependency on a sibling repository by path says the version it needs** (`version = ">=0.0.1", path = "../EH3D-..."`), so Cargo stops at once when the sibling next to this one is older than the program expects.
- **Never levelled twice:** the corrected program starts with a comment line that says it was levelled and with which map; a program that carries it is refused with its line, because the correction of the table would be added twice.
- **Strict command line:** an option that is written wrong (`--powr`) or a word too many is an error that names it; before, it was ignored and the output was made with the default values.
- **Codes that change the origin or the offsets are refused:** G10, G28, G30, G38, G43, G53, G92 and any other G code that is not a plain move or a setting that leaves the position alone stop the program with the number of the line, instead of being turned into a move to Z0. A dwell (G4) is kept as it is, the `%` line of the start and the end of a program passes through, and a map that gives no finite height is refused instead of writing `Z NaN`.

## [0.0.1] - A G-code program corrected with the height map of the table, bilinear or bicubic

- **The program:** cutting moves are cut in pieces that follow the surface; rapid moves are corrected only when they have a Z; the reference point is the zero of the correction.
- **The surface:** bicubic (Catmull-Rom) next to the bilinear one of the map, with the nearest edge used outside the grid.
- **What is refused with its line:** G91, G20, arcs, a move before G0 or G1, bad numbers, huge coordinates, too many pieces and a map that is not complete.
- **The command line** `eh3d-autolevel` with `apply`, `info` and `demo-map`, and an example table and program.
- **13 tests** run on a computer, with damaged input.
