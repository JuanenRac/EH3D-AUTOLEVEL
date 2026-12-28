# EH3D-AUTOLEVEL: not yet

Good ideas that are not in the current version. Writing them here keeps anybody from implementing them early or twice.

| Idea | Why not yet | Revisit when |
|---|---|---|
| Measuring the table from the window | The probe belongs to another node and program; the window opens a map from a file or simulates one | the probe node exists and the suite has a way to read it live |
| A map from a real probe | No real probe has been read; the format is tested with simulated and hand-written maps | a person probes a real table and gives the map |
| Relative distances and inches in the window | The command line converts them when asked; the window uses the defaults, which refuse them | a person asks for the two boxes and can look at the window |
| Canned cycles and tool length offsets | They move the origin; they are refused with their line instead of being turned into moves | a safe rule for them is agreed |
| Tool radius compensation in the planes of G18 and G19 | The compensation codes (G41, G42) are refused; the arcs of the two planes are cut as the centre of the tool is written | a program that needs it |
| Arcs kept as arcs with a corrected plane | An arc is cut into straight pieces so that each one gets its Z; keeping the arc needs a plane that follows the table, which is not an arc | a surface and a test that show the plane is as good as the pieces |
| Several turns in one arc (the word P) | Refused with its line; a program that needs it can write one turn after another | a test that shows the turns follow the table the same way |
| The emitter called by the sending program of the suite | The emitter is a model with a simulated machine; the sending program does not call it | the sending program can call the library and a person asks for it |
| The start position asked of a real machine for every job | It is read from the simulated controllers and from saved reports; no real machine has reported its position | a machine reports its position to the suite |
| Keeping a map in a `.eh3d` project from the window | The window opens the maps of a project; keeping and removing them stays on the command line, and no person has looked at the window | a person asks for it and can look at the window |
