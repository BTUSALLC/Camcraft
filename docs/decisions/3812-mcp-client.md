## #3812 - An opt-in stdio client for external MCP servers

**What was decided.**

- The client speaks MCP revision 2025-06-18 only. A server that answers a
  different revision, or that offers no tools, is stopped.
- It starts an entry only when `enabled` is true. Nothing in the app calls
  the client yet.
- A timeout or a cancel sends `notifications/cancelled`, and the session
  stays usable. The protocol does not permit that for `initialize`: a
  handshake that does not end stops and collects the child.
- A line that is too long, a line that is not JSON, or the end of the output
  ends the session. A new `connect` is the recovery.
- A server id starts with a letter and has letters, digits and `-` only. With
  no underscore in the id, the first `__` of a full name ends it. No built-in
  tool name contains `__`; a test keeps that true.
- An external tool that a provider would refuse is not offered: a bad name, a
  top-level combinator, or a `$ref` that is not in the schema. One bad schema
  fails the whole chat request. `properties` is added when it is absent.
- The child does not get an environment variable whose name contains KEY,
  TOKEN, SECRET, PASSWORD, PASSWD or CREDENTIAL. The provider keys can be in
  the environment. The other variables pass: the program needs `PATH`, the
  home folder and the display. No shell reads the command.
- `prefs.json` gets `externalMcpServers`. Its keys are camelCase, as each
  other key of that file is; the issue writes them in snake_case.
- A malformed entry, an entry with a repeated id, or an entry whose command
  line seems to carry a secret is refused. On load it is left out, with a note
  that never has the text of the command line. On save it is left out and
  logged, and the rest of the file is written. The next save of any
  preference thus removes a refused entry from the file.

**Why.** An external program is untrusted input. Each wait has a limit, each
name has one reading, and one bad server or tool does not hide the others.

**Not done here.** `trusted_hash`, `allow_cloud_data` and
`allow_read_only_auto` are stored and not enforced. The issue does not say
what the hash covers. They must be enforced before the first caller of the
client ships. The settings page and the chat dispatch are also not here.

**Considered and dropped.**

- An MCP SDK: a new dependency for four messages.
- Empty environment for the child: it breaks programs that need a display or
  a home folder.
- An error from the whole save when one entry is refused: a theme pick must
  still be saved.
- A reader that skips lines that are not JSON: the specification forbids
  them, and a skipped line can be a cut-off answer.

**Limits.** The secret guard knows the usual shapes only: a credential option
or variable, a header, the start of an issued key, a URL with a user part. It
cannot find each secret, and it can refuse an innocent argument. On Windows
the child can show a console window. A ping that comes between two calls is
answered at the next call. Up to 256 of CamCraft's messages
can wait for the writer thread; when the server reads none of them, the
session ends with "the server does not read its input". A server that asks
for more than 256 replies faster than its input is written also ends it.

**Cost to change later.** Low. The wire, the child process, the tool names
and the preferences are four modules.
