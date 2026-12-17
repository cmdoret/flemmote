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
Write in the language of the transcript. Answer with JSON only.";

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

/// Chat-completions request body, with a JSON schema constraining the reply to a [`Reply`].
/// Without `reasoning_effort`, the model thinks as much as it defaults to.
pub(crate) fn request(meta: &Meta, transcript: &Transcript, model: &str, reasoning_effort: Option<&str>) -> String {
    let description: String = meta.description.chars().take(DESCRIPTION_CHARS).collect();
    let schema = json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["summary", "points", "tags"],
        "properties": {
            "summary": {"type": "string"},
            "tags": {"type": "array", "items": {"type": "string"}},
            "points": {"type": "array", "items": {
                "type": "object",
                "additionalProperties": false,
                "required": ["t", "text"],
                "properties": {"t": {"type": "integer"}, "text": {"type": "string"}}
            }}
        }
    });
    let mut body = json!({
        "model": model,
        "temperature": 0,
        "messages": [
            {"role": "system", "content": SYSTEM_PROMPT},
            {"role": "user", "content": format!(
                "Title: {}\nChannel: {}\nDescription: {description}\n\nTranscript:\n{transcript}",
                meta.title, meta.channel
            )}
        ],
        "response_format": {"type": "json_schema", "json_schema": {"name": "notes", "strict": true, "schema": schema}}
    });
    if let Some(effort) = reasoning_effort {
        body["reasoning_effort"] = effort.into();
    }
    body.to_string()
}

/// Extracts the [`Reply`] from a chat-completions response body.
pub(crate) fn parse_reply(response: &str) -> Result<Reply, Error> {
    let envelope: Option<Value> = serde_json::from_str(response).ok();
    let content = envelope
        .as_ref()
        .and_then(|v| v.pointer("/choices/0/message/content"))
        .and_then(Value::as_str)
        .ok_or_else(|| Error::Response(response.to_owned()))?;

    // Some models wrap the JSON in ``` fences or prose: keep the outermost object.
    let json = match (content.find('{'), content.rfind('}')) {
        (Some(open), Some(close)) if open < close => &content[open..=close],
        _ => content,
    };
    serde_json::from_str(json).map_err(|cause| Error::Note { content: content.to_owned(), cause })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn response(content: &str) -> String {
        json!({"choices": [{"message": {"content": content}}]}).to_string()
    }

    #[test]
    fn request_carries_transcript_and_truncated_description() {
        let meta = Meta {
            id: "ID".into(),
            title: "T".into(),
            channel: "C".into(),
            published: String::new(),
            description: "d".repeat(DESCRIPTION_CHARS + 1),
        };
        let body: Value = serde_json::from_str(&request(&meta, &Transcript::from_cues(vec![]), "m", None)).unwrap();
        assert_eq!(body["model"], "m");
        assert!(body.get("reasoning_effort").is_none());
        let user = body["messages"][1]["content"].as_str().unwrap();
        assert!(user.contains(&format!("Description: {}\n", "d".repeat(DESCRIPTION_CHARS))), "{user}");
    }

    #[test]
    fn parses_fenced_reply_with_float_timestamps() {
        let reply =
            parse_reply(&response("```json\n{\"summary\":\"S\",\"points\":[{\"t\":83.0,\"text\":\"p\"}]}\n```"))
                .unwrap();
        assert_eq!((reply.summary.as_str(), reply.points[0].t, reply.tags.len()), ("S", 83.0, 0));
    }

    #[test]
    fn rejects_bad_replies_without_panicking() {
        assert!(matches!(parse_reply(r#"{"error": {"message": "quota"}}"#), Err(Error::Response(_))));
        assert!(matches!(parse_reply("<html>"), Err(Error::Response(_))));
        for content in ["} sorry, no JSON {", "no JSON", r#"{"summary": "S"}"#] {
            assert!(matches!(parse_reply(&response(content)), Err(Error::Note { .. })), "{content}");
        }
    }
}
