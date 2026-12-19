# Architecture

The Rust core turns captions into a prompt, and the model's reply into a note. The extension and the CLI fetch the captions and run the model.

```mermaid
flowchart LR
    E["Extension<br/>captions from the YouTube page"] -->|Video::parse| V
    C["CLI<br/>captions from YouTube's player API"] -->|Video::from_json3| V
    V["Video<br/>captions into ~20 s segments"] --> P["Video::prompt<br/>[t=S] transcript, JSON schema"]
    P --> L["LLM<br/>extension: any OpenAI-compatible server<br/>CLI: in-process, mistral.rs"]
    L --> N["Video::note<br/>timestamps snapped to segments"]
```

## Files

| File | Role |
|---|---|
| `components/core/src/lib.rs` | `Video`, `prompt` and `note` wrapped by its JS methods. |
| `components/core/src/transcript.rs` | Caption events into ~20 s segments, and timestamp snapping. |
| `components/core/src/llm.rs` | System prompt, JSON schema, chat-completions request and reply. |
| `components/core/src/note.rs` | Markdown, Logseq and JSON renderers. The panel shows the JSON. |
| `components/extension/src/panel.ts` | Caption grab, LLM call, UI and settings. |
| `components/cli/src/youtube.rs` | Captions and metadata from YouTube's player API. |
| `components/cli/src/model.rs` | The local model, run by mistral.rs. |
| `components/cli/src/trace.rs` | `--trace`: the prompt and the reply, appended to a JSONL file. |

## Key choices

- **Timestamps can't be hallucinated.** The transcript goes to the model as `[t=SECONDS] text`, the reply follows a JSON schema (`{summary, points:[{t,text}], tags}`), and each `t` is snapped to the start of its segment. Out-of-range points are dropped.
- **Single pass:** a 1 h video is about 15k tokens, so there is no map-reduce.
- **The extension reads captions from the page.** It fetches the player's caption track as `json3`. If that comes back empty (PO token required), it reuses the `timedtext` URL the player fetched, after reloading the captions module if captions are off.
- **The caption track is picked twice, the same way:** in `panel.ts`, which runs in YouTube's page without the WASM core, and in `youtube.rs`. Change both together.
- **Permissions:** the extension asks for youtube.com up front, and for the LLM's origin when its settings are saved.
- **No bundler.** `wasm-bindgen --target web` emits an ES module, and `tsc` writes `panel.js` next to it in `.output/extension/`.
