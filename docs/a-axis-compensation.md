# Z correction for the turn of the axis A

The axis A turns the work (or the head) around a line parallel to X. When it turns, the point that is cut moves in Z even if the program does not say so. `eh3d-autolevel` can add that
movement to the Z of the levelled program.

## Settings

| Key of the file | Option of `apply` | Values | Default |
|---|---|---|---|
| `a-axis-compensation` | `--a-compensation` | `off` or `tilt` | `off` |
| `a-axis-radius-mm` | `--a-radius` | a number from -1000 to 1000 mm; not 0 when the compensation is `tilt` | `0` |

The option wins over the file. With `off` nothing changes: the program is written exactly as it is without these keys, whatever the radius. A value that makes no sense is an error: in the
file it says its line (`line 2: a-axis-compensation = tilt needs a-axis-radius-mm other than 0`), on the command line it names the option.

## Formula

With `r` the distance in mm from the axis A to the point that is cut (`a-axis-radius-mm`) and `A` the angle of the axis in degrees:

```text
shift = r * (1 - cos(A))
Z written = Z of the program + (height of the table at X, Y - height at the reference point) + shift
```

The shift is 0 at A = 0 (the program is assumed to start with A at 0, like the other axes) and has the same sign as `r`: a negative radius turns the correction round. The height of the
table still comes from X and Y only.

Worked values for r = 50 mm:

| A (degrees) | shift (mm) |
|---|---|
| 0 | 0 |
| 45 | 14.6447 |
| 60 | 25 |
| 90 | 50 |
| 180 | 100 |
| 360 | 0 |

## Where A is taken

- A cutting move (G1) that is cut in pieces: the A of each piece, interpolated in a straight line from the value it had to the value the move gives; the last piece uses the value of the
  move.
- A cutting move in one piece and a rapid move (G0) with a Z word: the A where the move ends.
- A move that has no `A` word: the A where the axis stands (it is modal; a line with only an `A` word sets it for the next move).

Moves that are not corrected for the table (a rapid move with no Z) get no shift either. The shift enters the report of the correction of Z (`Z shifted from ... to ...`), so
`warn-shift-mm` also counts it.

## Notice

When at least one move got a shift, `apply` (and `apply --dry-run`) writes one line on the error output; the program is written all the same:

```text
warning: Z corrected for the turn of axis A on 2 moves, up to +50.0000 mm (a-axis-radius-mm = 50)
```

Nothing is written when the compensation is `off` or when A stayed at 0.

## Limits

The correction is the one of a point on a circle around the axis: it does not model an offset of the axis in Y or Z or a tool length. The radius is a setting of the file because it
depends on the machine.

## The axes B and C

The axis B (a turn about Y) has the same compensation with its own radius: `b-axis-compensation = tilt` and `b-axis-radius-mm` in the file, `--b-compensation tilt` and `--b-radius MM` on
the command line. The shift of B is `r_b * (1 - cos(B))` and it adds to the one of A, so a program that turns both is corrected for both. The notice has its own line:

```text
warning: Z corrected for the turn of axis B on 1 moves, up to +40.0000 mm (b-axis-radius-mm = 40)
```

The axis C turns about Z: it does not change the height of the cut, so it has no compensation. Its words are carried like A and B (interpolated when a move is cut in pieces, written with
the same decimals, the last piece ending exactly where the move says) and nothing is added to Z for them.

## Simulation

`tests/rotary_axes.rs` walks the levelled program with a simulated machine: at every line that writes X, Y and Z it computes the depth of the tool below the surface of the table (the Z
written, minus the lift that A and B bring, minus the height of the table) and checks that it is the depth the original program asked for, with the three axes turning inside moves that are
cut in pieces. Nothing has run on a machine with rotary axes.

## A move that leaves out an axis

A rapid move that leaves out an axis the program has not set yet is corrected as if that axis stood at 0. A cut (G1, G2, G3) that leaves out an X or a Y not set yet is refused, with the number of the line; with `unknown-axis = assume-zero` in the settings file (or `--unknown-axis assume-zero`) it is taken to start at 0 as well.
