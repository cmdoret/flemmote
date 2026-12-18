![# flemmote](docs/assets/logo/flemmote-lockup-light.svg)

Turns a YouTube video into a short note for Obsidian or Logseq, listing key points with timestamps.

```markdown
> Neural networks process input through layers of weighted sums and activation functions to recognize patterns.

- [3:46](https://youtu.be/aircAruvnKk?t=226) Network has input layer (784 neurons) and output layer (10 neurons).
- [11:15](https://youtu.be/aircAruvnKk?t=675) Bias is added to the weighted sum before activation.
- [17:30](https://youtu.be/aircAruvnKk?t=1050) ReLU is often used instead of sigmoid for modern networks.
```

It reads the video's captions, so a model never makes up a timestamp. Use it in two ways:

```mermaid
flowchart LR
    V[YouTube video] --> E[Chrome extension] --> S["OpenAI-compatible endpoint"] --> N[Note]
    V --> C[flem command] --> M["Built-in local model"] --> N
```

Both are built with [Nix](https://nixos.org/download):

```sh
git clone https://github.com/cmdoret/flemmote && cd flemmote
```

## Browser extension

![Browser Demo GIF](docs/assets/flemmote-demo.gif)

```sh
nix develop --command just build
```

In Chrome or Chromium, open `chrome://extensions`, turn on *Developer mode*, click *Load unpacked*, and select `.output/extension/`.
The toolbar icon opens the side panel: set your LLM in *Settings*, then open a video and click _summarize_.

Any OpenAI-compatible LLM works (e.g. Ollama, llama.cpp, OpenRouter, Anthropic).
Ollama needs two environment variables, or it rejects the extension and truncates long transcripts:

```sh
OLLAMA_ORIGINS='chrome-extension://*' OLLAMA_CONTEXT_LENGTH=32768 ollama serve
```

With a thinking model, disable thinking in *Settings* to speed up the summarization (at the cost of quality).

## Command line

`flem` is a single binary that fetches the captions and runs Gemma 4 E2B on your machine (using mistral.rs).
Download it from the [releases](https://github.com/cmdoret/flemmote/releases) (Linux x86_64 and aarch64, macOS aarch64), or build it:

```sh
flem https://youtu.be/aircAruvnKk > note.md
nix develop --command just rust::run https://youtu.be/aircAruvnKk > note.md   # from source
```

`--model <repo>/<file.gguf>` runs another GGUF model, and `--help` lists every option.

> [!WARNING]
> The first run downloads the model (4 GB).
> On an 8-core CPU, the first build takes about 15 minutes, and a 20-minute video 2 to 4 minutes.

## Docs

- [Architecture](docs/architecture.md)
- [Plan](docs/plan.md)
- [Contributing](docs/contributing.md)
