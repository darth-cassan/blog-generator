use clap::Parser;
use anyhow::{Result, Context};
use std::fs;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "md2html")]
#[command(about = "Convert markdown files to HTML")]
struct Args {
    /// Input markdown file
    #[arg(short, long)]
    input: PathBuf,

    /// Output HTML file (defaults to input with .html extension)
    #[arg(short, long)]
    output: Option<PathBuf>,
}

fn main() -> Result<()> {
    let args = Args::parse();

    let output = args.output.unwrap_or_else(|| {
        let mut output = args.input.clone();
        output.set_extension("html");
        output
    });

    let markdown_content = fs::read_to_string(&args.input)
        .with_context(|| format!("Failed to read markdown file: {}", args.input.display()))?;

    let html_content = markdown::to_html(&markdown_content);

    fs::write(&output, html_content)
        .with_context(|| format!("Failed to write HTML file: {}", output.display()))?;

    println!("Successfully converted {} to {}", args.input.display(), output.display());

    Ok(())
}
