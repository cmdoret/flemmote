![# flemmote](docs/assets/logo/flemmote-lockup-light.svg)

Turns a YouTube video into a short note for Obsidian or Logseq, listing key points with timestamps.

[![Available in the Chrome Web Store](https://img.shields.io/badge/Chrome_Web_Store-Install-4285F4?style=for-the-badge&logo=chromewebstore&logoColor=white)](https://chromewebstore.google.com/detail/flemmote/pbggbbkpekdcknoakaimideajbigmbeb)
[![Firefox Add-ons: coming soon](https://img.shields.io/badge/Firefox_Add--ons-Coming_soon-lightgrey?style=for-the-badge&logo=firefoxbrowser&logoColor=white)](https://addons.mozilla.org/en-US/firefox/addon/flemmote/)

<sub>**flem·mote** /flɛ.mɔt/ · *flemme* (French for "can't be bothered") + *note*</sub>

---

```mermaid
flowchart LR
    V[YouTube video] --> E[Browser extension] --> S["OpenAI-compatible endpoint"] --> N[Note]
    V --> C[flem command] --> M["Built-in local model"] --> N
```

[Browser extension](#browser-extension) | [flem command](#command-line)
--|--
![Browser Demo GIF](docs/assets/flemmote-demo.gif) | ![CLI Demo GIF](docs/assets/flem-cli-demo.gif)

👨‍🍳 Example output:

```markdown
---
title: "Kimchi Stew (Kimchi-jjigae: 김치찌개)"
channel: "Maangchi"
url: https://www.youtube.com/watch?v=rJgb92JWMCE
published: ""
tags: ["korean food","stew","kimchi"]
---

![](https://www.youtube.com/watch?v=rJgb92JWMCE)

> This video shows how to make Kimchi-jjigae, a popular, spicy Korean stew.

- [0:00](https://youtu.be/rJgb92JWMCE?t=0) Kimchi-jjigae is a popular Korean side dish.
- [0:43](https://youtu.be/rJgb92JWMCE?t=43) Use anchovy stock, chicken or beef broth if needed.
- [1:44](https://youtu.be/rJgb92JWMCE?t=104) Use three thin green onions for garnish.
- [3:16](https://youtu.be/rJgb92JWMCE?t=196) Use well-fermented, sour kimchi for best flavor.
- [5:03](https://youtu.be/rJgb92JWMCE?t=303) Use 1/4 cup kimchi juice.
- [5:25](https://youtu.be/rJgb92JWMCE?t=325) Use 1/2 cup pork belly or shoulder.
- [6:36](https://youtu.be/rJgb92JWMCE?t=396) Cook kimchi for 20 minutes.
- [6:56](https://youtu.be/rJgb92JWMCE?t=416) Add chili powder, salt, sugar, and sesame oil.
- [7:39](https://youtu.be/rJgb92JWMCE?t=459) Use dried seaweed and thinly sliced radish.
- [9:03](https://youtu.be/rJgb92JWMCE?t=543) Use half a block of tofu.
- [9:28](https://youtu.be/rJgb92JWMCE?t=568) Soak tofu in water for a few days.
- [10:13](https://youtu.be/rJgb92JWMCE?t=613) Add sautéed green onions.
- [10:56](https://youtu.be/rJgb92JWMCE?t=656) Recipe serves four people.
```

## Command line

`flem` is a single binary that fetches the captions and builds a timestamped summary fully locally on your machine.
It runs a small model (by default gemma4:e2b) using mistral.rs.

[Binary releases](https://github.com/cmdoret/flemmote/releases) available for Linux and macOS.

```sh
flem https://youtu.be/aircAruvnKk > note.md
nix develop --command just rust::run https://www.youtube.com/watch?v=dQw4w9WgXcQ > note.md   # from source
```

Specify `--model <repo>/<file.gguf>` to use a different model.

### GPU

To run the model on an NVIDIA GPU, build `flem` with CUDA. On NixOS, the `cuda` dev shell has the CUDA toolkit and the driver's path:

```sh
nix develop .#cuda --command cargo run --release -p flemmote-cli --features cuda -- https://youtu.be/aircAruvnKk > note.md
```

Its first build downloads the CUDA toolkit and compiles the GPU kernels for your card, so it takes longer.

> [!WARNING]
> The first run downloads the model (4 GB).
> On an 8-core CPU, the first build takes about 15 minutes, and a 20-minute video 2 to 4 minutes.


## Browser extension

Download `flemmote-extension.zip` from the [latest release](https://github.com/cmdoret/flemmote/releases/latest) and unzip it, or build it from source:

> [!NOTE]
> This repo uses [Nix](https://nixos.org/download) for the development environment.

```sh
git clone https://github.com/cmdoret/flemmote && cd flemmote
nix develop --command just build
```

- **Chrome:** open `chrome://extensions`, turn on *Developer mode*, click *Load unpacked*, and select the unzipped folder, or `.output/extension/` from source.
- **Firefox:** open `about:debugging#/runtime/this-firefox`, click *Load Temporary Add-on…*, and select its `manifest.json`. Firefox removes it when it restarts.

The toolbar icon opens the panel: set your LLM in *Settings*, then open a video and click *Summarise this video*.

Any OpenAI-compatible LLM works (e.g. Ollama, llama.cpp, OpenRouter, Anthropic).
Ollama needs two environment variables to work properly:

```sh
OLLAMA_ORIGINS='chrome-extension://*,moz-extension://*' OLLAMA_CONTEXT_LENGTH=32768 ollama serve
```


## Docs

[🏗️ Architecture](docs/architecture.md) | [ 👥 Contributing](docs/contributing.md) | [🔒 Privacy](docs/privacy.md)
--|--|--
