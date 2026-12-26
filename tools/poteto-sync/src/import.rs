use crate::model::{
    classify_record, extract_status_id, merge_records, normalize_handle, SyncError, SyncStatus,
    TipCategory, TweetRecord,
};
use crate::storage::{
    load_state, load_tweets, save_state, save_tweets, validate_external_output_path,
    write_latest_tips_md_for_handle, CorpusLock,
};
use chrono::DateTime;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Metrics {
    like_count: u64,
    retweet_count: u64,
    reply_count: u64,
    quote_count: u64,
    bookmark_count: u64,
    view_count: Option<u64>,
}

#[derive(Deserialize)]
struct Capture {
    url: String,
    timestamp: String,
    text: String,
    author: Option<String>,
    id: Option<String>,
    #[serde(default)]
    metrics: Metrics,
}

#[derive(Debug, Serialize)]
pub struct Rejection {
    pub line: usize,
    pub reason: String,
}

#[derive(Debug, Default, Serialize)]
pub struct ImportReport {
    pub imported: usize,
    pub duplicates: usize,
    pub rejected: Vec<Rejection>,
    pub total_records: usize,
}

fn parse_capture(line: &[u8], now: i64, handle: &str) -> Result<TweetRecord, String> {
    let row: Capture = serde_json::from_slice(line).map_err(|e| e.to_string())?;
    let id = extract_status_id(&row.url).ok_or("invalid status URL or ID")?;
    let path = row.url.trim().split(['?', '#']).next().unwrap_or_default();
    let parts: Vec<_> = path.trim_end_matches('/').split('/').collect();
    let [_, "", _, author, "status", url_id] = parts.as_slice() else {
        return Err("expected a profile status URL".into());
    };
    if !author.eq_ignore_ascii_case(handle)
        || row.author.is_some_and(|a| !a.eq_ignore_ascii_case(handle))
    {
        return Err(format!(
            "expected author {handle} in URL and any author field"
        ));
    }
    if *url_id != id || id.parse::<u64>().is_err() || row.id.is_some_and(|s| s != id) {
        return Err("invalid or conflicting status ID".into());
    }
    let timestamp = DateTime::parse_from_rfc3339(&row.timestamp)
        .map_err(|_| "invalid timestamp, expected RFC 3339 with offset")?
        .timestamp();
    if timestamp <= 0 || timestamp > now {
        return Err("timestamp outside the capture window".into());
    }
    if row.text.trim().is_empty() {
        return Err("empty text".into());
    }
    let mut record = TweetRecord {
        url: format!("https://x.com/{handle}/status/{id}"),
        id,
        author: handle.into(),
        created_at: row.timestamp,
        created_timestamp: timestamp,
        text: row.text,
        is_note_tweet: false,
        lang: None,
        likes: row.metrics.like_count,
        retweets: row.metrics.retweet_count,
        replies: row.metrics.reply_count,
        bookmarks: row.metrics.bookmark_count,
        quotes: row.metrics.quote_count,
        views: row.metrics.view_count,
        replying_to: None,
        replying_to_status: None,
        quote: None,
        article: None,
        category: TipCategory::General,
        signal_score: 0,
        fetched_at_epoch: now,
        captured_via: Some("external_jsonl".into()),
    };
    (record.category, record.signal_score) = classify_record(&record);
    Ok(record)
}

pub fn run_import(
    jsonl: &Path,
    corpus: &Path,
    latest_md: Option<&Path>,
    now: i64,
) -> Result<ImportReport, SyncError> {
    run_import_for_handle(jsonl, corpus, latest_md, now, "poteto")
}

pub fn run_import_for_handle(
    jsonl: &Path,
    corpus: &Path,
    latest_md: Option<&Path>,
    now: i64,
    raw_handle: &str,
) -> Result<ImportReport, SyncError> {
    let handle = normalize_handle(raw_handle)?;
    let input = BufReader::new(File::open(jsonl)?);
    if let Some(path) = latest_md {
        validate_external_output_path(corpus, path)?;
        if path.exists() && path.canonicalize()? == jsonl.canonicalize()? {
            return Err(SyncError::InvalidArgument(
                "output would overwrite input".into(),
            ));
        }
    }
    let _lock = CorpusLock::acquire(corpus, now)?;
    let existing = load_tweets(corpus)?;
    let mut state = load_state(corpus)?;
    let mut seen: HashSet<_> = existing.iter().map(|r| r.id.clone()).collect();
    let mut incoming = Vec::new();
    let mut report = ImportReport::default();
    for (index, line) in input.split(b'\n').enumerate() {
        let line = line?;
        if line.iter().all(u8::is_ascii_whitespace) {
            continue;
        }
        match parse_capture(&line, now, &handle) {
            Ok(record) if seen.insert(record.id.clone()) => incoming.push(record),
            Ok(_) => report.duplicates += 1,
            Err(reason) => report.rejected.push(Rejection {
                line: index + 1,
                reason,
            }),
        }
    }
    report.imported = incoming.len();
    let records = if incoming.is_empty() {
        existing
    } else {
        let expected = existing.len() + incoming.len();
        let merged = merge_records(existing, incoming);
        if merged.len() != expected {
            return Err(SyncError::Parse(
                "existing corpus contains duplicate or invalid IDs, refusing a lossy import".into(),
            ));
        }
        save_tweets(corpus, &merged)?;
        merged
    };
    report.total_records = records.len();
    // Repair a checkpoint interrupted after saving tweets without renewing the sync TTL.
    if report.imported > 0 || (report.duplicates > 0 && state.total_records != records.len()) {
        state.status = SyncStatus::Imported;
        state.newest_id = records.first().map(|r| r.id.clone());
        state.last_new_count = if report.imported == 0 {
            records.len().saturating_sub(state.total_records)
        } else {
            report.imported
        };
        state.total_records = records.len();
        state.total_articles = records.iter().filter(|r| r.article.is_some()).count();
        save_state(corpus, &state)?;
    }
    if let Some(path) = latest_md {
        write_latest_tips_md_for_handle(path, &records, now, 35, &handle)?;
    }
    Ok(report)
}
