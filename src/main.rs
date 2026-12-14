//! SigmaOS-apturl — handle `apt:`/`apt+http(s):` package URLs.
//!
//! `apturl [--yes] [--dry-run] <url>` parses the URL into an
//! `AptUrlRequest`, prints the resolved `apt-get` command, and —
//! only with `--yes` (or `?auto-confirm=yes` plus `--yes`) — executes
//! it via the system `apt-get`. Without `--yes` this is a dry run.

use std::process::{exit, Command};

use sigmaos_apturl::AptUrlRequest;

const USAGE: &str = "usage: apturl [--yes] [--dry-run] <apt-url>\n\
         \n\
         Parses an apt:/apt+http(s): URL and prints the apt-get\n\
         command it resolves to. Pass --yes to execute it.";

fn usage() -> ! {
    eprintln!("{USAGE}");
    std::process::exit(2);
}

fn help() -> ! {
    println!("{USAGE}");
    std::process::exit(0);
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        help();
    }
    let mut yes = false;
    let mut dry_run = false;
    let mut url: Option<String> = None;
    for a in &args {
        match a.as_str() {
            "--yes" | "-y" => yes = true,
            "--dry-run" | "-n" => dry_run = true,
            _ if a.starts_with('-') => {
                eprintln!("apturl: unknown option: {a}");
                usage();
            }
            _ => {
                if url.is_some() {
                    usage();
                }
                url = Some(a.clone());
            }
        }
    }
    let url = match url {
        Some(u) => u,
        None => usage(),
    };

    let request = match AptUrlRequest::parse(&url) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("apturl: {e}");
            exit(1);
        }
    };
    let cmd = request.to_apt_command();
    println!("{}", cmd.join(" "));

    let execute = yes && !dry_run;
    if !execute {
        eprintln!("(dry run — pass --yes to execute)");
        return;
    }
    let status = Command::new("apt-get")
        .args(&cmd[1..])
        .status()
        .unwrap_or_else(|e| {
            eprintln!("apturl: cannot execute apt-get: {e}");
            exit(127);
        });
    exit(status.code().unwrap_or(1));
}
