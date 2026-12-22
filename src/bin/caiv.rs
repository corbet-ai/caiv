//! `caiv`: read the vendor declarations of a directory. Nothing is written.
//!
//! Exit status `0`, `1` when a declaration is invalid, `2` on a usage or file error.

use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::{Context, Result};
use caiv::{Vendor, load_vendors, load_vendors_strict};
use clap::{Args, Parser, Subcommand};
use serde::Serialize;

/// The vendor declarations of the cai family.
#[derive(Parser)]
#[command(name = "caiv", version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Args)]
struct Common {
    /// Directory with one `<vendor>.toml` per vendor
    #[arg(long, value_name = "DIR")]
    vendors: PathBuf,
    #[arg(long)]
    json: bool,
}

#[derive(Subcommand)]
enum Command {
    /// Validate every vendor declaration
    Check(Common),
    /// List the vendors with their access methods and models
    List(Common),
}

/// `check --json`. `errors` holds the first declaration that did not load.
#[derive(Serialize)]
struct Report {
    ok: bool,
    vendors: usize,
    errors: Vec<String>,
    /// Prices and limits nobody has dated: no error.
    notices: Vec<String>,
}

#[derive(Serialize)]
struct Named<'a> {
    name: &'a str,
    #[serde(flatten)]
    vendor: &'a Vendor,
}

fn check(args: &Common) -> Result<(String, ExitCode)> {
    let report = match load_vendors_strict(&args.vendors) {
        // A mistyped path to a directory that exists must not pass.
        Ok(vendors) if vendors.is_empty() => Report {
            ok: false,
            vendors: 0,
            errors: vec![format!("no vendor file in {}", args.vendors.display())],
            notices: Vec::new(),
        },
        Ok(vendors) => Report {
            ok: true,
            vendors: vendors.len(),
            errors: Vec::new(),
            notices: vendors
                .iter()
                .filter(|(_, v)| v.undated() > 0)
                .map(|(name, v)| {
                    format!(
                        "vendor {name}: {} price or limit facts without as_of and source",
                        v.undated()
                    )
                })
                .collect(),
        },
        Err(e) if is_file_error(&e) => return Err(e),
        Err(e) => Report {
            ok: false,
            vendors: 0,
            errors: vec![format!("{e:#}")],
            notices: Vec::new(),
        },
    };
    if !args.json {
        for notice in &report.notices {
            // Nothing is left to tell if stderr is gone.
            let _ = writeln!(std::io::stderr(), "notice: {notice}");
        }
    }
    let out = if args.json {
        serde_json::to_string(&report).context("encode report")?
    } else if report.ok {
        format!("ok: {} vendors", report.vendors)
    } else {
        report.errors.join("\n")
    };
    let code = if report.ok { 0 } else { 1 };
    Ok((out, ExitCode::from(code)))
}

fn list(args: &Common) -> Result<(String, ExitCode)> {
    let vendors = load_vendors(&args.vendors)?;
    let out = if args.json {
        let rows: Vec<Named> = vendors
            .iter()
            .map(|(name, vendor)| Named { name, vendor })
            .collect();
        serde_json::to_string(&rows).context("encode vendors")?
    } else {
        let lines: Vec<String> = vendors
            .iter()
            .map(|(name, v)| {
                let access: Vec<&str> = v.access.iter().map(|a| a.id.as_str()).collect();
                format!(
                    "{name}\taccess: {}\tmodels: {}",
                    access.join(","),
                    v.models.len()
                )
            })
            .collect();
        lines.join("\n")
    };
    Ok((out, ExitCode::SUCCESS))
}

fn is_file_error(e: &anyhow::Error) -> bool {
    e.chain().any(|c| c.is::<std::io::Error>())
}

fn main() -> ExitCode {
    // clap prints usage errors itself and exits 2.
    let result = match Cli::parse().command {
        Command::Check(args) => check(&args),
        Command::List(args) => list(&args),
    };
    match result {
        Ok((out, code)) => match writeln!(std::io::stdout(), "{out}") {
            Ok(()) => code,
            // A reader that stopped early, as `head` does, is no failure.
            Err(e) if e.kind() == std::io::ErrorKind::BrokenPipe => code,
            Err(e) => fail(&anyhow::Error::new(e).context("cannot write"), 2),
        },
        Err(e) => {
            let code = if is_file_error(&e) { 2 } else { 1 };
            fail(&e, code)
        }
    }
}

fn fail(e: &anyhow::Error, code: u8) -> ExitCode {
    // Nothing is left to tell if stderr is gone too.
    let _ = writeln!(std::io::stderr(), "caiv: {e:#}");
    ExitCode::from(code)
}
