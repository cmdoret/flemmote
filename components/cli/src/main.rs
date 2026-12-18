//! `tldw-nugget <video>`: a short note with timestamps for a YouTube video, written by a local model.

#![forbid(unsafe_code)]

mod model;
mod youtube;

use anyhow::{Context, Result};
use clap::Parser;
use tldw_nugget::{Format, Video};
use tracing_subscriber::EnvFilter;

/// Writes a short note with timestamps for a YouTube video, using a local model.
#[derive(Parser)]
#[command(version)]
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
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();
    // Progress on stderr, the note alone on stdout. mistral.rs warns about the model assets it
    // discards, so only its errors show; RUST_LOG overrides the levels.
    let levels = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("tldw_nugget=info,error"));
    tracing_subscriber::fmt()
        .with_env_filter(levels)
        .with_writer(std::io::stderr)
        .without_time()
        .with_target(false)
        .init();

    let id = youtube::video_id(&args.video).context("not a YouTube video URL or ID")?;
    let video = Video::parse(&youtube::page(&id).await?)?;
    let content = model::complete(video.prompt(), &args.model, args.projector.as_deref()).await?;
    print!("{}", video.note(&content, args.format)?);
    Ok(())
}
