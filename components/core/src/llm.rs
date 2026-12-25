//! The OpenAI-compatible chat-completions exchange: the request for a note, and the model's reply.

use serde::Deserialize;
use serde_json::{Value, json};

use crate::transcript::Transcript;
use crate::{Error, Meta};

// Word limits and a before/after example steer length better than "be concise". The example is
// off-topic on purpose: models copy an example's content, not only its style.
const SYSTEM_PROMPT: &str = "You turn video transcripts into minimal notes for a personal knowledge base. \
Keep only information worth remembering: key claims, facts, numbers, definitions, recommendations and conclusions. \
Skip intros, sponsors, calls to subscribe, anecdotes, filler and repetition. \
Each transcript line starts with [t=SECONDS]. Every point must use the t of the line where its information is stated.\n\
Write tersely, like a cheat sheet:\n\
- summary: one sentence of at most 20 words.\n\
- points: 3 to 12, depending on how much is worth remembering. One fact each, at most 12 words. \
Keep names and numbers. Drop adjectives, examples, comparisons and explanations, unless they are the fact. \
For example, not \"The new battery lasts about 20 hours, which means you can work a whole day without charging it.\" \
but \"Battery lasts about 20 hours.\"\n\
- tags: up to 5 lowercase topics.\n\
Answer with JSON only.";

/// Characters of the video description sent as context.
const DESCRIPTION_CHARS: usize = 500;

/// The note as the model wrote it, before its timestamps are checked.
#[derive(Debug, Deserialize)]
pub(crate) struct Reply {
    pub(crate) summary: String,
    pub(crate) points: Vec<Point>,
    #[serde(default)]
    pub(crate) tags: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Point {
    /// Seconds. A float because some models answer `83.0` despite the integer schema.
    pub(crate) t: f64,
    pub(crate) text: String,
}

/// The chat asking a model for a note.
#[derive(Debug)]
pub struct Prompt {
    pub system: &'static str,
    pub user: String,
    /// The JSON schema the reply must follow.
    pub schema: Value,
}

impl Prompt {
    /// The system and user messages, in the chat-completions format.
    #[must_use]
    pub fn messages(&self) -> Vec<Value> {
        vec![
            json!({"role": "system", "content": self.system}),
            json!({"role": "user", "content": self.user}),
        ]
    }
}

pub(crate) fn prompt(meta: &Meta, transcript: &Transcript) -> Prompt {
    let description: String = meta.description.chars().take(DESCRIPTION_CHARS).collect();
    // Models write the fields in this order: after the points, a small one keeps to their language.
    let schema = json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["points", "summary", "tags"],
        "properties": {
            "points": {"type": "array", "items": {
                "type": "object",
                "additionalProperties": false,
                "required": ["t", "text"],
                "properties": {"t": {"type": "integer"}, "text": {"type": "string"}}
            }},
            "summary": {"type": "string"},
            "tags": {"type": "array", "items": {"type": "string"}}
        }
    });
    // The language comes last and explicitly: small models otherwise answer in that of the title.
    let user = format!(
        "Title: {}\nChannel: {}\nDescription: {description}\n\nTranscript:\n{transcript}\n\
        Write the summary, points and tags in the language with code \"{}\".",
        meta.title, meta.channel, meta.lang
    );
    Prompt {
        system: SYSTEM_PROMPT,
        user,
        schema,
    }
}

/// Chat-completions request body for `prompt`, with its schema as the response format.
pub(crate) fn request(prompt: &Prompt, model: &str, reasoning_effort: Option<&str>) -> String {
    let mut body = json!({
        "model": model,
        "messages": prompt.messages(),
        "response_format": {"type": "json_schema", "json_schema": {"name": "notes", "strict": true, "schema": prompt.schema}}
    });
    if let Some(effort) = reasoning_effort {
        body["reasoning_effort"] = effort.into();
    }
    body.to_string()
}

/// The message content of a chat-completions response body.
pub(crate) fn content(response: &str) -> Result<String, Error> {
    let envelope: Option<Value> = serde_json::from_str(response).ok();
    envelope
        .as_ref()
        .and_then(|v| v.pointer("/choices/0/message/content"))
        .and_then(Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| Error::Response(response.to_owned()))
}

/// Reads the [`Reply`] from the model's message `content`.
pub(crate) fn parse_reply(content: &str) -> Result<Reply, Error> {
    // Some models wrap the JSON in ``` fences or prose: keep the outermost object.
    let json = match (content.find('{'), content.rfind('}')) {
        (Some(open), Some(close)) if open < close => &content[open..=close],
        _ => content,
    };
    serde_json::from_str(json).map_err(|cause| Error::Note {
        content: content.to_owned(),
        cause,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_truncates_description_and_ends_with_language() {
        let meta = Meta {
            id: "ID".into(),
            title: "T".into(),
            channel: "C".into(),
            published: String::new(),
            description: "d".repeat(DESCRIPTION_CHARS + 1),
            lang: "de".into(),
        };
        let body: Value = serde_json::from_str(&request(
            &prompt(&meta, &Transcript::from_cues(vec![])),
            "m",
            None,
        ))
        .unwrap();
        assert_eq!(body["model"], "m");
        assert!(body.get("reasoning_effort").is_none());
        let user = body["messages"][1]["content"].as_str().unwrap();
        assert!(
            user.contains(&format!("Description: {}\n", "d".repeat(DESCRIPTION_CHARS))),
            "{user}"
        );
        assert!(user.ends_with(r#"language with code "de"."#), "{user}");
    }

    #[test]
    fn parses_fenced_reply_with_float_timestamps() {
        let reply = parse_reply(
            "```json\n{\"summary\":\"S\",\"points\":[{\"t\":83.0,\"text\":\"p\"}]}\n```",
        )
        .unwrap();
        assert_eq!(
            (reply.summary.as_str(), reply.points[0].t, reply.tags.len()),
            ("S", 83.0, 0)
        );
    }

    #[test]
    fn rejects_bad_replies_without_panicking() {
        assert!(matches!(
            content(r#"{"error": {"message": "quota"}}"#),
            Err(Error::Response(_))
        ));
        assert!(matches!(content("<html>"), Err(Error::Response(_))));
        for content in ["} sorry, no JSON {", "no JSON", r#"{"summary": "S"}"#] {
            assert!(
                matches!(parse_reply(content), Err(Error::Note { .. })),
                "{content}"
            );
        }
    }
}
