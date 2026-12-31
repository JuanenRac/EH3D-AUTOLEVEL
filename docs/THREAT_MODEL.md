# Threat model - EH3D-AUTOLEVEL

This note says what the program protects, who or what it does not trust, where an attacker or a mistake could enter, what stops it and what is left open. It is written from the code of the repository. Nothing here has been tried on a real machine: the program has not corrected a program that a machine ran, and the checks run on text, on the simulated table and probing session of the repository and on bytes in memory.

## What is protected

* The tool, the board and the person at the machine: a levelled program that drives the tool into the material because a height map is wrong (a probe that slipped, a chip under its tip), because a correction is far larger than the table can need, or because the program was levelled twice.
* The program: a program that cannot be levelled without guessing is refused with its line, not corrected as well as possible.
* The files of the person: the levelled program is never written over the map or over the program it was made from, and a failed write leaves the old file whole.
* The memory and the time of the computer: a hostile file must not make the program allocate without end.

## What is not trusted

* Every G-code program and every height map, whoever made them. A map is the file the probe of the suite writes (first line `levelling 1`), read by EH3D-COMMON; a program is read by this repository. Both are data, size-limited and parsed with errors, never executed.
* The heights of a map: a point that reads far off its neighbours is a doubtful reading, and the map as a whole is judged before it is used.
* The settings file: every key is checked against its range and a line that makes no sense is an error that says its number.
* The answers of the EH3D server: a missing or odd answer is a failure.
* The lines of a program that is streamed: a comment with a character that GRBL obeys at once is a reason to stop.

## Entry points

1. **Files read.** The program, the map and the report of a start position are read with a size limit of 256 MiB (`read_limited`, `MAX_FILE_BYTES` in `src/window.rs`, used by the command line in `src/main.rs`).
2. **The G-code program** (`src/gcode.rs`). Refused with the number of the line: relative distances (G91) unless `relative-distances = convert` is set, inches (G20) unless `inches = convert` is set, arcs unless `arcs = cut` is set, a cut before X and Y are known unless `unknown-axis = assume-zero` is set, codes that move the origin, a move before any G0 or G1, a number that is not a number, a coordinate beyond 1 000 000 mm, a corrected coordinate beyond that, and a move that would be cut in more than 100 000 pieces. The levelled program may have at most `max-lines` lines (5 000 000 by default, at most 100 000 000). A program that carries the mark of this program, or the mark of EH3D-ISOCAM written along a height map, is refused when it is levelled again (the second can be allowed by `isocam-levelled = accept`).
3. **What `apply` keeps before it writes** (`src/apply_limits.rs`): a map with doubtful readings is refused (`doubtful-readings = refuse`, the default); the largest correction of Z either way is 2 mm by default (`apply-max-shift-mm`); no corrected Z may go below -10 mm by default (`apply-min-z-mm`); no move may go more than 1 mm outside the measured area by default (`apply-outside-mm`). A refused program is not written. The warning for a large correction (`warn-shift-mm`, at most 100 mm) and the notices for the rotary axes are warnings only.
4. **The arcs.** Cut only when asked, within a tolerance of at most 1 mm (`src/arcs.rs`); the radius of the compensation of the rotary axis is bounded (`MAX_A_RADIUS_MM`).
5. **The streaming emitter** (`src/stream.rs`). A model of the emitter of a sending program, tried on a simulated machine: it stops, and gives out nothing more, when a line leaves the measured area by more than `stream-outside-mm`, goes below `stream-min-z-mm`, gets a correction beyond `stream-max-shift-mm`, has a comment with `!`, `~`, `?` or a control character, holds a character outside ASCII outside a comment, or cannot be levelled. A stopped stream stays stopped, and the lift it asks for is bounded (`MAX_STREAM_SAFE_Z_MM`). It sends nothing by itself.
6. **The output file.** `write_atomic` (`src/window.rs`, used by the command line and the window) writes to a temporary file of its own name for each process and call, made new (`create_new`), keeps the permissions of the old file, syncs it and renames it over the target; the temporary file is removed when anything fails, and a read-only target is refused. The command line refuses an output that is the map or the program it reads (`never_over_an_input` in `src/main.rs`), and the window refuses to write over the files it has open (`src/window.rs`).
7. **The project (`.eh3d`).** At most 64 maps and names of at most 64 characters are kept in a project (`src/eh3dfile.rs`); a map is refused when it is the project itself, and so is an output that is the project (`src/main.rs`). A map with a doubtful reading is not kept in a project unless that is accepted.
8. **The link to the EH3D server.** Off until `server_address` is set; it uses the client of EH3D-COMMON (ranges for the timeout, the retries and the size of an answer; a `POST` is never sent twice). The token is never printed. One artifact is at most 8 MiB (`src/server.rs`).

## Controls that stand

* Fail closed: what cannot be levelled without guessing is a refusal with its line, and only the person who sets them changes what is refused: the limits of `apply` and of `stream`, `--accept-doubtful` for a doubtful reading and `--allow-reference-outside` for a reference point outside the map.
* The limits of `apply` and of the streaming emitter are settings with conservative defaults, also on the command line (`--max-shift`, `--min-z`, `--max-outside`, `--accept-doubtful`).
* Damaged files with a fixed seed are read without a panic (`tests/fuzz.rs`); the size limit is tested (`tests/read_limit.rs`), the limits of `apply` in `tests/apply_limits.rs`, the stop of the stream in `tests/streaming.rs` and `tests/stream_reference.rs`, the edge cases of the reader in `tests/edge_cases.rs`; a collection of private sample files can be run against the readers without printing their names or content (`tests/private_corpus.rs`).

## What is left open

* **No machine has run a levelled program.** The surface (bilinear or bicubic), the correction and the compensation of the rotary axes are checked against a simulated table and a simulated machine, not against a real one.
* **The program does not know where a machine stops.** A levelled program is a program written cleanly, not a verified one: soft limits, interlocks and the emergency stop are the machine's. The check of the depth looks at the Z words of the written program; a program that was already too deep before it was levelled is judged by those words alone.
* **`--accept-doubtful`, `isocam-levelled = accept` and a larger `apply-max-shift-mm`** let a person write what is refused by default; they are choices of the person, and a map with a bad point levelled this way can drive the tool into the board.
* **The map is only as good as its probing.** The program checks the readings against their neighbours and the area against the program, but it cannot tell a table that moved after it was probed.
* **The sending program of the suite does not call the emitter yet**, so the stop of the stream protects a model, not a machine.
* **The readers live in other repositories** (the map in EH3D-COMMON, the G-code reader in EH3D-CORE-LIBS); a flaw there is not changed from here.
* **Time.** The limits bound memory and the number of lines and pieces, but no clock stops a job that takes long.
* **Not reviewed independently:** the whole program has had no review by anybody outside the project. Not reviewed at all: the window as drawn on a screen and the server routes beyond the calls the program makes.

## Not a boundary

The program is a tool on the computer of the person who runs it. It does not defend against someone who already has that account, the settings file or the machine: those people can do what the person can. The protection is against a wrong or damaged file, a wrong number and a wrong click.
