## #4567 - Add a tool in guided setup

**Decision:** Keep the guide's draft separate from the standard tool editor. Save the new tool, its selected built-in holder and its cutting data with one `AddTool` command. Reuse the same validation for Review and Finish. Use a small shared heading and navigation row for the first guide in #4566.

**Why:** Back and Cancel only change the guide. The command checks the actual tool, holder and destination before it writes. A document tool can supply its cutter definition and cutting data. A new holder uses the built-in gauge length and the stick-out derived from the cutter.

**Alternatives:** Calling `SetToolBody` after `AddTool` would allow custom gauge and stick-out values but could leave a new tool behind if the holder command refused the draft. `DuplicateTool::new` preserves the stored assembly and drawn cutter, but it takes only a source name. It cannot validate or land the guide's edited draft. The guide refuses the drawn-cutter copy and says which records a document source supplies. Copying an assembly into an editable guide or changing the holder placement at creation would need an atomic command path with its own validation.

**Visual verification:** In Dark and Light, open Tool library and capture its header with both creation buttons. Open the guide and capture Starting point, Cutter geometry with Advanced expanded, Holder and stick-out with a fitting ER holder, and Review with optional cutting data expanded. Capture a refused Review in each theme and check the reason, disabled Finish and visible Cancel. Repeat at narrow window width to check that the drawing moves below the fields. Keep the captures as review evidence outside the source tree.
