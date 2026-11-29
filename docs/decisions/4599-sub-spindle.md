## #4599 - Sub-spindle lathes, and how multi-spindle and multi-turret turning fit CamCraft

**Decided:** turning stays in the existing lathe family and the existing rotary chain. Work spindles and channels
become data in the `.mch` kinematics tree; each operation names its spindle stage and its channel; the transfer is an
operation of its own; the post writes one stream for each channel. #4599 is the first stage: the sub-spindle, the
transfer and the stock carry.

**Why:** CamCraft already ships 2-axis turning, C-axis live tooling and a transfer record. A parallel turning system
would duplicate the generators, the stock and the posts.

**Dropped:** a lathe-only kinematics model (the rotary chain covers a B head); a transfer as a side effect of the
part-off (it could not carry its own parameters or be refused by name).

**Cost to change later:** the `.mch` work-spindle and channel parts, and the `SetupDef` stage list, become project-file
data.

## 1. Decision in one line

Turning is in scope. CamCraft already ships it (`README.md:5-6`: "milling machines and lathes"; 111 turning rows in
`CHANGELOG.md` since v0.8.0). The work extends the existing lathe family and the existing rotary chain. It adds no
parallel turning system.

## 2. What exists

- **Operations:** Facing, ProfileRough, ProfileFinish, GrooveRough, GrooveFinish, Part, Threading, Chamfering,
  TaperTurning, MultiPassTurning, FormTurning, BoringTurning (`crates/app/src/operation/kinds.rs:2315-2502`). Also
  on-centre drill (`lathe_voice.rs`), cross drill (`operation/cross_spindle.rs`), and radial C-axis live tooling,
  indexed (#33 owes the continuous form).
- **Generator:** `crates/motion/src/turning/`. A lathe toolpath is an ordinary `cl::Toolpath` on one meridian
  half-plane. Lathe meaning comes from stream PARAMs (`ToolOrientation`, `LiveTool`).
- **Machine:** `Kind::Lathe`, `Kind::MillTurn` (`crates/post/src/machine/kind.rs:37-40`). Spindles are `head` parts.
  `Machine.spindles` counts them (`def.rs:190-195`). No shipped file has more than one head.
- **Transfer:** `Record::Transfer{from,to}` exists (`post/src/post/cnc.rs:52`, `engine.rs:479-491`). The gate refuses
  it unless the machine has two spindles (`app/src/machine/mod.rs:228-230`). No post writes it. A turned-stock carry
  to a second operation is refused by name (`stock_sim_carry.rs:56-62`).
- **Posts:** `fanuc-lathe.cps`, `tormach-lathe.cps`. These are long-hand (no G71/G72/G70). They have G76 and G32/G33,
  and C live tooling on Fanuc. A Y move off the meridian is refused. There is no G12.1/G112 and no G07.1.
- **Simulation:** revolved sweep on the field stock (`crates/sim/src/stock_sim/field_lathe.rs`).

## 3. What production lathes need that is missing

| Machine class | Missing |
|---|---|
| Sub-spindle lathe | a second work spindle in the `.mch`; operations assigned to a spindle; the pick-off transfer (sync spindles, close the sub chuck, part off, withdraw); the stock carry through the transfer; post words |
| Y-axis lathe | live milling off the meridian (Y words, G17/G18/G19 planes); polar interpolation (G12.1/G13.1, alias G112/G113); cylindrical interpolation (G07.1); face and axial live stations |
| Twin-turret lathe | turrets as channels; one program stream for each channel; wait codes between channels; operations assigned to a channel; a gate for two tools on one spindle at the same time |
| Mill-turn with a B-axis head | a B head plus a C spindle; tilted turning and tilted milling |

## 4. Architecture

### 4.1 Machine: spindles and channels are data in the kinematics tree

- A work spindle is a part that turns the work (`turns_part`). The main spindle and the sub-spindle are two such
  parts. The sub-spindle stands on its own linear axis (often W or a second Z). The tree already allows this; the
  readers count heads, not work spindles, so the reader learns the work spindle as a stated part type.
- A channel is a stated group of axes with one tool station: a turret with its X/Z (and Y), or a milling head. A
  machine with no `channels` key has one channel, so each existing file reads as today.
- The same rotary-chain solver (kinematics note) serves a B-head mill-turn: the B head with a C spindle is the
  head/table class. No lathe-only kinematics.

### 4.2 Document: each operation states its spindle and its channel

- `SetupDef` gets an ordered list of spindle stages (main, then sub). Each operation belongs to one stage and one
  channel. Each change goes through an undoable command with its MCP tool (AGENTS.md "Everything Is a Command").
- The transfer between two stages is an operation of its own kind in the Turn family. Its parameters are the
  pick-off position, the spindle sync, the clamp and the part-off link. It is not a side effect of a part-off.
- The stock carry through the transfer reuses the field stock. The stock turns over to the sub-spindle frame (a
  flip about the X axis and a shift in Z). The refusal in `stock_sim_carry.rs` is replaced by this carry. It is not
  removed without a carry.

### 4.3 Post: one stream for each channel

- The post engine gives each channel its own record stream. A multi-channel post writes one program for each
  channel (`O1000` for the upper turret, `O2000` for the lower, or the `$1`/`$2` path form). It writes a wait code at
  each sync point. Each wait is numbered, and the two streams must hold the same set of numbers.
- The wait-code numbers, the spindle-sync words and the polar/cylindrical interpolation words come from the
  controller manual of each dialect. They are machine-file data where the control makes them parameters, as Fanuc
  does with the wait M-code range.
- A one-channel machine gets one stream, as today. The goldens of the existing lathe posts do not change.

### 4.4 Gate

- Two channels must never cut the same spindle at the same time unless the operation says so (balanced turning).
- Each wait must have its pair in the other stream.
- A transfer needs the sync spindle speed stated.

These are named refusals.

## 5. Order

1. Sub-spindle stage, transfer operation and stock carry (#4599): every second-side program needs it, and the transfer
   record exists already.
2. Live tooling beyond radial-indexed: axial and face stations, Y-axis milling, G12.1 polar and G07.1 cylindrical
   interpolation (after the continuous C of #33).
3. Twin turret: channels, one stream for each channel, paired waits.
4. B-head mill-turn, on the rotary-chain solver (#4597).

## 6. Sources (public only)

- FANUC Series 0i-TF / 30i-B operator manuals (public editions): multi-path control and waiting M-codes, G12.1/G13.1
  polar interpolation, G07.1 cylindrical interpolation, spindle synchronisation.
- ISO 6983-1 (RS-274) for the base words.
- Machining handbooks for the transfer sequence (Machinery's Handbook, turning chapters).
