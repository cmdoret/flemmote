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

/// A manual track in the spoken language (that of the auto captions), else the auto captions.
fn choose(tracks: &[Track]) -> Option<&Track> {
    let asr = tracks.iter().find(|t| t.kind.as_deref() == Some("asr"));
    tracks
        .iter()
        .find(|t| {
            t.kind.as_deref() != Some("asr")
                && asr.is_none_or(|asr| t.language_code == asr.language_code)
        })
        .or(asr)
}

/// Video `id`, with its metadata and captions.
pub(crate) async fn video(id: &str) -> Result<Video> {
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
    let track = choose(
        &response
            .captions
            .player_captions_tracklist_renderer
            .caption_tracks,
    )
    .context("this video has no captions")?;
    let length: u32 = details.length_seconds.parse().unwrap_or_default();
    let captions = if track.kind.as_deref() == Some("asr") {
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

    #[test]
    fn prefers_manual_captions_in_spoken_language() {
        let track = |url: &str, lang: &str, kind: Option<&str>| Track {
            base_url: url.into(),
            language_code: lang.into(),
            kind: kind.map(Into::into),
        };
        let tracks = [
            track("ar", "ar", None),
            track("en", "en", None),
            track("asr", "en", Some("asr")),
        ];
        let chosen = |tracks: &[Track]| choose(tracks).map(|t| t.base_url.clone());
        assert_eq!(chosen(&tracks).as_deref(), Some("en"));
        assert_eq!(chosen(&tracks[2..]).as_deref(), Some("asr"));
        assert_eq!(chosen(&tracks[..2]).as_deref(), Some("ar"));
        assert_eq!(chosen(&[]), None);
    }

    #[test]
    fn replaces_caption_format_with_json3() {
        let url = json3_url("https://www.youtube.com/api/timedtext?v=ID&fmt=srv3&lang=en").unwrap();
        assert_eq!(url.query(), Some("v=ID&lang=en&fmt=json3"));
    }
}
