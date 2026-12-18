# tldw-nugget

Generate minimal timestamped notes from a Youtube video, using the format of your favourite note-taking system.

How it works:
1. A browser extension (Chrome MV3) reads the video's captions from the page.
2. Any OpenAI-compatible LLM (local or cloud) picks out the key points.
3. The extension renders them with clickable timestamps.

Or, with no browser and no LLM server, the `tldw-nugget` command does all three with a local model.

- **Obsidian / markdown:** `- [01:23](https://youtu.be/ID?t=83) point`. These links work in any markdown app. Plugins such as Timecodes or Media Extended play them inside Obsidian.
- **Logseq:** `{{video url}}` with child blocks `{{youtube-timestamp 83}} point`, which seek the embedded video.

## Install

Build it with [Nix](https://nixos.org/download):

```sh
git clone https://github.com/cmdoret/tldw-nugget && cd tldw-nugget
nix develop --command just build
```

Load it: open `chrome://extensions`, turn on Developer mode, click *Load unpacked*, and select `.output/extension/`.
Click the toolbar icon to open the side panel, then fill in *Settings*.

## Command line

`tldw-nugget` fetches the captions itself and runs Gemma 4 E2B on your machine: a 4 GB download on first use.

```sh
nix develop --command just rust::run https://youtu.be/dQw4w9WgXcQ > note.md
```

Add `--format logseq` for Logseq.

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
- [Contributing](docs/contributing.md)
