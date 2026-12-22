# What this is

a Rust cross-platform tool (Windows-first) that views `.flp` project information and backports v21/24/25/26 projects to 20.0.5's format, and newer projects to 24.2 or 21.2. The 20.8 transform is the intermediate stage; the 20.0.5 post-pass and the v10 profile both layer on it. The GUI `easyflp.exe` (mike-ui) is the main app. The CLI `easyflp-cli.exe` is a thin wrapper over the same library crate. `FORMAT.md` is the format knowledge — read it before touching `convert.rs`.

## Build / run / verify

```bat
build_and_run.bat
```

The script kills a running easyflp.exe, builds Release (both binaries), and relaunches the GUI. Scripted checks use the CLI: `easyflp-cli.exe convert <file>` (prints notes/warnings; exit code reports success) and `easyflp-cli.exe info <file>` (prints project information). Legacy `--convert` / `--info` spellings still work.

Cargo lives at `%USERPROFILE%\.cargo\bin`; the .bat scripts add it to PATH.

## Repository map

- `src/lib.rs` — library crate root; both binaries build on it.
- `src/flp.rs` — TLV event stream parse/serialize, opcode constants, text decoding.
- `src/info.rs` — project information extraction for the viewer.
- `src/convert.rs` — the retarget transform (`retarget` with a `Layout`; `to_fl208` is `retarget(src, &FL208)`). The heart of the app.
- `src/convert200.rs` — the *20.8* to *20.0.5* post-pass and the public entry `to_fl200`.
- `src/convert24.rs` — the *24.2* and *21.2* targets: `retarget` with the `FL24` or `FL21` layout, then plugin gates and native state rules. Public entries `to_fl24` and `to_fl21`.
- `src/native.rs` — the native plugin state rules that the *20.0.5*, *21.2* and *24.2* targets share: the known state forms per version, and the rewrites from a newer form to an older one.
- `src/wrapper.rs` — Fruity Wrapper state chunk parse/build, shared by both back-end profiles.
- `src/package.rs` — zip read/write (a `.zip` input carries its non-flp entries through).
- `src/bitmap.rs` — finds BMP headers with a negative palette count (the FL 12.5 to 26.1 palette overflow) and sets the count to 0.
- `src/ops.rs` — shared load / convert / write operations; the single implementation both binaries call.
- `src/cli.rs` — the `easyflp-cli` binary: `info`, `convert`, `gui` subcommands.
- `src/main.rs` — the `easyflp` binary (the GUI app) entry point.
- `src/gui/mod.rs` — the mike-ui interface (open screen, target picker, convert, project facts).
- `mike-ui/` — the UI kit, a git submodule. Run `git submodule update --init` after a clone.
- `installer/easyflp.iss` — the Inno Setup 6 script for `easyflp-setup.exe`. It reads the version from `Cargo.toml`.

## Invariants

- **Roundtrip gate**: conversion is allowed only when `serialize(parse(x)) == x`. Never
  weaken this check.
- **The claimed version is not the gate.** The program's loaders demand version-correct
  *structures* regardless of the `0xC7` string. Rewrite structures, never just headers.
- The post-20 delete set in `convert.rs` is empirical (opcode diff of the two truth
  files). Extend it only with byte-level evidence from real program saves.
- Unknown events that survive conversion are warned about, never silently deleted.
- Wrapper records (`0xD5` sub-records, `0xD4` field B) are plugin-format dependent, not
  version dependent. The converter must carry them through unchanged. A "Fruity Wrapper"
  `0xD5` has three exceptions, all version-dependent host fields: the leading state version,
  chunk 57, and byte 12 of chunk 2. Every other chunk passes through unchanged. A native
  plugin state passes through unchanged unless `src/native.rs` or a target post-pass has a rule
  for it; a native plugin keeps its own state header in the leading bytes.
- **Hostile bitmaps**: every output passes through `bitmap::neutralize`. A BMP header with
  `biClrUsed >= 0x80000000` triggers the FL 12.5 to 26.1 palette overflow. The pass sets
  that count to 0. This is the one plugin state rewrite without a version reason. Never
  remove it.

## Comments — the rule

Default: no comment. Code must explain itself through naming and structure. A comment is justified only when it carries information unrecoverable from the code: a non-obvious external constraint (specific version format behaviour), a deliberate deviation a reader would want to "fix" back, or a reference that saves a research session. Never write restatements, section banners, or edit narration. If unsure whether a comment qualifies, it does not.

## Technical writing

Technical text: ASD-STE100 style. Max 20 words per sentence in instructions, 25 in descriptions. Imperative for steps, one instruction per sentence, condition before command. Simple tenses only — no present perfect, no -ing verbs, no should/would/may/might. Active voice. One word per meaning — no synonym rotation. No contractions, keep articles and "that". Delete filler: simply, robust, seamlessly, leverage. Code and identifiers stay exact.