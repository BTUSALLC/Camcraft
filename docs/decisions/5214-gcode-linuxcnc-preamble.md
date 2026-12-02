## #5214 - the G-code reader reads `G97` and `G92.1`

**What was decided**

- `G97` (spindle speed in RPM) is read in each dialect. It changes no state:
  RPM is the one spindle mode of the reader.
- `G96` (constant surface speed) is refused by name with its own reason.
- `G92.1` is read where it resets the `G92` offsets. A new dialect flag,
  `Dialect::g92_1_resets_offsets`, says so. It is true for `rs274`,
  `linuxcnc`, `tormach`, `grblhal`, `tinyg` and `carvera`. It is false for
  `fanuc` and `haas`.
- The word changes no state: the reader has no `G92` offset, because `G92`
  is refused.
- `G92`, `G92.2` and `G92.3` are refused by name, with a reason that names
  the `G92` offset. `G92.1` in `fanuc` and `haas` gets the same refusal.

**Why**

- `assets/posts/linuxcnc.cps` writes `G92.1` and `G97` in its safety line.
  The reader refused each LinuxCNC program at that line, so
  `camcraft-sim check` could not read the output of a shipped post.
- RS-274/NGC (NISTIR 6556) and the LinuxCNC G-code reference define `G92.1`
  as the reset of the `G92` offsets. The grblHAL post (`grblhal.cps`) can
  write the same word.
- On a FANUC control, `G92.1` is a different word: it presets the workpiece
  coordinate system and takes axis words. To read it as "no change" there
  could hide a coordinate shift. A refusal is the safe result.
- The Haas mill G-code list has no `G92.1`. A refusal is correct there too.

**Considered and dropped**

- Accept `G92.1` in each dialect (the issue text gives no dialect limit).
  Dropped: the FANUC meaning is different, and a silent wrong position is
  worse than a refusal.
- A LinuxCNC-only flag. Dropped: `rs274` is the RS-274/NGC reader and the
  standard defines the word. `linuxcnc` stays equal to `rs274` except for the
  tap dwell and the name (a pinned test).
- Accept `G92.2` (suspend the offsets). It also changes no state in this
  reader. Dropped: no post writes it, and `G92.3` restores an offset that
  the reader cannot know. The two stay refused together.
- A new modal group for `G96`/`G97` with a duplicate check. Dropped: `G96`
  is refused, so a block can only repeat `G97`, and that changes nothing.

**Cost to change later**

- A `G92` offset model would replace the two no-state arms in
  `crates/gcode/src/block_codes.rs` and use the flag for the reset.
- A lathe reader with `G96` needs a spindle mode in `ModalState`.
