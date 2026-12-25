//! Captions and metadata from YouTube's player API, asked for as the iOS app does.

use std::time::Duration;

use anyhow::{Context, Result, bail};
use flemmote::{Meta, Video, clock};
use reqwest::{Client, Url};
use serde::Deserialize;
use serde_json::json;
use tracing::info;

const PLAYER_URL: &str = "https://www.youtube.com/youtubei/v1/player?prettyPrint=false";
// ponytail: the iOS client as yt-dlp sent it in 2026-12. When YouTube rejects it, copy the
// current values from yt-dlp's yt_dlp/extractor/youtube/_base.py.
const CLIENT_VERSION: &str = "21.26.4";
const USER_AGENT: &str =
    "com.google.ios.youtube/21.26.4 (iPhone16,2; U; CPU iOS 18_3_2 like Mac OS X;)";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PlayerResponse {
    playability_status: Playability,
    video_details: Option<Details>,
    #[serde(default)]
    captions: Captions,
}

#[derive(Deserialize)]
struct Playability {
    status: String,
    reason: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Details {
    video_id: String,
    title: String,
    author: String,
    #[serde(default)]
    short_description: String,
    /// Seconds, as a string.
    #[serde(default)]
    length_seconds: String,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Captions {
    #[serde(default)]
    player_captions_tracklist_renderer: Tracklist,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Tracklist {
    #[serde(default)]
    caption_tracks: Vec<Track>,
    #[serde(default)]
    audio_tracks: Vec<AudioTrack>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AudioTrack {
    /// Like `fr-FR.4`. Missing if the video has a single audio track.
    audio_track_id: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Track {
    base_url: String,
    language_code: String,
    kind: Option<String>,
}

/// The ID of the video `input` names: a watch, share, shorts or embed URL, or the bare ID.
pub(crate) fn video_id(input: &str) -> Option<String> {
    let Ok(url) = Url::parse(input) else {
        return is_id(input).then(|| input.to_owned());
    };
    let id = match url.host_str()? {
        "youtu.be" => url.path_segments()?.next()?.to_owned(),
        host if host == "youtube.com" || host.ends_with(".youtube.com") => {
            match url.path_segments()?.collect::<Vec<_>>().as_slice() {
                ["watch"] => url
                    .query_pairs()
                    .find(|(key, _)| key == "v")?
                    .1
                    .into_owned(),
                ["shorts" | "embed" | "live", id, ..] => (*id).to_owned(),
                _ => return None,
            }
        }
        _ => return None,
    };
    is_id(&id).then_some(id)
}

/// Video IDs are 11 characters of URL-safe base64.
fn is_id(s: &str) -> bool {
    s.len() == 11
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

impl Track {
    fn is_auto(&self) -> bool {
        self.kind.as_deref() == Some("asr")
    }
}

impl Tracklist {
    /// The track in `lang`. By default, the one in the spoken language, else the first.
    fn choose(&self, lang: Option<&str>) -> Result<&Track> {
        let first = self
            .caption_tracks
            .first()
            .context("this video has no captions")?;
        let Some(lang) = lang else {
            let spoken = self.spoken().and_then(|lang| self.in_language(lang));
            return Ok(spoken.unwrap_or(first));
        };
        self.in_language(lang).with_context(|| {
            let mut available: Vec<&str> = self
                .caption_tracks
                .iter()
                .map(|t| t.language_code.as_str())
                .collect();
            available.sort_unstable();
            available.dedup();
            format!("no captions in {lang:?}, only in: {}", available.join(", "))
        })
    }

    /// The language of the original audio, whose ID ends in `.4`, else that of the auto captions.
    /// Dubbed videos have auto captions for each dub too.
    fn spoken(&self) -> Option<&str> {
        self.audio_tracks
            .iter()
            .find_map(|audio| audio.audio_track_id.as_deref()?.strip_suffix(".4"))
            .or_else(|| {
                let auto = self.caption_tracks.iter().find(|t| t.is_auto())?;
                Some(&auto.language_code)
            })
    }

    /// The best track in `lang` or a regional variant of it: manual rather than auto captions,
    /// then the exact language.
    fn in_language(&self, lang: &str) -> Option<&Track> {
        self.caption_tracks
            .iter()
            .filter(|t| primary(&t.language_code) == primary(lang))
            .min_by_key(|t| (t.is_auto(), t.language_code != lang))
    }
}

/// The language of the code `lang`, without its region: `pt` for `pt-BR`.
fn primary(lang: &str) -> &str {
    lang.split_once('-').map_or(lang, |(primary, _)| primary)
}

/// Video `id`, with its metadata and its captions in `lang`, by default the spoken language.
pub(crate) async fn video(id: &str, lang: Option<&str>) -> Result<Video> {
    let client = Client::builder()
        .user_agent(USER_AGENT)
        .timeout(Duration::from_secs(30))
        .build()?;
    let request = json!({
        "context": {"client": {
            "clientName": "IOS",
            "clientVersion": CLIENT_VERSION,
            "deviceMake": "Apple",
            "deviceModel": "iPhone16,2",
            "osName": "iPhone",
            "osVersion": "18.3.2.22D82",
            "hl": "en",
        }},
        "videoId": id,
        "contentCheckOk": true,
        "racyCheckOk": true,
    });
    let response: PlayerResponse = client
        .post(PLAYER_URL)
        .header("X-Youtube-Client-Name", "5")
        .header("X-Youtube-Client-Version", CLIENT_VERSION)
        .json(&request)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await
        .context("reading YouTube's player response")?;

    let Playability { status, reason } = response.playability_status;
    if status != "OK" {
        bail!(
            "YouTube won't play this video: {}",
            reason.unwrap_or(status)
        );
    }
    let details = response
        .video_details
        .context("YouTube sent no video details")?;
    let tracks = response.captions.player_captions_tracklist_renderer;
    let track = tracks.choose(lang)?;
    let length: u32 = details.length_seconds.parse().unwrap_or_default();
    let captions = if track.is_auto() {
        "auto-captions"
    } else {
        "captions"
    };
    info!(
        "Reading captions: {:?} by {} ({}, {} {captions})",
        details.title,
        details.author,
        clock(length),
        track.language_code
    );

    let json3 = client
        .get(json3_url(&track.base_url)?)
        .send()
        .await?
        .error_for_status()?
        .text()
        .await?;
    let meta = Meta {
        id: details.video_id,
        title: details.title,
        channel: details.author,
        // The iOS player response carries no publish date.
        published: String::new(),
        description: details.short_description,
        lang: track.language_code.clone(),
    };
    Video::from_json3(meta, &json3).context("reading the captions")
}

/// The caption track at `base_url`, as json3.
fn json3_url(base_url: &str) -> Result<Url> {
    let mut url = Url::parse(base_url)?;
    let query: Vec<(String, String)> = url
        .query_pairs()
        .filter(|(key, _)| key != "fmt")
        .map(|(k, v)| (k.into(), v.into()))
        .collect();
    url.query_pairs_mut()
        .clear()
        .extend_pairs(query)
        .append_pair("fmt", "json3");
    Ok(url)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_video_id_in_urls() {
        for input in [
            "dQw4w9WgXcQ",
            "https://www.youtube.com/watch?v=dQw4w9WgXcQ&t=42",
            "https://youtu.be/dQw4w9WgXcQ?si=x",
            "https://m.youtube.com/shorts/dQw4w9WgXcQ",
            "https://www.youtube.com/embed/dQw4w9WgXcQ",
        ] {
            assert_eq!(video_id(input).as_deref(), Some("dQw4w9WgXcQ"), "{input}");
        }
        for input in [
            "https://example.com/watch?v=dQw4w9WgXcQ",
            "https://www.youtube.com/@channel",
            "too-short",
        ] {
            assert_eq!(video_id(input), None, "{input}");
        }
    }

    /// The caption track chosen among `captions`, named by language, `auto:` before auto captions.
    fn chosen(captions: &[&str], audio: &[&str], lang: Option<&str>) -> Option<String> {
        let caption_tracks = captions.iter().map(|name| Track {
            base_url: (*name).into(),
            language_code: name.trim_start_matches("auto:").into(),
            kind: name.starts_with("auto:").then(|| "asr".into()),
        });
        let audio_tracks = audio.iter().map(|id| AudioTrack {
            audio_track_id: Some((*id).into()),
        });
        let tracks = Tracklist {
            caption_tracks: caption_tracks.collect(),
            audio_tracks: audio_tracks.collect(),
        };
        tracks.choose(lang).ok().map(|t| t.base_url.clone())
    }

    #[test]
    fn defaults_to_spoken_language() {
        let dubbed = chosen(&["auto:en", "auto:fr"], &["en-US.10", "fr-FR.4"], None);
        assert_eq!(dubbed.as_deref(), Some("auto:fr"));
        for (captions, expected) in [
            (&["ar", "en", "auto:en"][..], Some("en")),
            (&["ar", "auto:en"], Some("auto:en")),
            (&["ar", "en"], Some("ar")),
            (&[], None),
        ] {
            assert_eq!(
                chosen(captions, &[], None).as_deref(),
                expected,
                "{captions:?}"
            );
        }
    }

    #[test]
    fn chooses_requested_language() {
        let captions = ["auto:fr-FR", "auto:pt-BR", "pt", "zh-CN", "zh-TW"];
        for (lang, expected) in [
            ("fr", Some("auto:fr-FR")),
            ("pt-BR", Some("pt")),
            ("zh-TW", Some("zh-TW")),
            ("de", None),
        ] {
            assert_eq!(
                chosen(&captions, &[], Some(lang)).as_deref(),
                expected,
                "{lang}"
            );
        }
    }

    #[test]
    fn replaces_caption_format_with_json3() {
        let url = json3_url("https://www.youtube.com/api/timedtext?v=ID&fmt=srv3&lang=en").unwrap();
        assert_eq!(url.query(), Some("v=ID&lang=en&fmt=json3"));
    }
}
