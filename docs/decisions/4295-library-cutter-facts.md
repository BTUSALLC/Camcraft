## #4295 - Store cutter facts and insert running data in the component library

Keep `camcraft-components/1` and use the same optional `milling` and
`running` keys as the project file. Existing libraries read without a
migration, and the shared row checks apply to both formats.

Hash the same content for a library entry and its document copy. Keep
the original hash input for entries with neither optional field, so
their saved links retain the same hash. Extend the hash input when an
entry carries cutter facts or running data. Sync takes both fields
from the library, including an absent value.

A format version increase would require another reader path for
existing files. Making the keys mandatory would require rewriting
every entry. A future change to the plain-entry hash would need a
compatibility check for existing links.
