## #4691 - Keep projects open with held dovetail tools

**What was decided**

- The project loader keeps stored dimensions when a Dovetail has a corner fault and the tool is otherwise sane with `corner_r` equal to zero.
- The loader reports the tool and the rule it breaks. The hold also covers a radius above half the diameter, as specified in the issue.
- Negative finite radii and independently invalid tools keep their current rejection. Typed JSON decoding and non-finite JSON handling stay unchanged.
- The existing named operation tool guard blocks generation and posting. The loader discards cached moves and stamps only for operations tied to the held tool, because rest machining reads predecessor caches directly. The guard checks the tool again when the user repairs it.
- Repair requires explicit regeneration.

**Why**

- Keeping the dimensions lets the user open and repair the project.
- The named operation guard prevents generation or posting from using the held tool. Rechecking after repair keeps the guard current.
- Preserving existing rejection for negative radii and independently invalid tools keeps unrelated validation behavior stable.

**What was considered and dropped**

- Changing geometry during load was dropped because it would hide the stored fault.
- A new load or persistence marker was dropped because the existing operation tool guard can block use and recheck repaired tools.
- Changing typed JSON decoding or non-finite JSON handling was dropped because this decision only covers the stated corner fault.

**What it would cost to change later**

- Future support for new eligible data must define that data explicitly and verify it against the normal guards.
- A new marker or altered decoding would add persistence and validation behavior that would need coverage across project loading, repair, generation, and posting.
