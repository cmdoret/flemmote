# Agent Instructions

## Project

flemmote turns the captions of a YouTube video into a short note with timestamps: in
the browser through any OpenAI-compatible LLM, or on the command line with a local model.
Read `docs/architecture.md` before changing the pipeline.

- Logic is in Rust and tested, in the core when the extension and the CLI share it. The
  extension only does I/O: grab captions, call the LLM, show the note.
- Timestamps come from the transcript, never from the model alone: they are snapped to
  caption segments.

## Structure

Code lives in `components/<name>/`, instead of `src/`:

- `components/core/`: the Rust crate, compiled to WASM for the extension and linked into
  the CLI. `Video` in `src/lib.rs` is its whole API.
- `components/cli/`: the `flem` binary. `src/youtube.rs` fetches the captions,
  `src/model.rs` runs the model with mistral.rs.
- `components/extension/`: the MV3 extension, for Chrome and Firefox. `src/panel.ts` is the
  panel, `src/manifest.json` its permissions.

`just build` writes the loadable extension to `.output/extension/`; `just rust::run <url>`
runs the CLI. Nix dev shells are in `flake.nix` and `tools/nix/`.

## Validation

Run inside the dev shell (`nix develop`, or direnv).

| Task | Command |
| --- | --- |
| Format | `just format` |
| Lint | `just lint` |
| Test | `just test` |
| Build, and type-check the TypeScript | `just build` |

## Skills

`.agents/skills/sdsc-ordes/` (just, nix) and `.agents/skills/rust/` (Rust), synced from
`tools/vendir/vendir.yml` by `just agents::sync`, which also links each skill into
`.claude/skills/`.

## Approach

Focus on keeping the repository readable, clean and maintainable:
- Always check rust code against the skills for conventions and patterns.
- Avoid over-engineering or unnecessary complexity.
- Keep comments lean, only mention what is directly relevant.
- When making tests, ensure test case are not redundant. Only test our code, not underlying libraries.

Do not repeat the same information multiple times throughout the repository unless it is of critical importance.
