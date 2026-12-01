## #5083 - Haas post: a `control` option for the classic (pre-NGC) control

**What was decided**

- `assets/posts/haas.cps` gets one declared option, `control`
  ("Control generation"): `ngc` (the default) or `classic`.
- `ngc` posts byte for byte as before. No golden moves.
- `classic` differs from `ngc` in three places only:
  1. **Program number.** The O word is always written. A document that
     states no number posts `O00001` (the number the engine publishes;
     the Fanuc post does the same). `ngc` writes the O word only when the
     document states a number.
  2. **G187.** A smoothing ask writes no `G187` block. The program gets
     one note, `(G187 SMOOTHING NOT WRITTEN - CLASSIC CONTROL)`. The
     control then cuts with its own corner-rounding setting.
  3. **Coolant codes of the NGC manual.** A machine coolant code `M7`
     (shower coolant) or `M73` (tool air blast, with its `M74`) is refused
     by name, with the operation, and is not written. `M8`/`M9`,
     `M88`/`M89` and `M83`/`M84` post as before.
- A new machine file, `assets/machines/haas-vf7-classic.mch`
  ("Haas VF-7 Classic"), 3-axis, with typical values.

**The safety rule of the design**

Each classic difference removes a word, refuses a word, or adds the O
word. The O word is a word that the `ngc` output also writes when the
document states a number. Thus a classic program never holds a word that
the `ngc` post cannot write. A wrong fact about the classic control can
make the post refuse or omit too much. It cannot make the post write a
new word.

**Sources, and what was not read again**

The session could not reach haascnc.com (the fetch command was not
permitted). The classic facts below are from the public Haas Mill
Operator's Manual 96-8000 (the classic control), which `haas.cps` already
cites for Setting 77. They were written from memory of that manual and
were **not read again in this session**. The reviewer or the tester
(Discord user WVRailForge, VF-7, 2005) must confirm them at the manual or
at the control.

| Difference | Classic source (96-8000) | Confidence |
|---|---|---|
| A program is stored under `Onnnnn` (five digits) and a program that the control receives starts with `%` and its O word | "Program numbers" and the RS-232 / file transfer sections | high |
| `G187` with a `P` smoothness level exists only on later classic software; early software has `G187 E` only, or no `G187` | G-code list, G187; Settings 85 and 191 | medium: the software version of the change was not found |
| `M08`/`M09` flood, `M88`/`M89` through-spindle coolant, `M83`/`M84` auto air gun are in the classic M-code list | M-code list | high |
| `M07` shower coolant and `M73`/`M74` tool air blast are not in the classic M-code list | M-code list (absence) | medium |
| Extended work offsets `G154 P` | not used: the post writes G54-G59 only for both controls (#931, #1979) | no change |
| Macro words of the probing blocks (`G31`, `#5061`, `#3000`, `#3006`, `G10 L2`) | same option and same words on both controls, as far as known | no change |

**Why a post option and not a machine-file field**

A machine file has no field that reaches `postOptions`. The one field
that states a control, `controller.identity`, needs an exact
`nc_software` text. A shipped template cannot know the software version
of a shop's control, and an invented one is a false statement. A post
option needs no new Rust code and no new machine-file form.

The cost: the "Haas VF-7 Classic" machine does not select `classic` by
itself. Its `general.description` tells the user to set the option. A
user who does not set it gets the `ngc` output, which is the output of
today.

**What was dropped**

- A machine-file field for the control generation (new parse, mirror,
  validation and editor code). It can come later; the option then gets a
  third choice that reads the machine.
- `G187 E` without `P` for classic. It is correct only for some classic
  software versions. No word is safer than a word that some controls
  alarm on.
- An allow-list of classic coolant codes. A shop's own relay code (for
  example a user M code for mist) is the machine file's statement, and
  the post has no reason to refuse it. The refusal covers the two codes
  whose meaning this post takes from the NGC manual.
- A refusal of an unnumbered classic program. The Fanuc post writes the
  engine's number 1 in the same case, and the user can state a number.
- The 4th axis of the tester's machine (#1984).

**The machine file's numbers**

Travel 2134 x 813 x 762 mm, 7500 rpm, 14.9 kW, feed 12700 mm/min, rapid
15240 mm/min, 20 tools, CAT40. These are typical values for a 40-taper
VF-7 of about 2005, from memory of Haas' published specifications. They
were not read again in this session. The file's description says so, in
the form of the FluidNC 3040 template: the owner confirms each value.

**Cost to change later**

Low. The option, the three guards and the golden are in `haas.cps` and
one test module. A confirmed classic fact (for example "this software
version reads G187 P") changes one guard and the golden.
