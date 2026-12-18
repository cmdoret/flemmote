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
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();
    let id = youtube::video_id(&args.video).context("not a YouTube video URL or ID")?;

    eprintln!("Reading captions…");
    let video = Video::parse(&youtube::page(&id).await?)?;
    let content = model::complete(video.prompt()).await?;
    print!("{}", video.note(&content, args.format)?);
    Ok(())
}
