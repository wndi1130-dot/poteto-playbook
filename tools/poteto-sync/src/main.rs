#![forbid(unsafe_code)]

use clap::{Parser, Subcommand};
use poteto_sync::import::run_import_for_handle;
use poteto_sync::model::normalize_handle;
use poteto_sync::storage::{
    load_state, load_tweets, validate_external_output_path, write_full_digest,
    write_latest_tips_md_for_handle,
};
use poteto_sync::sync::{
    run_hydrate_for_handle, run_sync_for_handle, Clock, HydrateOptions, ReqwestHttpClient,
    SyncOptions, SystemClock,
};
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Parser)]
#[command(
    name = "poteto-sync",
    version,
    about = "Zero-auth sync, hydration, and digest engine for Lauren Tan (@poteto) engineering corpus"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Check public feed (respecting TTL cache) and hydrate any newly published posts/articles.
    Sync {
        #[arg(long, default_value = "poteto")]
        handle: String,
        #[arg(long)]
        corpus: PathBuf,
        #[arg(long)]
        latest_md: Option<PathBuf>,
        #[arg(long, default_value_t = 6)]
        ttl_hours: u64,
        /// Suspect stale discovery when no posts were added and the newest is older than this.
        #[arg(long, default_value_t = 48)]
        stale_hours: u64,
        #[arg(long)]
        force: bool,
        #[arg(long, default_value_t = 30)]
        max_new: usize,
        #[arg(long, default_value_t = 300)]
        delay_ms: u64,
        #[arg(long)]
        json: bool,
    },
    /// Hydrate full untruncated posts, replies, threads, and X Articles from an ID/URL list file.
    Hydrate {
        #[arg(long, default_value = "poteto")]
        handle: String,
        #[arg(long)]
        ids_file: PathBuf,
        #[arg(long)]
        corpus: PathBuf,
        #[arg(long)]
        latest_md: Option<PathBuf>,
        #[arg(long, default_value_t = 220)]
        delay_ms: u64,
        #[arg(long)]
        limit: Option<usize>,
        #[arg(long, default_value_t = true)]
        chase_self_links: bool,
        #[arg(long)]
        json: bool,
    },
    /// Merge an external X search export offline, reporting rejected lines and duplicates.
    Import {
        #[arg(long, default_value = "poteto")]
        handle: String,
        #[arg(long)]
        jsonl: PathBuf,
        #[arg(long)]
        corpus: PathBuf,
        #[arg(long)]
        latest_md: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Generate Markdown digest and latest-tips summary from the local corpus.
    Digest {
        #[arg(long, default_value = "poteto")]
        handle: String,
        #[arg(long)]
        corpus: PathBuf,
        #[arg(long)]
        out: PathBuf,
        #[arg(long)]
        latest_md: Option<PathBuf>,
        #[arg(long, default_value_t = 3)]
        min_score: u32,
    },
    /// Show current sync state and corpus counts without network access.
    Status {
        #[arg(long)]
        corpus: PathBuf,
        #[arg(long)]
        json: bool,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let clock = SystemClock;

    let result = match cli.command {
        Commands::Sync {
            handle,
            corpus,
            latest_md,
            ttl_hours,
            stale_hours,
            force,
            max_new,
            delay_ms,
            json,
        } => match ReqwestHttpClient::new() {
            Ok(http) => run_sync_for_handle(
                &http,
                &clock,
                &SyncOptions {
                    corpus_dir: &corpus,
                    latest_md: latest_md.as_deref(),
                    ttl_hours,
                    stale_hours,
                    force,
                    max_new,
                    delay_ms,
                },
                &handle,
            )
            .map(|report| {
                if json {
                    if let Ok(s) = serde_json::to_string_pretty(&report) {
                        println!("{s}");
                    }
                } else {
                    println!("{}", report.message);
                }
            }),
            Err(e) => Err(e),
        },
        Commands::Hydrate {
            handle,
            ids_file,
            corpus,
            latest_md,
            delay_ms,
            limit,
            chase_self_links,
            json,
        } => match fs::read_to_string(&ids_file) {
            Ok(raw) => {
                let lines: Vec<String> = raw.lines().map(ToString::to_string).collect();
                match ReqwestHttpClient::new() {
                    Ok(http) => run_hydrate_for_handle(
                        &http,
                        &clock,
                        &HydrateOptions {
                            corpus_dir: &corpus,
                            raw_ids: &lines,
                            latest_md: latest_md.as_deref(),
                            delay_ms,
                            limit,
                            chase_self_links,
                        },
                        &handle,
                    )
                    .map(|report| {
                        if json {
                            if let Ok(s) = serde_json::to_string_pretty(&report) {
                                println!("{s}");
                            }
                        } else {
                            println!("{}", report.message);
                        }
                    }),
                    Err(e) => Err(e),
                }
            }
            Err(e) => Err(e.into()),
        },
        Commands::Import {
            handle,
            jsonl,
            corpus,
            latest_md,
            json,
        } => run_import_for_handle(
            &jsonl,
            &corpus,
            latest_md.as_deref(),
            clock.now_epoch(),
            &handle,
        )
        .and_then(|report| {
            if json {
                println!("{}", serde_json::to_string_pretty(&report)?);
            } else {
                for rejection in &report.rejected {
                    eprintln!("Line {} rejected: {}", rejection.line, rejection.reason);
                }
                println!(
                    "Imported={} duplicates={} rejected={} total={}",
                    report.imported,
                    report.duplicates,
                    report.rejected.len(),
                    report.total_records
                );
            }
            Ok(())
        }),
        Commands::Digest {
            handle,
            corpus,
            out,
            latest_md,
            min_score,
        } => normalize_handle(&handle).and_then(|norm_handle| {
            validate_external_output_path(&corpus, &out)
                .and_then(|()| {
                    if let Some(lm) = &latest_md {
                        validate_external_output_path(&corpus, lm)?;
                    }
                    load_tweets(&corpus)
                })
                .and_then(|records| {
                    let written = write_full_digest(&out, &records, min_score)?;
                    if let Some(lm) = latest_md {
                        write_latest_tips_md_for_handle(
                            &lm,
                            &records,
                            clock.now_epoch(),
                            35,
                            &norm_handle,
                        )?;
                    }
                    println!(
                        "Digest written: {} ({written} entries from {} total records)",
                        out.display(),
                        records.len()
                    );
                    Ok(())
                })
        }),
        Commands::Status { corpus, json } => load_state(&corpus).and_then(|state| {
            let count = load_tweets(&corpus)?.len();
            if json {
                let s = serde_json::to_string_pretty(&state)?;
                println!("{s}");
            } else {
                println!(
                    "status={:?} total_records={} total_articles={} newest_id={} last_success={:?}",
                    state.status,
                    count,
                    state.total_articles,
                    state.newest_id.as_deref().unwrap_or("none"),
                    state.last_success_epoch
                );
            }
            Ok(())
        }),
    };

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("poteto-sync error: {e}");
            ExitCode::FAILURE
        }
    }
}
