# Agent Instructions

## Project

tldw-nugget turns the captions of the YouTube video in the browser into a short note
with timestamps, through any OpenAI-compatible LLM. Read `docs/architecture.md` before
changing the pipeline.

- Logic goes in Rust (tested), I/O in TypeScript: the panel only grabs captions, calls
  the LLM and shows the note.
- Timestamps come from the transcript, never from the model alone: they are snapped to
  caption segments.

## Structure

Code lives in `components/<name>/`, instead of `src/`:

- `components/core/`: the Rust crate, compiled to WASM. `Video` in `src/lib.rs` is its
  whole JavaScript API.
- `components/extension/`: the Chrome MV3 extension. `src/panel.ts` is the side panel,
  `src/manifest.json` its permissions.

`just build` writes the loadable extension to `.output/extension/`. Nix dev shells are in
`flake.nix` and `tools/nix/`.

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
- Avoid overengineering or unnecessary complexity.
- Keep comments lean, only mention what is directly relevant.
- When making tests, ensure test case are not redundant. Only test our code, not underlying libraries.

Do not repeat the same information multiple times throughout the repository unless it is of critical importance.
