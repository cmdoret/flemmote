//! The local model that writes the note, run in-process by mistral.rs.

use std::io::{IsTerminal, stderr};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use flemmote::Prompt;
use mistralrs::{Constraint, GgufModelBuilder, RequestBuilder, Response, TextMessageRole, Usage};
use tracing::info;

/// Downloaded from Hugging Face on first use, then cached.
pub(crate) const DEFAULT_MODEL: &str = "unsloth/gemma-4-E2B-it-GGUF/gemma-4-E2B-it-Q4_K_M.gguf";
/// mistral.rs loads Gemma 4 only with its image and audio encoder, even for text.
const DEFAULT_PROJECTOR: &str = "mmproj-F16.gguf";
/// A note takes 400 to 600 tokens: a model stuck repeating itself stops here.
const MAX_TOKENS_OUT: usize = 2048;

/// The repo or directory, the GGUF file, and the projector of `model`, given as `<repo>/<file>`.
fn locate<'a>(
    model: &'a str,
    projector: Option<&'a str>,
) -> Option<(&'a str, &'a str, Option<&'a str>)> {
    let (repo, file) = model.rsplit_once('/')?;
    let projector = projector.or((model == DEFAULT_MODEL).then_some(DEFAULT_PROJECTOR));
    Some((repo, file, projector))
}

/// A model's reply, and how it went.
pub(crate) struct Completion {
    pub(crate) content: String,
    /// Why the model stopped: `stop`, or `length` at the token cap.
    pub(crate) finish: Option<String>,
    pub(crate) usage: Option<Usage>,
    pub(crate) elapsed: Duration,
}

impl Completion {
    /// The reply, if the model finished it.
    pub(crate) fn into_content(self) -> Result<String> {
        if self.finish.as_deref() == Some("length") {
            bail!("the model wrote {MAX_TOKENS_OUT} tokens without finishing the note");
        }
        Ok(self.content)
    }
}

/// The reply of `model` (`<repo>/<file>`, with its `projector` file if any) to `prompt`.
pub(crate) async fn complete(
    prompt: &Prompt,
    model: &str,
    projector: Option<&str>,
) -> Result<Completion> {
    let (repo, file, projector) =
        locate(model, projector).context("the model must be given as <repo>/<file>")?;
    let device = if cfg!(feature = "cuda") { "GPU" } else { "CPU" };
    info!("Loading model on the {device}: {model}");
    // Limit 1 parallel request and disable paged attention to reduce memory usage.
    let mut builder = GgufModelBuilder::new(repo, vec![file])
        .with_max_num_seqs(1)
        .without_paged_attn();
    if let Some(projector) = projector {
        builder = builder.with_mmproj_files(vec![projector]);
    }
    let model = Box::pin(builder.build()).await?;

    // About 4 characters per token, as the extension estimates.
    info!("Summarizing: ~{} tokens in", prompt.user.len() / 4);
    let request = RequestBuilder::new()
        .set_constraint(Constraint::JsonSchema(prompt.schema.clone()))
        .set_sampler_temperature(0.0)
        .set_sampler_max_len(MAX_TOKENS_OUT)
        .enable_thinking(false)
        .add_message(TextMessageRole::System, prompt.system)
        .add_message(TextMessageRole::User, &prompt.user);
    let start = Instant::now();
    let mut stream = model.stream_chat_request(request).await?;

    let live = stderr().is_terminal();
    let (mut content, mut chunks, mut usage, mut finish) = (String::new(), 0, None, None);
    while let Some(response) = stream.next().await {
        match response {
            Response::Chunk(chunk) => {
                chunks += 1;
                if live {
                    eprint!("\r  tokens out: {chunks}");
                }
                for choice in chunk.choices {
                    content.extend(choice.delta.content);
                    finish = choice.finish_reason.or(finish);
                }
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
    let elapsed = start.elapsed();
    if let Some(usage) = &usage {
        info!(
            "Summarized: {} tokens in, {} out, in {elapsed:.0?}",
            usage.prompt_tokens, usage.completion_tokens
        );
    }
    Ok(Completion {
        content,
        finish,
        usage,
        elapsed,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_model_alone_gets_its_projector() {
        let (repo, file, projector) = locate(DEFAULT_MODEL, None).unwrap();
        assert_eq!(
            (repo, file, projector),
            (
                "unsloth/gemma-4-E2B-it-GGUF",
                "gemma-4-E2B-it-Q4_K_M.gguf",
                Some(DEFAULT_PROJECTOR)
            )
        );
        assert_eq!(
            locate("org/repo/m.gguf", None),
            Some(("org/repo", "m.gguf", None))
        );
        assert_eq!(
            locate("org/repo/m.gguf", Some("p.gguf")).unwrap().2,
            Some("p.gguf")
        );
        assert_eq!(locate("m.gguf", None), None);
    }
}
