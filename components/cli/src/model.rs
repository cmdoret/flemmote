//! The local model that writes the note, run in-process by mistral.rs.

use anyhow::{Context, Result};
use mistralrs::{Constraint, GgufModelBuilder, RequestBuilder, TextMessageRole};
use tldw_nugget::Prompt;

/// Downloaded from Hugging Face on first use, then cached.
const MODEL_REPO: &str = "unsloth/gemma-4-E2B-it-GGUF";
const MODEL_FILE: &str = "gemma-4-E2B-it-Q4_K_M.gguf";
/// mistral.rs loads Gemma 4 only with its image and audio encoder, even for text.
const PROJECTOR_FILE: &str = "mmproj-F16.gguf";

/// The model's reply to `prompt`: its message content.
pub(crate) async fn complete(prompt: Prompt) -> Result<String> {
    eprintln!("Loading the model (a 4 GB download on first use)…");
    let builder =
        GgufModelBuilder::new(MODEL_REPO, vec![MODEL_FILE]).with_mmproj_files(vec![PROJECTOR_FILE]);
    let model = Box::pin(builder.build()).await?;
    eprintln!("Summarizing…");
    let request = RequestBuilder::new()
        .set_constraint(Constraint::JsonSchema(prompt.schema))
        .set_sampler_temperature(0.0)
        .enable_thinking(false)
        .add_message(TextMessageRole::System, prompt.system)
        .add_message(TextMessageRole::User, prompt.user);
    let response = model.send_chat_request(request).await?;
    response
        .choices
        .into_iter()
        .next()
        .and_then(|choice| choice.message.content)
        .context("the model sent no reply")
}
