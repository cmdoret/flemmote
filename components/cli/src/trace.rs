//! LLM traces: one JSON line per run, in the chat format that fine-tuning tools read.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;

use anyhow::{Context, Result};
use serde_json::json;
use tldw_nugget::Prompt;

use crate::model::Completion;

/// Appends the exchange about `video` with `model` to the JSONL file at `path`.
pub(crate) fn append(
    path: &Path,
    video: &str,
    model: &str,
    prompt: &Prompt,
    completion: &Completion,
) -> Result<()> {
    let line = json!({
        "messages": [
            {"role": "system", "content": prompt.system},
            {"role": "user", "content": prompt.user},
            {"role": "assistant", "content": completion.content},
        ],
        "meta": {
            "video": video,
            "model": model,
            "finish": completion.finish,
            "tokens_in": completion.usage.as_ref().map(|u| u.prompt_tokens),
            "tokens_out": completion.usage.as_ref().map(|u| u.completion_tokens),
            "seconds": completion.elapsed.as_secs_f64(),
            "version": env!("CARGO_PKG_VERSION"),
        },
    });
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .with_context(|| format!("opening the trace file {}", path.display()))?;
    writeln!(file, "{line}").with_context(|| format!("writing to {}", path.display()))
}
