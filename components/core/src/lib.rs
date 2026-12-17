//! tldw-nugget core: caption cues -> LLM request -> timestamped PKMS note (Obsidian markdown or Logseq).
//!
//! Pure logic compiled to WASM for the browser extension, which does the I/O.
//! [`Video`] is the whole JavaScript API.

#![forbid(unsafe_code)]

mod llm;
mod note;
mod transcript;

use serde::Deserialize;
use wasm_bindgen::prelude::*;

use crate::note::Format;
use crate::transcript::{Cue, Transcript};

/// Why a note could not be produced.
#[derive(Debug, thiserror::Error)]
enum Error {
    #[error("the captions hold no text")]
    NoCaptions,
    #[error("unknown note format {0:?}")]
    Format(String),
    #[error("unexpected LLM response: {0}")]
    Response(String),
    #[error("the model did not answer with a valid note ({cause}): {content}")]
    Note { content: String, cause: serde_json::Error },
}

/// Video metadata read from the watch page.
#[derive(Debug, Deserialize)]
struct Meta {
    id: String,
    title: String,
    channel: String,
    published: String,
    description: String,
}

/// A captioned video, parsed once per summary.
#[wasm_bindgen]
pub struct Video {
    meta: Meta,
    transcript: Transcript,
}

#[wasm_bindgen]
impl Video {
    /// Reads `{meta, events}`, the metadata and json3 caption events returned by the extension's caption grabber.
    ///
    /// # Errors
    ///
    /// Throws if `page_json` does not have that shape, or its captions hold no text.
    #[wasm_bindgen(constructor)]
    pub fn new(page_json: &str) -> Result<Video, JsError> {
        #[derive(Deserialize)]
        struct Page {
            meta: Meta,
            events: Vec<Cue>,
        }
        let Page { meta, events } = serde_json::from_str(page_json)?;
        let transcript = Transcript::from_cues(events);
        if transcript.is_empty() {
            return Err(Error::NoCaptions.into());
        }
        Ok(Self { meta, transcript })
    }

    /// The chat-completions request body asking `model` for a note, with `reasoning_effort` if given:
    /// `"none"` turns thinking off.
    #[must_use]
    #[expect(clippy::needless_pass_by_value, reason = "wasm-bindgen takes no Option<&str>")]
    pub fn request(&self, model: &str, reasoning_effort: Option<String>) -> String {
        llm::request(&self.meta, &self.transcript, model, reasoning_effort.as_deref())
    }

    /// Renders a chat-completions `response` body as a note in `format` (`"markdown"` or `"logseq"`).
    ///
    /// # Errors
    ///
    /// Throws on an unknown format, or a response that holds no valid note.
    pub fn render(&self, response: &str, format: &str) -> Result<String, JsError> {
        let format: Format = format.parse()?;
        let reply = llm::parse_reply(response)?;
        Ok(note::render(&self.meta, &self.transcript, &reply, format))
    }
}

/// `s` with each whitespace run, newlines included, collapsed to one space.
fn one_line(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summarizes_page_end_to_end() {
        let page = r#"{
            "meta": {"id": "ID", "title": "T", "channel": "C", "published": "2024-01-02", "description": ""},
            "events": [
                {"tStartMs": 0, "segs": [{"utf8": "hel"}, {"utf8": "lo"}]},
                {"tStartMs": 1000},
                {"tStartMs": 30500, "segs": [{"utf8": "world"}]}
            ]
        }"#;
        let video = Video::new(page).unwrap();
        assert!(video.request("m", None).contains(r"[t=0] hello\n[t=30] world\n"));
        assert!(video.request("m", Some("none".into())).contains(r#""reasoning_effort":"none""#));

        let content = r#"{"summary": "S", "points": [{"t": 31, "text": "P"}], "tags": []}"#;
        let response = serde_json::json!({"choices": [{"message": {"content": content}}]}).to_string();
        let note = video.render(&response, "markdown").unwrap();
        assert!(note.ends_with("> S\n\n- [00:30](https://youtu.be/ID?t=30) P\n"), "{note}");
    }
}
