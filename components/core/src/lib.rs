//! flemmote core: caption cues -> LLM request -> timestamped PKMS note (Obsidian markdown or Logseq).
//!
//! Pure logic, compiled to WASM for the browser extension and linked natively into the CLI; both do the I/O.
//! [`Video`] is the whole API.

#![forbid(unsafe_code)]

mod llm;
mod note;
mod transcript;

use serde::Deserialize;
use wasm_bindgen::prelude::*;

pub use crate::llm::Prompt;
pub use crate::note::{Format, clock};
use crate::transcript::{Cue, Transcript};

/// Why a note could not be produced.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("unexpected page data: {0}")]
    Page(serde_json::Error),
    #[error("the captions hold no text")]
    NoCaptions,
    #[error("unknown note format {0:?}")]
    Format(String),
    #[error("unexpected LLM response: {0}")]
    Response(String),
    #[error("the model did not answer with a valid note ({cause}): {content}")]
    Note {
        content: String,
        cause: serde_json::Error,
    },
}

/// Video metadata, as YouTube gives it.
#[derive(Debug, Deserialize)]
pub struct Meta {
    pub id: String,
    pub title: String,
    pub channel: String,
    /// `YYYY-MM-DD`, or empty if unknown.
    pub published: String,
    pub description: String,
    /// Language code of the captions, like `fr` or `pt-BR`: the note is written in it.
    pub lang: String,
}

/// A captioned video, parsed once per summary.
#[wasm_bindgen]
#[derive(Debug)]
pub struct Video {
    meta: Meta,
    transcript: Transcript,
}

impl Video {
    /// Reads `{meta, events}`: the video metadata and its json3 caption events.
    ///
    /// # Errors
    ///
    /// If `page_json` does not have that shape, or its captions hold no text.
    pub fn parse(page_json: &str) -> Result<Self, Error> {
        #[derive(Deserialize)]
        struct Page {
            meta: Meta,
            events: Vec<Cue>,
        }
        let Page { meta, events } = serde_json::from_str(page_json).map_err(Error::Page)?;
        Self::from_cues(meta, events)
    }

    /// Reads the captions of the video `meta` describes from a json3 caption body.
    ///
    /// # Errors
    ///
    /// If `json3` is not a json3 caption body, or its captions hold no text.
    pub fn from_json3(meta: Meta, json3: &str) -> Result<Self, Error> {
        #[derive(Deserialize)]
        struct Json3 {
            #[serde(default)]
            events: Vec<Cue>,
        }
        let Json3 { events } = serde_json::from_str(json3).map_err(Error::Page)?;
        Self::from_cues(meta, events)
    }

    fn from_cues(meta: Meta, cues: Vec<Cue>) -> Result<Self, Error> {
        let transcript = Transcript::from_cues(cues);
        if transcript.is_empty() {
            return Err(Error::NoCaptions);
        }
        Ok(Self { meta, transcript })
    }

    /// The chat asking a model for a note on this video.
    #[must_use]
    pub fn prompt(&self) -> Prompt {
        llm::prompt(&self.meta, &self.transcript)
    }

    /// Renders the model's reply, its message `content`, as a note in `format`.
    ///
    /// # Errors
    ///
    /// If the reply holds no valid note.
    pub fn note(&self, content: &str, format: Format) -> Result<String, Error> {
        let reply = llm::parse_reply(content)?;
        Ok(note::render(&self.meta, &self.transcript, &reply, format))
    }
}

/// The JavaScript API: errors become thrown `Error`s.
#[wasm_bindgen]
impl Video {
    /// [`Video::parse`], as `new Video(pageJson)`.
    ///
    /// # Errors
    ///
    /// Throws if [`Video::parse`] fails.
    #[wasm_bindgen(constructor)]
    pub fn new(page_json: &str) -> Result<Video, JsError> {
        Ok(Self::parse(page_json)?)
    }

    /// The chat-completions request body asking `model` for a note, with `reasoning_effort` if given:
    /// `"none"` turns thinking off.
    #[must_use]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "wasm-bindgen takes no Option<&str>"
    )]
    pub fn request(&self, model: &str, reasoning_effort: Option<String>) -> String {
        llm::request(&self.prompt(), model, reasoning_effort.as_deref())
    }

    /// [`Video::note`] from a chat-completions `response` body, in `format` (`"markdown"`, `"logseq"` or `"json"`).
    ///
    /// # Errors
    ///
    /// Throws on an unknown format, a response without a message, or if [`Video::note`] fails.
    pub fn render(&self, response: &str, format: &str) -> Result<String, JsError> {
        Ok(self.note(&llm::content(response)?, format.parse()?)?)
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
            "meta": {"id": "ID", "title": "T", "channel": "C", "published": "2024-01-02", "description": "", "lang": "en"},
            "events": [
                {"tStartMs": 0, "segs": [{"utf8": "hel"}, {"utf8": "lo"}]},
                {"tStartMs": 1000},
                {"tStartMs": 30500, "segs": [{"utf8": "world"}]}
            ]
        }"#;
        let video = Video::new(page).unwrap();
        assert!(
            video
                .request("m", None)
                .contains(r"[t=0] hello\n[t=30] world\n")
        );
        assert!(
            video
                .request("m", Some("none".into()))
                .contains(r#""reasoning_effort":"none""#)
        );

        let content = r#"{"summary": "S", "points": [{"t": 31, "text": "P"}], "tags": []}"#;
        let response =
            serde_json::json!({"choices": [{"message": {"content": content}}]}).to_string();
        let note = video.render(&response, "markdown").unwrap();
        assert!(
            note.ends_with("> S\n\n- [0:30](https://youtu.be/ID?t=30) P\n"),
            "{note}"
        );
    }

    #[test]
    fn rejects_captions_without_text() {
        let page = r#"{"meta": {"id": "", "title": "", "channel": "", "published": "", "description": "", "lang": "en"},
            "events": [{"tStartMs": 0, "segs": [{"utf8": "\n"}]}]}"#;
        assert!(matches!(Video::parse(page), Err(Error::NoCaptions)));
    }
}
