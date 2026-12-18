//! `flemmote <video>`: a short note with timestamps for a YouTube video, written by a local model.

#![forbid(unsafe_code)]

mod model;
mod trace;
mod youtube;

use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::Parser;
use flemmote::{Format, Video};
use tracing_subscriber::EnvFilter;

/// Writes a short note with timestamps for a YouTube video, using a local model.
#[derive(Parser)]
#[command(name = "flemmote", version)]
struct Args {
    /// The video: its URL or ID.
    video: String,
    /// The note's format: markdown or logseq.
    #[arg(long, default_value = "markdown")]
    format: Format,
    /// The model: a GGUF file in a Hugging Face repo or a local directory, as <repo>/<file>.
    #[arg(long, default_value = model::DEFAULT_MODEL)]
    model: String,
    /// The model's image and audio encoder, a file next to it. The default model needs one.
    #[arg(long)]
    projector: Option<String>,
    /// Appends the prompt and the model's reply to this JSONL file, for troubleshooting or
    /// fine-tuning.
    #[arg(long, value_name = "FILE")]
    trace: Option<PathBuf>,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();
    // Progress on stderr, the note alone on stdout. mistral.rs warns about the model assets it
    // discards, so only its errors show; RUST_LOG overrides the levels.
    let levels =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("flemmote=info,error"));
    tracing_subscriber::fmt()
        .with_env_filter(levels)
        .with_writer(std::io::stderr)
        .without_time()
        .with_target(false)
        .init();

    let id = youtube::video_id(&args.video).context("not a YouTube video URL or ID")?;
    let video = Video::parse(&youtube::page(&id).await?)?;
    let prompt = video.prompt();
    let completion = model::complete(&prompt, &args.model, args.projector.as_deref()).await?;
    if let Some(path) = &args.trace {
        trace::append(path, &id, &args.model, &prompt, &completion)?;
    }
    print!("{}", video.note(&completion.into_content()?, args.format)?);
    Ok(())
}
