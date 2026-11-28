## #4511 - A setup-change stop cancels G43.4 before its lift

**What was decided.** The Fanuc post writes `G49` before the Z lift of
an M0 or M1 setup-change stop, in the same order as its Go-home path.
Doosan DNM already wrote that order; no change was needed there. The
sibling mill posts (Haas, Mazak) never arm `G43.4`, so they have no
setup-change TCPM order to correct. The pin posts a tilted section,
then an M0 and an M1 stop, and reads the program text to prove that
`G49` precedes the single lift and that the next preamble lifts no
second time.

**The research answer.** A bare `G49` can move Z on these controls.
It is not a pure mode bit. Confidence is HIGH for FANUC-series
controls and MEDIUM for Doosan DNM, which uses a FANUC-family control
but whose public documents do not describe TCP cancellation.

- FANUC Series 30i-MODEL A, *Tool center point control for 5-axis
  machining*, Additional Manual A-79348E, "Tool behavior at startup
  and cancellation": "When tool center point control is started
  (G43.4/G43.5) or canceled (G49), the tool moves by a tool offset
  value." The same manual's cancellation format accepts axis words
  (`G49 IP_`): the tool control point has an end position. Public:
  http://www.cncmanuals.com/fanuc/609/series-30i-model-a-tool-center-point-control-for-5-axis-machining-additional-manual/page/29
- Sharp Industries SVX500 operator manual (a FANUC-equipped machine),
  p.458, TCP note 3: on cancellation, the TCP coordinate system must
  switch back to the regular one and "the moving of the tool axis may
  collide with other objects"; setting parameters 5006 and 11260 can
  make only the coordinate display change. So the motion depends on
  machine parameters that a `.mch` file does not state. Public:
  https://sharp-industries.com/wp-content/uploads/2020/08/Operation-manual-SVX-500-Fanuc.pdf
- FANUC 30i/31i/32i *Common to Lathe/Machining Center Users Manual*
  B-63944EN/02, Safety Precautions, warning 12: a machine-coordinate
  command or a reference-position return in compensation mode
  temporarily cancels the compensation and gives unexpected machine
  behaviour; cancel compensation before such a command. Public:
  http://www.cncmanuals.com/fanuc/773/30i-300i-300is-ma-31i-310i-310is-ma-a5-32i-320i-320is-ma-common-to-lathe-machining-center-users-manual/page/10

The public sources settle that a `G49` *can* move the tool. They do
not settle the direction or distance for an individual installation:
that depends on the tilt, the tool offset and parameters 5006/11260.
We do not claim certainty for any one machine. A lift that is legal
under TCPM is the control's own tool-axis-direction retract (FANUC's
parameter-set retract amount and the `TRESC` signal with a `G10.6`
retract position), not a `G28` reference return. A post cannot emit
that procedure: it needs installed PMC signals and parameters that
the machine file does not carry. We therefore keep the conservative
rule: cancel compensation at a safe station, then lift. The section's
exit rapid has already placed the tip at its clearance height before
the post writes `G49`. Where that is not true, the operator must use
the control's own TCP retract; the post does not invent one.

**Why.** A `G28` while `G43.4` is armed is a reference return in
compensation mode. FANUC warns against it. The Go-home path and the
#4341 tool-change lift already cancel first. The setup-change branch
was the one path that omitted the cancellation after a tilted
section. One added block makes the three stop paths agree.

**Considered and dropped.** Reordering to lift first, then `G49`,
keeps the old alarm risk from the reference return. Writing a
tool-axis retract instead of `G49` needs machine parameters we cannot
read, so it would guess. Adding a named refusal whenever a tilted
section ends in a setup-change stop would reject a legal program that
the existing order handles safely. Doosan needed no edit: its
`afterOp` already writes `G49` before the lift.

**Cost to change later.** The rule is one block in Fanuc's `afterOp`.
The test reads program text only; it does not build or change goldens.
Changing the order again means updating the pin and this record. No
new dependency is added.

**Not exercised.** No G-code was run on a FANUC or Doosan control.
No machine parameter for TCP cancellation was read from a real
installation. The tool-axis retract named above is reported from
public manuals, not implemented here.
