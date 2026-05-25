#![forbid(unsafe_code)]

use anyhow::{bail, Context, Result};
use clap::Parser;
use mathstat::compute_stats;
use std::io::{self, BufRead};

#[derive(Parser)]
#[command(name = "mathstat", about = "Compute mean/median/percentiles from numeric stdin lines")]
struct Cli {
    #[arg(long, help = "Emit JSON instead of human-readable output")]
    json: bool,
}

fn main() {
    if let Err(err) = run() {
        eprintln!("{err:#}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let cli = Cli::parse();
    let values = read_numeric_lines()?;
    let stats = compute_stats(&values)?;

    if cli.json {
        println!("{}", serde_json::to_string(&stats)?);
    } else {
        println!("mean={}", stats.mean);
        println!("median={}", stats.median);
        println!("p50={}", stats.p50);
        println!("p90={}", stats.p90);
        println!("p99={}", stats.p99);
    }

    Ok(())
}

fn read_numeric_lines() -> Result<Vec<f64>> {
    let stdin = io::stdin();
    let mut values = Vec::new();
    let mut saw_line = false;

    for (idx, line) in stdin.lock().lines().enumerate() {
        let line = line.with_context(|| format!("failed to read line {}", idx + 1))?;
        if line.trim().is_empty() {
            continue;
        }
        saw_line = true;
        let line_no = idx + 1;
        let value: f64 = line
            .trim()
            .parse()
            .with_context(|| format!("line {line_no}: not a number"))?;
        values.push(value);
    }

    if !saw_line {
        bail!("empty input: expected at least one numeric line on stdin");
    }

    Ok(values)
}
