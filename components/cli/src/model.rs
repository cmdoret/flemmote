//! The local model that writes the note, run in-process by mistral.rs.

use std::io::{IsTerminal, stderr};
use std::time::Instant;

use anyhow::{Result, bail};
use mistralrs::{Constraint, GgufModelBuilder, RequestBuilder, Response, TextMessageRole};
use tldw_nugget::Prompt;
use tracing::info;

/// Downloaded from Hugging Face on first use, then cached.
const MODEL_REPO: &str = "unsloth/gemma-4-E2B-it-GGUF";
const MODEL_FILE: &str = "gemma-4-E2B-it-Q4_K_M.gguf";
/// mistral.rs loads Gemma 4 only with its image and audio encoder, even for text.
const PROJECTOR_FILE: &str = "mmproj-F16.gguf";

/// The model's reply to `prompt`: its message content.
pub(crate) async fn complete(prompt: Prompt) -> Result<String> {
    info!("Loading model: {MODEL_REPO}/{MODEL_FILE}");
    let builder =
        GgufModelBuilder::new(MODEL_REPO, vec![MODEL_FILE]).with_mmproj_files(vec![PROJECTOR_FILE]);
    let model = Box::pin(builder.build()).await?;

    // About 4 characters per token, as the extension estimates.
    info!("Summarizing: ~{} tokens in", prompt.user.len() / 4);
    let request = RequestBuilder::new()
        .set_constraint(Constraint::JsonSchema(prompt.schema))
        .set_sampler_temperature(0.0)
        .enable_thinking(false)
        .add_message(TextMessageRole::System, prompt.system)
        .add_message(TextMessageRole::User, prompt.user);
    let start = Instant::now();
    let mut stream = model.stream_chat_request(request).await?;

    let live = stderr().is_terminal();
    let (mut content, mut chunks, mut usage) = (String::new(), 0, None);
    while let Some(response) = stream.next().await {
        match response {
            Response::Chunk(chunk) => {
                chunks += 1;
                if live {
                    eprint!("\r  tokens out: {chunks}");
                }
                content.extend(chunk.choices.into_iter().filter_map(|c| c.delta.content));
                usage = chunk.usage.or(usage);
            }
            Response::ModelError(message, _) => bail!("the model failed: {message}"),
            Response::InternalError(error) | Response::ValidationError(error) => {
                bail!("the model failed: {error}");
            }
            _ => {}
        }
    }
    if live {
        eprintln!();
    }
    if let Some(usage) = usage {
        info!(
            "Summarized: {} tokens in, {} out, in {:.0?}",
            usage.prompt_tokens,
            usage.completion_tokens,
            start.elapsed()
        );
    }
    Ok(content)
}
