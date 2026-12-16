# tldw-nugget

Minimal, timestamped notes from the YouTube video you're watching, for Obsidian or Logseq.
It's a remake of [yt2logseq](https://github.com/cmdoret/yt2logseq).

How it works:
1. A browser extension (Chrome MV3) reads the video's captions from the page.
2. Any OpenAI-compatible LLM (local or cloud) picks out the key points.
3. The extension renders them with clickable timestamps.

- **Obsidian / markdown:** `- [01:23](https://youtu.be/ID?t=83) point`. These links work in any markdown app. Plugins such as Timecodes or Media Extended play them inside Obsidian.
- **Logseq:** `{{video url}}` with child blocks `{{youtube-timestamp 83}} point`, which seek the embedded video.

## Build

Requirements: Rust with the `wasm32-unknown-unknown` target, `wasm-bindgen-cli` matching the version pinned in `Cargo.toml`, and Node.

```sh
rustup target add wasm32-unknown-unknown
rustup component add clippy rustfmt
cargo install wasm-bindgen-cli --version 0.2.130
npm install
npm test        # cargo test
npm run lint    # rustfmt + clippy
npm run build   # -> extension/pkg/ + extension/panel.js
```

Load it: open `chrome://extensions`, turn on Developer mode, click *Load unpacked*, and select `extension/`.
Click the toolbar icon to open the side panel, then fill in *Settings*.

## LLM backends

Any `/v1/chat/completions` endpoint works: Ollama, LM Studio, llama.cpp server, vLLM, OpenRouter, OpenAI, or the OpenAI-compatible endpoints of Gemini and Anthropic.

Ollama needs two environment variables:

```sh
OLLAMA_ORIGINS='chrome-extension://*' OLLAMA_CONTEXT_LENGTH=32768 ollama serve
```

Without `OLLAMA_CONTEXT_LENGTH`, Ollama silently truncates long transcripts. A 1 h video is about 15k tokens.

## Docs

- [Architecture](docs/architecture.md)
- [Plan / next steps](docs/plan.md)
