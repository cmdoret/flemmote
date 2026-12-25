import init, { Video } from "./pkg/flemmote.js";

interface Settings {
  baseURL: string;
  model: string;
  /** A chat-completions `reasoning_effort`, or empty for the model's default. */
  reasoning: string;
  apiKey: string;
  format: "markdown" | "logseq";
  vault: string;
}
const DEFAULTS: Settings = {
  baseURL: "http://localhost:11434/v1",
  model: "",
  reasoning: "",
  apiKey: "",
  format: "markdown",
  vault: "",
};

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
  captions?: {
    playerCaptionsTracklistRenderer?: { captionTracks?: CaptionTrack[]; audioTracks?: { audioTrackId?: string }[] };
  };
}
interface CaptionTrack {
  baseUrl: string;
  languageCode: string;
  kind?: string;
}
interface Json3 {
  events?: unknown[];
}
/** `Video.render(response, "json")`. */
interface Note {
  summary: string;
  points: { t: number; clock: string; text: string }[];
}

const $ = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;
const form = $<HTMLFormElement>("settings");
const out = $<HTMLTextAreaElement>("out");
/** Title of the video the current note is about; names the Obsidian file. */
let title = "";

function status(message: string, error = false) {
  $("status").textContent = message;
  $("status").classList.toggle("error", error);
}

function loadSettings() {
  return chrome.storage.local.get<Settings>(DEFAULTS);
}

/** Runs in the YouTube page (MAIN world), so it must be self-contained. */
async function grabCaptions() {
  const player = document.querySelector<Player>("#movie_player");
  const response = player?.getPlayerResponse?.();
  if (!player || !response?.videoDetails) return { error: "Open a YouTube video first." };
  const details = response.videoDetails;
  const meta = {
    id: details.videoId,
    title: details.title,
    channel: details.author,
    published: (response.microformat?.playerMicroformatRenderer?.publishDate ?? "").slice(0, 10),
    description: details.shortDescription ?? "",
  };

  // Prefer a manual track in the spoken language, then auto captions. The original audio's ID ends in ".4":
  // dubbed videos have auto captions for each dub too. Single-audio videos have no ID.
  const { captionTracks: tracks = [], audioTracks = [] } = response.captions?.playerCaptionsTracklistRenderer ?? {};
  const isAuto = (t: CaptionTrack) => t.kind === "asr";
  const spoken =
    audioTracks.find((a) => a.audioTrackId?.endsWith(".4"))?.audioTrackId?.slice(0, -2) ??
    tracks.find(isAuto)?.languageCode;
  // The exact language first, then its regional variants: "fr" for "fr-FR".
  const primary = (lang?: string) => lang?.split("-")[0];
  const inSpoken = [
    ...tracks.filter((t) => t.languageCode === spoken),
    ...tracks.filter((t) => primary(t.languageCode) === primary(spoken)),
  ];
  const track = inSpoken.find((t) => !isAuto(t)) ?? inSpoken[0] ?? tracks[0];
  if (!track) return { error: "This video has no captions." };

  const fetchJson3 = async (url: string | URL): Promise<Json3 | null> => {
    try {
      const json3Url = new URL(url, location.href);
      json3Url.searchParams.set("fmt", "json3");
      const text = await (await fetch(json3Url)).text();
      return text ? JSON.parse(text) : null;
    } catch {
      return null;
    }
  };
  // The last URL the player fetched in this language, untranslated (tlang), with its PO token (pot).
  // Our own baseUrl fetch is in the timings too, without one: YouTube answers it with nothing.
  const playerUrl = () =>
    performance
      .getEntriesByType("resource")
      .map((entry) => new URL(entry.name))
      .filter(
        ({ pathname, searchParams: query }) =>
          pathname === "/api/timedtext" &&
          query.get("v") === meta.id &&
          query.get("lang") === track.languageCode &&
          query.has("pot") &&
          !query.has("tlang"),
      )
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

  return { meta: { ...meta, lang: track.languageCode }, events: data.events ?? [] };
}

async function summarize() {
  const settings = await loadSettings();
  if (!settings.model) throw new Error("Set a model in Settings first.");
  const [tab] = await chrome.tabs.query({ active: true, currentWindow: true });
  if (tab?.id === undefined || !tab.url?.startsWith("https://www.youtube.com/")) {
    throw new Error("Open a YouTube video first.");
  }

  status("Reading captions…");
  const [injection] = await chrome.scripting.executeScript({
    target: { tabId: tab.id },
    world: "MAIN",
    func: grabCaptions,
  });
  const result = injection?.result;
  if (!result || "error" in result) throw new Error(result?.error ?? "Could not read the page.");
  const video = new Video(JSON.stringify(result));

  const body = video.request(settings.model, settings.reasoning || undefined);
  status(`Asking ${settings.model} (~${Math.round(body.length / 4)} tokens)…`);
  const res = await fetch(`${settings.baseURL.replace(/\/$/, "")}/chat/completions`, {
    method: "POST",
    headers: {
      "Content-Type": "application/json",
      ...(settings.apiKey ? { Authorization: `Bearer ${settings.apiKey}` } : {}),
    },
    body,
  });
  if (!res.ok) throw new Error(`LLM error ${res.status}: ${await res.text()}`);
  const response = await res.text();
  out.value = video.render(response, settings.format);
  showNote(JSON.parse(video.render(response, "json")), tab.id);
  title = result.meta.title;
  status("Done.");
}

/** The summary, and a chip per point that seeks the video in `tabId`. */
function showNote({ summary, points }: Note, tabId: number) {
  $("summary").textContent = summary;
  $("points").replaceChildren(
    ...points.map(({ t, clock, text }) => {
      const chip = Object.assign(document.createElement("button"), {
        className: "chip",
        textContent: clock,
        ariaLabel: `Jump to ${clock}`,
        onclick: () =>
          chrome.scripting
            .executeScript({
              target: { tabId },
              func: (secs: number) => {
                const video = document.querySelector<HTMLVideoElement>("#movie_player video");
                if (video) video.currentTime = secs;
              },
              args: [t],
            })
            .catch(report),
      });
      const li = document.createElement("li");
      li.append(chip, text);
      return li;
    }),
  );
  $("note").hidden = false;
}

/** The note goes in the URI: Obsidian's `clipboard` option left it empty, as Obsidian can't always read
 * the clipboard from the background. */
async function openInObsidian() {
  const { vault } = await loadSettings();
  const name = encodeURIComponent(title.replace(/[\\/:*?"<>|#^[\]]/g, "").trim() || "YouTube note");
  const vaultParam = vault ? `&vault=${encodeURIComponent(vault)}` : "";
  await chrome.tabs.update({
    url: `obsidian://new?name=${name}${vaultParam}&content=${encodeURIComponent(out.value)}`,
  });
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
const saved = await loadSettings();
for (const [name, value] of Object.entries(saved)) {
  (form.elements.namedItem(name) as HTMLInputElement | HTMLSelectElement).value = value;
}
// First run: show where to set the model.
(form.parentElement as HTMLDetailsElement).open = !saved.model;

const report = (e: unknown) => status(e instanceof Error ? e.message : String(e), true);
const go = $<HTMLButtonElement>("go");
go.onclick = async () => {
  go.disabled = true; // one request at a time
  await summarize().catch(report);
  go.disabled = false;
};
$("copy").onclick = () => navigator.clipboard.writeText(out.value).then(() => status("Copied."), report);
$("obsidian").onclick = () => openInObsidian().catch(report);
form.onsubmit = (e) => {
  e.preventDefault();
  saveSettings().catch(report);
};
