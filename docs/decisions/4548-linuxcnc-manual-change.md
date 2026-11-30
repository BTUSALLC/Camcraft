## #4548 - LinuxCNC post: its own stop at a manual tool change

**What was decided**

- `assets/posts/linuxcnc.cps` declares `manualToolChange = ["manual"]`.
- On a machine whose file states `tooling.tool_change: "manual"`, the post
  writes a stop of its own at each tool change. The order is:
  1. the retract of the `retractMode` option;
  2. `T<n> M6`;
  3. `M5`;
  4. `(MSG, MANUAL TOOL CHANGE - PUT T<n> <name> IN THE SPINDLE, THEN CYCLE START)`;
  5. `M0`;
  6. `G43 H<n>`, the second retract and the spindle start, as before.
- The stop is written only where the post writes `T<n> M6`. The same tool in
  the next section is no change and gets no stop.
- A machine that states no manual change posts the same text as before. No
  golden program moved.
- `manual-retract-top` is not declared. The post writes no retract to a
  stated change position, so the engine law (#4085) still refuses that
  machine by name ("handles only the manual tool change modes manual").

**Why**

- The issue gave two options. This is the first one. It needs no new
  machine-file fact, and it is safe on the two known kinds of LinuxCNC
  configuration:
  - `hal_manualtoolchange` connected (the Mikron WF3 DCM): the control stops
    at M6, and then the program stops at M0. The operator confirms two times.
  - `iocontrol.0.tool-change` connected back to `tool-changed`: M6 does not
    stop. The M0 of the post is the one stop.
- The stop is after M6, not before it. With `retractMode: none` the control
  moves Z in its M6 (the INI tool change position). A stop before M6 would
  hold the tool at the work.
- `M5` is stated before the stop. The operator puts a hand at the spindle.
  The post does not rely on the spindle state that M6 leaves.
- `G43 H<n>` is after the stop. The new length is active only after the
  operator continues.

**What was dropped**

- A machine-file fact "the control stops at M6" (the second option of the
  issue). It adds a key to the machine grammar (#3181) for one post, and a
  wrong statement gives a `T<n> M6` with no stop. The stop of the post has no
  such failure. Cost to change later: add the key and write the M0 only
  where the key is absent.
- A post option to turn the stop off. A user who wants no stop states an
  automatic change in the machine file.
- No M0 when the `optionalStop` option already wrote M1. M1 stops only when
  the operator set the optional stop switch.

**Evidence that was not available**

The control fact graph (LAN) could not be queried from this session. The
decision does not rely on what M6 does with the spindle: the post writes M5.
