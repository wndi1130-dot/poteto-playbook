#![forbid(unsafe_code)]

use poteto_sync::import::run_import;
use poteto_sync::model::{SyncError, SyncState, SyncStatus};
use poteto_sync::storage::{
    load_state, load_tweets, save_state, state_path, tweets_jsonl_path, CorpusLock,
};
use serde_json::json;
use std::fs;
use tempfile::TempDir;

const NOW: i64 = 1_797_729_933;

fn capture() -> serde_json::Value {
    json!({
        "url": "https://x.com/poteto/status/2132279637657235527",
        "timestamp": "2026-12-14T10:00:56+09:00",
        "text": "learn more words",
        "metrics": {"likeCount": 12, "viewCount": 34}
    })
}

#[test]
fn import_validates_before_dedup_and_preserves_first_capture_and_sync_time() {
    let tmp = TempDir::new().unwrap();
    let corpus = tmp.path().join("검색 자료");
    let input = tmp.path().join("posts.jsonl");
    let latest = tmp.path().join("latest.md");
    fs::create_dir(&corpus).unwrap();
    let previous = SyncState {
        status: SyncStatus::StaleSuspected,
        last_success_epoch: Some(NOW - 100),
        ..Default::default()
    };
    save_state(&corpus, &previous).unwrap();
    let mut lines = vec![capture().to_string()];
    for (key, value) in [
        ("author", "other"),
        ("url", "https://x.com/other/status/2132279637657235527"),
        (
            "url",
            "https://other.example/poteto/status/2132279637657235527",
        ),
        ("url", "https://x.com/poteto/status/123oops"),
        ("url", "https://x.com/poteto/status/99999999999999999999"),
        ("id", "2132279637657235528"),
        ("timestamp", "2026-02-30T00:00:00Z"),
        ("timestamp", "2099-01-01T00:00:00Z"),
        ("text", "  "),
        ("text", "duplicate with different text"),
    ] {
        let mut row = capture();
        row[key] = json!(value);
        lines.push(row.to_string());
    }
    lines.push("{".into());
    fs::write(&input, lines.join("\r\n")).unwrap();
    let import = |now| run_import(&input, &corpus, Some(&latest), now).unwrap();
    let first = import(NOW);
    assert_eq!(
        (first.imported, first.duplicates, first.total_records),
        (1, 1, 1)
    );
    assert_eq!(first.rejected.len(), 10);
    assert_eq!(first.rejected[0].line, 2);
    assert!(first.rejected[0].reason.contains("author"));
    assert!(first.rejected[3].reason.contains("ID"));
    assert!(first.rejected[6].reason.contains("timestamp"));
    assert_eq!(first.rejected.last().unwrap().line, 12);
    let state = load_state(&corpus).unwrap();
    assert_eq!(state.status, SyncStatus::Imported);
    assert_eq!(state.last_success_epoch, previous.last_success_epoch);
    let records = load_tweets(&corpus).unwrap();
    let post = &records[0];
    assert_eq!(post.captured_via.as_deref(), Some("external_jsonl"));
    assert_eq!(post.text, "learn more words");
    assert_eq!(post.created_timestamp, 1_797_210_056);
    assert_eq!((post.likes, post.views), (12, Some(34)));
    let snapshot = || {
        [
            tweets_jsonl_path(&corpus),
            state_path(&corpus),
            latest.clone(),
        ]
        .map(|p| fs::read(p).unwrap())
    };
    let before = snapshot();
    let second = import(NOW + 100);
    assert_eq!(
        (second.imported, second.duplicates, second.total_records),
        (0, 2, 1)
    );
    assert_eq!(second.rejected.len(), 10);
    assert_eq!(snapshot(), before);
    // Simulate interruption between the atomic tweets and state replacements.
    save_state(&corpus, &previous).unwrap();
    assert_eq!(import(NOW + 101).imported, 0);
    assert_eq!(snapshot(), before);
}

#[test]
fn feed_distinguishes_reposts_and_skips_popular_promotions() {
    let tmp = TempDir::new().unwrap();
    let input = tmp.path().join("posts.jsonl");
    let latest = tmp.path().join("latest.md");
    let mut advice = capture();
    advice["text"] = json!("RT @writer: use UI tests\n\n# example");
    let mut promo = capture();
    promo["url"] = json!("https://x.com/poteto/status/2132279637657235528");
    promo["text"] = json!("RT @bot: Try our cloud agents! Free trial for everyone.");
    promo["metrics"]["likeCount"] = json!(20000);
    fs::write(&input, format!("{advice}\n{promo}")).unwrap();
    let report = run_import(&input, tmp.path(), Some(&latest), NOW).unwrap();
    assert_eq!(report.imported, 2);
    let md = fs::read_to_string(latest).unwrap();
    assert!(md.contains("Trust boundary:"));
    assert!(md.contains("(Repost"));
    assert!(md.contains("> RT @writer: use UI tests\n>\n> # example"));
    assert!(!md.contains("Free trial"));
}

#[test]
fn import_obeys_the_corpus_lock_and_protects_inputs() {
    let tmp = TempDir::new().unwrap();
    let corpus = tmp.path();
    let input = corpus.join("posts.jsonl");
    fs::write(&input, capture().to_string()).unwrap();
    let import = |out: Option<&std::path::Path>| run_import(&input, corpus, out, NOW);
    for path in [&input, &tweets_jsonl_path(corpus), &state_path(corpus)] {
        assert!(matches!(
            import(Some(path)),
            Err(SyncError::InvalidArgument(_))
        ));
    }
    let lock = CorpusLock::acquire(corpus, NOW).unwrap();
    assert!(matches!(import(None), Err(SyncError::LockBusy(_))));
    drop(lock);
    assert!(load_tweets(corpus).unwrap().is_empty());
    assert_eq!(import(None).unwrap().imported, 1);
}
