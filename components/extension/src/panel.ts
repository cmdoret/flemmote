import init, { Video } from "./pkg/tldw_nugget.js";

interface Settings {
  baseURL: string;
  model: string;
  apiKey: string;
  format: "markdown" | "logseq";
  vault: string;
}
const DEFAULTS: Settings = { baseURL: "http://localhost:11434/v1", model: "", apiKey: "", format: "markdown", vault: "" };

// The parts of the YouTube page that grabCaptions reads.
interface Player extends HTMLElement {
  getPlayerResponse?(): PlayerResponse | undefined;
  loadModule?(name: string): void;
  unloadModule?(name: string): void;
  setOption?(module: string, option: string, value: unknown): void;
}
interface PlayerResponse {
  videoDetails?: { videoId: string; title: string; author: string; shortDescription?: string };
  microformat?: { playerMicroformatRenderer?: { publishDate?: string } };
  captions?: { playerCaptionsTracklistRenderer?: { captionTracks?: CaptionTrack[] } };
}
interface CaptionTrack {
  baseUrl: string;
  languageCode: string;
  kind?: string;
}
interface Json3 {
  events?: { tStartMs: number; segs?: { utf8: string }[] }[];
}

const $ = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;
const form = $<HTMLFormElement>("settings");
const out = $<HTMLTextAreaElement>("out");
/** Title of the video the current note is about; names the Obsidian file. */
let title = "";

function status(message: string) {
  $("status").textContent = message;
}

async function loadSettings() {
  return (await chrome.storage.local.get(DEFAULTS)) as Settings;
}

/** Runs in the YouTube page (MAIN world), so it must be self-contained. */
async function grabCaptions() {
  const player = document.querySelector<Player>("#movie_player");
  const pr = player?.getPlayerResponse?.();
  if (!player || !pr?.videoDetails) return { error: "Open a YouTube video page first." };
  const d = pr.videoDetails;
  const meta = {
    id: d.videoId,
    title: d.title,
    channel: d.author,
    published: (pr.microformat?.playerMicroformatRenderer?.publishDate ?? "").slice(0, 10),
    description: d.shortDescription ?? "",
  };

  // Prefer a manual track in the spoken language (= the auto-caption language), then auto captions.
  const tracks = pr.captions?.playerCaptionsTracklistRenderer?.captionTracks ?? [];
  const asr = tracks.find((t) => t.kind === "asr");
  const track = tracks.find((t) => t.kind !== "asr" && (!asr || t.languageCode === asr.languageCode)) ?? asr ?? tracks[0];
  if (!track) return { error: "This video has no captions (local transcription is planned for v2)." };

  const fetchJson3 = async (url: string): Promise<Json3 | null> => {
    try {
      const u = new URL(url, location.href);
      u.searchParams.set("fmt", "json3");
      const text = await (await fetch(u)).text();
      return text ? JSON.parse(text) : null;
    } catch {
      return null;
    }
  };
  // The last caption URL the player fetched for this video, with its PO token (pot). Our own
  // baseUrl fetch is in the timings too, without one: YouTube answers it with nothing.
  const playerUrl = () =>
    performance
      .getEntriesByType("resource")
      .map((e) => e.name)
      .filter((n) => n.includes("/api/timedtext") && n.includes(`v=${meta.id}`) && /[?&]pot=/.test(n))
      .at(-1);

  let data = await fetchJson3(track.baseUrl);
  if (!data) {
    // timedtext wants a PO token: reuse the player's URL, if captions are on already.
    let url = playerUrl();
    if (!url) {
      // Reload captions, so that the player fetches them. Clear the timings first: once full, they record nothing.
      performance.clearResourceTimings();
      player.unloadModule?.("captions");
      player.loadModule?.("captions");
      player.setOption?.("captions", "track", { languageCode: track.languageCode });
      for (let i = 0; i < 20 && !url; i++) {
        await new Promise((r) => setTimeout(r, 250));
        url = playerUrl();
      }
    }
    if (!url) return { error: "The player did not load captions. Play the video for a second, then retry." };
    data = await fetchJson3(url);
  }
  if (!data) return { error: "YouTube returned no captions. Reload the page, then retry." };

  const cues = (data.events ?? []).flatMap(({ tStartMs, segs }) =>
    segs ? [{ start: tStartMs / 1000, text: segs.map((s) => s.utf8).join("") }] : [],
  );
  return { meta, cues };
}

async function summarize() {
  const settings = await loadSettings();
  if (!settings.model) throw new Error("Set a model in Settings first.");
  const [tab] = await chrome.tabs.query({ active: true, currentWindow: true });
  if (tab?.id === undefined) throw new Error("No active tab.");

  status("Reading captions…");
  const [{ result }] = await chrome.scripting.executeScript({ target: { tabId: tab.id }, world: "MAIN", func: grabCaptions });
  if (!result || "error" in result) throw new Error(result?.error ?? "Could not read the page.");
  const video = new Video(JSON.stringify(result));

  const body = video.request(settings.model);
  status(`Asking ${settings.model} (~${Math.round(body.length / 4)} tokens)…`);
  const res = await fetch(`${settings.baseURL.replace(/\/$/, "")}/chat/completions`, {
    method: "POST",
    headers: { "Content-Type": "application/json", ...(settings.apiKey ? { Authorization: `Bearer ${settings.apiKey}` } : {}) },
    body,
  });
  if (!res.ok) throw new Error(`LLM error ${res.status}: ${await res.text()}`);
  out.value = video.render(await res.text(), settings.format);
  title = result.meta.title;
  status("Done.");
}

/** Obsidian's `new` URI reads the note from the clipboard, so its length is unlimited. */
async function openInObsidian() {
  const { vault } = await loadSettings();
  await navigator.clipboard.writeText(out.value);
  const name = encodeURIComponent(title.replace(/[\\/:*?"<>|#^[\]]/g, "").trim() || "YouTube note");
  const vaultParam = vault ? `&vault=${encodeURIComponent(vault)}` : "";
  await chrome.tabs.update({ url: `obsidian://new?name=${name}${vaultParam}&clipboard` });
}

async function saveSettings() {
  const settings = Object.fromEntries(new FormData(form)) as unknown as Settings;
  // Ask for the LLM origin first, while the click still counts as a user gesture.
  const origin = `${new URL(settings.baseURL).origin}/*`;
  if (!(await chrome.permissions.request({ origins: [origin] }))) throw new Error(`Access to ${origin} was denied.`);
  await chrome.storage.local.set(settings);
  status("Saved.");
}

await init();
for (const [name, value] of Object.entries(await loadSettings())) {
  (form.elements.namedItem(name) as HTMLInputElement | HTMLSelectElement).value = value;
}

const report = (e: unknown) => status(e instanceof Error ? e.message : String(e));
$("go").onclick = () => summarize().catch(report);
$("copy").onclick = () => navigator.clipboard.writeText(out.value).then(() => status("Copied."), report);
$("obsidian").onclick = () => openInObsidian().catch(report);
form.onsubmit = (e) => {
  e.preventDefault();
  saveSettings().catch(report);
};
