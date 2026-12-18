# Architecture

```mermaid
sequenceDiagram
    actor U as User
    participant P as Side panel (panel.ts)
    participant Y as YouTube tab (MAIN world)
    participant W as WASM core (Video)
    participant L as LLM (OpenAI-compatible)

    U->>P: Summarize
    P->>Y: executeScript(grabCaptions)
    Y-->>P: {meta, events} from json3 captions
    P->>W: new Video(page)
    P->>W: video.request(model)
    W-->>P: chat-completions body + JSON schema
    P->>L: POST {baseURL}/chat/completions
    L-->>P: response body
    P->>W: video.render(response, format)
    W-->>P: note with snapped timestamps
    U->>P: Copy / Open in Obsidian
    P-->>U: clipboard / obsidian://new?…&clipboard
```

## Files

| File | Role |
|---|---|
| `components/core/src/lib.rs` | `Video`, the whole API. It parses the page data once, then builds the prompt and renders the reply. Its JS methods wrap the native ones. |
| `components/core/src/transcript.rs` | Reads json3 caption events, merges them into ~20 s segments and snaps timestamps onto them. |
| `components/core/src/llm.rs` | Chat-completions protocol: system prompt, JSON schema, response parsing. |
| `components/core/src/note.rs` | Markdown and Logseq renderers. |
| `components/extension/src/panel.ts` | I/O only: caption grab, LLM fetch, UI, settings (`chrome.storage.local`). |
| `components/extension/src/background.js` | One line: open the side panel when the toolbar icon is clicked. |
| `components/extension/src/manifest.json` | MV3. Host permission for youtube.com. LLM origin is requested at save time. CSP allows `wasm-unsafe-eval`. |
| `components/cli/src/main.rs` | The `tldw-nugget <video>` CLI: the same steps, with the note on stdout. |
| `components/cli/src/youtube.rs` | Metadata and json3 captions from YouTube's player API. |
| `components/cli/src/model.rs` | Gemma 4 E2B, run in-process by mistral.rs, with the reply constrained by the JSON schema. |

## Key choices

- **Timestamps can't be hallucinated.**
  - The transcript goes to the model as `[t=SECONDS] text`.
  - The reply is constrained by a JSON schema: `{summary, points:[{t,text}], tags}`.
  - Each `t` is snapped to the start of its segment. Out-of-range points are dropped.
- **Two renderers:**
  - `markdown` uses `youtu.be/ID?t=S` deep links, for Obsidian and any other markdown app.
  - `logseq` uses `{{youtube-timestamp S}}`, Logseq's native seek.
- **Logic in the Rust core, I/O at the edges.** Every parse and format step is a tested Rust function; failures reach the panel as JS `Error`s with a readable message.
- **LLMs:**
  - The extension calls any OpenAI-compatible `/chat/completions`: Ollama, LM Studio, OpenAI, OpenRouter, and the compat endpoints of Gemini and Anthropic.
  - The CLI needs no server: mistral.rs runs a GGUF model in-process, downloaded from Hugging Face on first use.
- **Single pass:** a 1 h video is about 15k tokens, so there is no map-reduce.
- **The extension reads captions from the page:**
  - The script reads the player response and fetches the caption track as `json3`.
  - If that comes back empty (PO token required), it reuses the `timedtext` URL the player fetched, which carries the token. If captions are off, it reloads the player's captions module first, so the player fetches one.
- **The CLI asks YouTube's player API as the iOS app does.** Its caption URLs need no PO token, unlike the web player's. Its client version must follow YouTube's: yt-dlp's `_base.py` has the current one.
- **No bundler.** `wasm-bindgen --target web` produces an ES module, and `tsc` emits `panel.js` next to it in `.output/extension/`, with the static files.
