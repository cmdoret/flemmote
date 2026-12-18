# Plan

## 1. Validate v1 on real YouTube (not tested yet)

- [ ] Caption grab: check which path works (direct `baseUrl` or the CC-toggle fallback) on manual and auto-caption videos.
- [ ] One local model (Ollama) and one cloud endpoint, end to end.
- [ ] Timestamps: deep links open at the right moment in Obsidian, and `{{youtube-timestamp}}` seeks in Logseq.
- [ ] Video ≥1.5 h with a local model: the last point lands near the end (catches silent context truncation).
- [ ] Tune `SYSTEM_PROMPT` and `WINDOW_SECS` on a few real videos.

## 2. v2: one binary, no server (`components/cli`)

Everything in the Rust binary: no LLM server, no yt-dlp, no ffmpeg.

- [x] `tldw-nugget <video> [--format]`: captions from YouTube's player API, note from Gemma 4 E2B run by mistral.rs.
- [ ] Validate on real videos: speed on CPU, note quality, a video ≥1 h.
- [ ] Nix package, so `nix run github:cmdoret/tldw-nugget -- <url>` works.
- [ ] `--native-host` and `install-host`: the extension asks the binary instead of an LLM server, in Chrome and Firefox (native messaging; with the Firefox build: `sidebar_action`, `background.scripts`).
- [ ] No captions: audio → 16 kHz mono (symphonia, rubato) → local ASR (whisper-rs, candle's Whisper, or Gemma 4's audio input on 20 s windows) → cues.
  - Downloading the audio is the hard part: YouTube's stream URLs need its JS challenges solved.

Constraints: the iOS client version in `youtube.rs` must follow YouTube's. mistral.rs comes from git (newer releases are not on crates.io), and its loose requirements need two pins in `components/cli/Cargo.toml`. YouTube ToS forbids downloading, so never publish to the Chrome Web Store.

## Later (only if needed)

- Topic tags picked from existing vault tags (the native host can read the vault).
- Gemini direct-URL mode (no transcript, sees visuals).
- Chapters / nested points.
- Logseq DB version: check whether the macros still work.
