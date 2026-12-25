//! Rendering a reply as a PKMS note with clickable timestamps.

use std::fmt;
use std::str::FromStr;

use serde_json::{Value, json};

use crate::llm::Reply;
use crate::transcript::Transcript;
use crate::{Error, Meta, one_line};

/// The note's format.
#[derive(Clone, Copy, Debug)]
pub enum Format {
    /// YAML front matter and `youtu.be/ID?t=S` deep links, for Obsidian or any markdown app.
    Markdown,
    /// Logseq properties and `{{youtube-timestamp S}}` blocks, which seek the embedded video.
    Logseq,
    /// `{summary, points: [{t, clock, text}], tags}`, for the extension's panel.
    Json,
}

impl FromStr for Format {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Error> {
        match s {
            "markdown" => Ok(Self::Markdown),
            "logseq" => Ok(Self::Logseq),
            "json" => Ok(Self::Json),
            _ => Err(Error::Format(s.to_owned())),
        }
    }
}

/// Renders `reply` in `format`, keeping only points that fall inside the video, snapped and in order.
pub(crate) fn render(
    meta: &Meta,
    transcript: &Transcript,
    reply: &Reply,
    format: Format,
) -> String {
    let mut points: Vec<(u32, String)> = reply
        .points
        .iter()
        .filter_map(|p| Some((transcript.snap(p.t)?, one_line(&p.text))))
        .collect();
    points.sort_by_key(|&(t, _)| t);
    Note {
        meta,
        summary: one_line(&reply.summary),
        points,
        tags: &reply.tags,
        format,
    }
    .to_string()
}

/// A reply checked against the transcript.
struct Note<'a> {
    meta: &'a Meta,
    summary: String,
    /// `(seconds, text)`, sorted.
    points: Vec<(u32, String)>,
    tags: &'a [String],
    format: Format,
}

impl fmt::Display for Note<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            meta,
            summary,
            points,
            tags,
            format,
        } = self;
        let url = format!("https://www.youtube.com/watch?v={}", meta.id);
        match format {
            Format::Markdown => {
                write!(
                    f,
                    "---\ntitle: {}\nchannel: {}\nurl: {url}\npublished: {}\ntags: {}\n---\n\n![]({url})\n\n> {summary}\n\n",
                    yaml(&meta.title),
                    yaml(&meta.channel),
                    yaml(&meta.published),
                    Value::from(*tags),
                )?;
                for (t, text) in points {
                    writeln!(
                        f,
                        "- [{}](https://youtu.be/{}?t={t}) {text}",
                        clock(*t),
                        meta.id
                    )?;
                }
            }
            Format::Logseq => {
                write!(
                    f,
                    "type:: [[video]]\ntitle:: {}\nauthor:: [[{}]]\ndate-published:: {}\nlink:: {url}\ntags:: {}\n\n- {summary}\n- {{{{video {url}}}}}\n",
                    meta.title,
                    meta.channel,
                    meta.published,
                    tags.join(", "),
                )?;
                for (t, text) in points {
                    writeln!(f, "\t- {{{{youtube-timestamp {t}}}}} {text}")?;
                }
            }
            Format::Json => {
                let points: Vec<_> = points
                    .iter()
                    .map(|(t, text)| json!({"t": t, "clock": clock(*t), "text": text}))
                    .collect();
                write!(
                    f,
                    "{}",
                    json!({"summary": summary, "points": points, "tags": tags})
                )?;
            }
        }
        Ok(())
    }
}

/// A quoted YAML scalar: every JSON string is one.
fn yaml(s: &str) -> String {
    Value::from(s).to_string()
}

/// `M:SS`, or `H:MM:SS` from one hour on.
#[must_use]
pub fn clock(secs: u32) -> String {
    let (h, m, s) = (secs / 3600, secs / 60 % 60, secs % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render_fixture(format: &str) -> String {
        let meta = Meta {
            id: "abc123".into(),
            title: r#"A "quoted" title"#.into(),
            channel: "Chan".into(),
            published: "2024-01-02".into(),
            description: String::new(),
            lang: "en".into(),
        };
        let events = r#"[{"tStartMs": 0, "segs": [{"utf8": "a"}]}, {"tStartMs": 25000, "segs": [{"utf8": "d"}]},
            {"tStartMs": 83200, "segs": [{"utf8": "e"}]}, {"tStartMs": 3725000, "segs": [{"utf8": "f"}]}]"#;
        let transcript = Transcript::from_cues(serde_json::from_str(events).unwrap());
        let reply: Reply = serde_json::from_str(
            r#"{"summary": " S \n two", "tags": ["x", "y"], "points": [
                {"t": 3730, "text": "hour"}, {"t": 90, "text": "late"}, {"t": 30.0, "text": "mid\nline"},
                {"t": 9999, "text": "hallucinated"}, {"t": -1, "text": "negative"}]}"#,
        )
        .unwrap();
        render(&meta, &transcript, &reply, format.parse().unwrap())
    }

    #[test]
    fn renders_markdown_with_deep_links() {
        let expected = r#"---
title: "A \"quoted\" title"
channel: "Chan"
url: https://www.youtube.com/watch?v=abc123
published: "2024-01-02"
tags: ["x","y"]
---

![](https://www.youtube.com/watch?v=abc123)

> S two

- [0:25](https://youtu.be/abc123?t=25) mid line
- [1:23](https://youtu.be/abc123?t=83) late
- [1:02:05](https://youtu.be/abc123?t=3725) hour
"#;
        assert_eq!(render_fixture("markdown"), expected);
    }

    #[test]
    fn renders_logseq_with_seek_macros() {
        let expected = "type:: [[video]]\n\
            title:: A \"quoted\" title\n\
            author:: [[Chan]]\n\
            date-published:: 2024-01-02\n\
            link:: https://www.youtube.com/watch?v=abc123\n\
            tags:: x, y\n\
            \n\
            - S two\n\
            - {{video https://www.youtube.com/watch?v=abc123}}\n\
            \t- {{youtube-timestamp 25}} mid line\n\
            \t- {{youtube-timestamp 83}} late\n\
            \t- {{youtube-timestamp 3725}} hour\n";
        assert_eq!(render_fixture("logseq"), expected);
    }

    #[test]
    fn renders_json_for_the_panel() {
        let expected = json!({"summary": "S two", "tags": ["x", "y"], "points": [
            {"t": 25, "clock": "0:25", "text": "mid line"},
            {"t": 83, "clock": "1:23", "text": "late"},
            {"t": 3725, "clock": "1:02:05", "text": "hour"}]});
        let rendered: Value = serde_json::from_str(&render_fixture("json")).unwrap();
        assert_eq!(rendered, expected);
    }

    #[test]
    fn rejects_unknown_format() {
        assert!(matches!("notion".parse::<Format>(), Err(Error::Format(_))));
    }
}
