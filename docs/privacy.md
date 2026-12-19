# Privacy

flemmote has no server, and collects nothing for its authors: no analytics, no telemetry.

- **Sent to your LLM:** when you click *Summarise this video*, the extension sends the video's title, channel, the start of its description and its captions to the endpoint set in *Settings*, with your API key if you set one. That endpoint's own privacy policy covers what it receives. The default, Ollama on `localhost`, keeps everything on your machine.
- **Stored in your browser:** the settings (endpoint, model, API key, note format, Obsidian vault), in the extension's local storage. They aren't synced.
- **Open in Obsidian** hands the note to Obsidian on your machine.

## Permissions

| Permission | Why |
| --- | --- |
| `https://www.youtube.com/*`, `scripting` | Read the captions of the video you're on, and seek it from the note's timestamps. |
| Your endpoint's origin | Call your LLM. Asked for when you save the settings, for that origin only. |
| `storage` | Keep the settings. |
| `sidePanel` | Show the panel in Chrome. Firefox uses its sidebar. |

Questions: [open an issue](https://github.com/cmdoret/flemmote/issues).
