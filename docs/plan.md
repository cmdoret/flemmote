# Plan

## 1. Validate v1 on real YouTube (not tested yet)

- [ ] Caption grab: check which path works (direct `baseUrl` or the CC-toggle fallback) on manual and auto-caption videos.
- [ ] One local model (Ollama) and one cloud endpoint, end to end.
- [ ] Timestamps: deep links open at the right moment in Obsidian, and `{{youtube-timestamp}}` seeks in Logseq.
- [ ] Video ≥1.5 h with a local model: the last point lands near the end (catches silent context truncation).
- [ ] Tune `SYSTEM_PROMPT` and `WINDOW_SECS` on a few real videos.

## 2. v2: native host + CLI (videos without captions, no playback)

Same crate, adding a native `components/core/src/main.rs`:

- `tldw-nugget <url> [--format]`: CLI.
- `tldw-nugget --native-host`: Chrome/Firefox native messaging (length-prefixed JSON over stdio).
- `tldw-nugget install-host`: writes the host manifests.

Pipeline:

- Captions: `yt-dlp --skip-download --write-subs --write-auto-subs --sub-format json3`.
- No captions: `yt-dlp -f ba` → 16 kHz mono → local ASR → cues → the existing `Video` pipeline.
  - ASR candidates: sherpa-onnx with Parakeet TDT 0.6B v3 (fast on CPU, EN + 25 EU languages), or whisper-rs (large-v3-turbo).
- LLM call via `ureq`, using the same request body.
- Extension: when a video has no captions, send the video id to the host instead of failing.

Constraints: needs yt-dlp + ffmpeg on the host's PATH. YouTube ToS forbids downloading, so never publish to the Chrome Web Store.

## Later (only if needed)

- Firefox build (`sidebar_action`).
- Topic tags picked from existing vault tags (the native host can read the vault).
- Gemini direct-URL mode (no transcript, sees visuals).
- Chapters / nested points.
- Logseq DB version: check whether the macros still work.
