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
| `components/core/src/lib.rs` | `Video`, the whole WASM API. It parses the page data once, then builds the request and renders the response. |
| `components/core/src/transcript.rs` | Reads json3 caption events, merges them into ~20 s segments and snaps timestamps onto them. |
| `components/core/src/llm.rs` | Chat-completions protocol: system prompt, JSON schema, response parsing. |
| `components/core/src/note.rs` | Markdown and Logseq renderers. |
| `components/extension/src/panel.ts` | I/O only: caption grab, LLM fetch, UI, settings (`chrome.storage.local`). |
| `components/extension/src/background.js` | One line: open the side panel when the toolbar icon is clicked. |
| `components/extension/src/manifest.json` | MV3. Host permission for youtube.com. LLM origin is requested at save time. CSP allows `wasm-unsafe-eval`. |

## Key choices

- **Timestamps can't be hallucinated.**
  - The transcript goes to the model as `[t=SECONDS] text`.
  - The reply is constrained by a JSON schema: `{summary, points:[{t,text}], tags}`.
  - Each `t` is snapped to the start of its segment. Out-of-range points are dropped.
- **Two renderers:**
  - `markdown` uses `youtu.be/ID?t=S` deep links, for Obsidian and any other markdown app.
  - `logseq` uses `{{youtube-timestamp S}}`, Logseq's native seek.
- **Logic in Rust, I/O in TypeScript.** Every parse and format step is a tested Rust function; failures reach the panel as JS `Error`s with a readable message.
- **One LLM client:** OpenAI-compatible `/chat/completions`. It covers Ollama, LM Studio, OpenAI, OpenRouter, and the compat endpoints of Gemini and Anthropic.
- **Single pass:** a 1 h video is about 15k tokens, so there is no map-reduce.
- **Captions come from the page:**
  - The script reads the player response and fetches the caption track as `json3`.
  - If that comes back empty (PO token required), it reuses the `timedtext` URL the player fetched, which carries the token. If captions are off, it reloads the player's captions module first, so the player fetches one.
- **No bundler.** `wasm-bindgen --target web` produces an ES module, and `tsc` emits `panel.js` next to it in `.output/extension/`, with the static files.
