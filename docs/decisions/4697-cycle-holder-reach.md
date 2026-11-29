## #4697 - Limit cycle depth at the first wider assembly band

Measure the depth from `Cycle::entry_z` to `Cycle::bottom_z`. The retract
plane includes air, and the stock's global top does not locate this hole.
Use the verifier's judged shank and holder bands. Each band's bottom is
measured from the commanded tip. The lowest band wider than the cutter
limits the depth. A band that fits the cutter's kerf or has zero length
does not reduce reach. Equality at the mouth has no penetration.

Keep the existing full-assembly limit when every band fits. Reject an
unreadable depth or tool stack through the same blocking cycle warning.
The full length cannot excuse steel below the mouth. An enclosing holder
cylinder alone would also reject a profiled nose that fits the hole while
its flange stays above the mouth.

Cycle records do not carry a bore radius or a clearance profile up the
hole. Use the cutter radius as the conservative bound. Do not infer extra
clearance from a planar rim or the distant stock boundary. To credit a
wider pre-existing bore later, the verifier needs proof of clearance along
the band path, including any stock above the bore.
