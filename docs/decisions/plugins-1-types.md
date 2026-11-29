## plugins-1 - camcraft-plugin: the types of WebAssembly plugin packages (no runtime)

No issue number yet. This file gets the number of its issue before the PR opens.

**What was decided.** A new leaf crate `camcraft-plugin` (`crates/plugin`) holds the types of a plugin
package. It runs no plugin code and has no `camcraft-*` dependency. It has:

- `parse_manifest`: the strict parse of `plugin.json`. An unknown field is refused. Each refusal is
  `PluginError::InvalidManifest { field, why }`, and `field` is the path of the field
  (`runtime.entries[0].kind`).
  - `id`: 1 to 64 lowercase letters, digits and hyphens, no hyphen at the start or the end.
  - `name` (1 to 80 characters), `description` (optional, at most 240), entry `label` (1 to 80): no
    control characters.
  - `version` and `min_host_version`: strict `major.minor.patch`, digits only, no leading zero.
  - `capabilities`: `name@major.minor`, 1 to 16 items, each name one time. The host has `importer@0.1`.
    While the major version is 0, the minor version must be equal. From 1.0, the host serves each older
    minor of the same major. An unknown or newer capability is `PluginError::Unsupported`, with the
    text "update CamCraft or the plugin". An importer plugin must list `importer`.
  - `runtime.module`: one lowercase file name that ends in `.wasm`, with no folder part.
  - `runtime.entries`: 1 to 32 entries with different names, all of one kind. Only the kind `importer`
    is accepted. The refusal of another kind names that kind.
  - Entry `extensions`: 1 to 32, lowercase letters and digits, no dot. `input_schema`: a JSON object.
    The host checks it against the subset that a dialog can draw (`type: object`, `properties` of the
    types boolean, integer, number, string, or a string `enum`). A schema outside the subset is kept and
    flagged `Drawable::No(reason)`. `slots`: at most 16 objects, kept for the UI slice.
  - `runtime.permissions`: `net` must be absent or false. `input_folder` is a flag.
  - `runtime.limits`: `fuel`, `memory_mib`, `deadline_ms`, `host_calls`, `stack_kib`. Defaults:
    10,000,000 fuel, 64 MiB, 5,000 ms, 256 host calls, 512 KiB. Importer ceilings: 10^12 fuel,
    4,096 MiB, 600,000 ms, 1,048,576 host calls, 1,024 KiB. A value over the ceiling is
    `OverCeiling { limit, requested, allowed }`. A value of 0 is refused.
  - Hard limits: component 64 MiB, JSON in or out 1 MiB, manifest 64 KiB (checked before the parse),
    one `source.read` chunk 1 MiB, 1,024 notes.
- `approval_hash`: SHA-256, as lowercase hex, over a domain tag `camcraft-plugin-approval-v1\0`, then
  the manifest and the component, each with its length as 8 bytes little-endian before it. The length
  prefixes make sure that two different (manifest, component) pairs never give the same hashed text.
- `Package`: the manifest bytes, the component bytes and their hash. The bytes that are hashed are the
  bytes that run.
- `Grant`: the stored approval (`plugin_id`, `approved_hash`, `limits`, `input_folder`), with serde and
  `deny_unknown_fields`. `Grant::allows(hash)` is true only for the exact hash. `Grant::effective`
  refuses another plugin id, a changed package, a granted limit over the manifest's value
  (`OverCeiling`) and an input folder that the manifest does not ask for. A new plugin has no grant,
  so it is off until the user approves its exact hash (design decision 9.4).
- `PluginError`: permission-denied, invalid-manifest {field, why}, invalid-input, limit-exceeded
  {limit, allowed}, over-ceiling, trap, cancelled, unsupported, import-failed. Each `Display` text is
  plain English, for example `limit exceeded: fuel 10000000`.
- `crates/plugin/wit/plugin.wit`: the package `camcraft:plugin@0.1.0` with the interfaces `types`,
  `log`, `control` (progress, cancelled), `source` (size, read of at most 1 MiB), `importer`
  (`import-file(entry, params-json) -> result<import-result, plugin-error>`) and the world
  `importer-plugin`. An `import-result` is a mesh (`positions: list<f32>` as x, y, z triples,
  `triangles: list<u32>`), the units (`mm` or `inch`) and the notes (what was not carried over).

**Why.** The design note (sections 1-5, 7 and 9) puts the manifest, the limits, the errors and the
approval in one leaf crate, so that the review of the types is separate from the review of the
WebAssembly runtime (slice 2), and so that `app` can read a manifest without a runtime. The parse is a
field-by-field walk over `serde_json::Value` and not a `#[serde(deny_unknown_fields)]` struct, because
the refusal must name the field by its path; serde's error text does not give the path as data.

**Outside dependency.** `sha2 = "0.11"` (RustCrypto, MIT OR Apache-2.0, pure Rust). It is new in the
workspace `[workspace.dependencies]`, with a licence comment. It is not a new crate in the tree:
`Cargo.lock` already has `sha2 0.11.1` as a direct dependency of `secret-service` (the keyring store of
#1945); the lock gets only the `camcraft-plugin` row. The notice is in the "AI provider transport"
section of `assets/ui/LICENSES.md`, which names the RustCrypto `sha2` crate. A new dependency in the
workspace manifest needs the `needs-maintainer` hold.

**Considered and dropped.**

- `semver` crate for the versions: dropped. The rule is a strict `major.minor.patch` without
  pre-release or build parts; that is 15 lines. `semver` is in the lock only as a build dependency of
  `rustc_version`, and it accepts more forms than the manifest permits.
- A hand-written SHA-256: dropped. A hash for a security approval must be a reviewed implementation.
- `ring::digest`: dropped. `ring` is in the lock, but it builds C and assembly code, and it does not
  build for `wasm32-unknown-unknown` without a C toolchain. `camcraft-plugin` builds for wasm32
  (`cargo check -p camcraft-plugin --target wasm32-unknown-unknown` is clean).
- `updates { github }` in the manifest: dropped for v1 (design decision 9.4). The field is refused as
  unknown.
- A metadata-only package (no `runtime`): dropped. Each CamCraft plugin runs a component.
- A depend on SolidCraft's `craft-plugin` crate: dropped (design decision 9.2). Its WIT and payloads are
  SolidCraft designs.

**Provenance.** The design mirrors SolidCraft's plugin system (MIT OR Apache-2.0: `docs/plugins.md`,
`docs/plugin-runtime.md`, `crates/craft-plugin`). No code was copied: each file of `crates/plugin` is
written fresh. The default limit values are the values that SolidCraft's documentation gives. The
version form is the core form of Semantic Versioning 2.0.0. The schema keywords are a subset of JSON
Schema 2020-12. SHA-256 is FIPS 180-4.

**Gate.** The new crate is not in the lists of `xtask/src/plan.rs` (`ALL_CRATES`, `BATCH_CRATES`,
`CLIPPY`), so `cargo xtask gate` does not run its tests yet. The tests run with
`cargo test -p camcraft-plugin`. A PR that adds the crate to those lists is a process change.

**Cost to change later.** The WIT package is version 0.1.0. A change of the interface is a new minor
version (`importer@0.2`), and the host can serve the two versions. The approval framing has its own
tag; a new framing gets a new tag, and each stored grant must be approved again.
