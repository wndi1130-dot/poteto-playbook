#![forbid(unsafe_code)]

use poteto_sync::model::{
    extract_status_id, merge_records, normalize_fx_tweet, parse_syndication_poteto_ids,
    render_article_blocks, should_skip_by_ttl, FxArticleBlock, FxTweet, SyncError, SyncStatus,
    TipCategory, FXTWITTER_PROFILE_URL, FXTWITTER_STATUS_BASE, SYNDICATION_URL,
};
use poteto_sync::storage::{
    load_state, load_tweets, recover_backup_if_missing, save_articles, tweets_jsonl_path,
    validate_external_output_path, CorpusLock,
};
use poteto_sync::sync::{
    run_hydrate, run_sync, Clock, HttpClient, HttpResponse, HydrateOptions, SyncOptions,
};
use std::collections::HashMap;
use std::sync::atomic::{AtomicI64, AtomicUsize, Ordering};
use tempfile::TempDir;

struct FakeClock {
    now: AtomicI64,
    sleeps: AtomicUsize,
}

impl FakeClock {
    fn new(now: i64) -> Self {
        Self {
            now: AtomicI64::new(now),
            sleeps: AtomicUsize::new(0),
        }
    }
    fn set(&self, t: i64) {
        self.now.store(t, Ordering::SeqCst);
    }
}

impl Clock for FakeClock {
    fn now_epoch(&self) -> i64 {
        self.now.load(Ordering::SeqCst)
    }
    fn sleep_ms(&self, ms: u64) {
        if ms > 0 {
            self.sleeps.fetch_add(1, Ordering::SeqCst);
        }
    }
}

struct FakeHttp {
    responses: HashMap<String, Result<HttpResponse, String>>,
    calls: AtomicUsize,
}

impl FakeHttp {
    fn new() -> Self {
        Self {
            responses: HashMap::new(),
            calls: AtomicUsize::new(0),
        }
    }
    fn ok(&mut self, url: impl Into<String>, body: impl Into<String>) {
        self.responses.insert(
            url.into(),
            Ok(HttpResponse {
                status: 200,
                body: body.into(),
                retry_after_secs: None,
            }),
        );
    }
    fn status(&mut self, url: impl Into<String>, status: u16, retry_after: Option<u64>) {
        self.responses.insert(
            url.into(),
            Ok(HttpResponse {
                status,
                body: String::new(),
                retry_after_secs: retry_after,
            }),
        );
    }
    fn err(&mut self, url: impl Into<String>, msg: impl Into<String>) {
        self.responses.insert(url.into(), Err(msg.into()));
    }
}

impl HttpClient for FakeHttp {
    fn get(&self, url: &str) -> Result<HttpResponse, SyncError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        match self.responses.get(url) {
            Some(Ok(r)) => Ok(HttpResponse {
                status: r.status,
                body: r.body.clone(),
                retry_after_secs: r.retry_after_secs,
            }),
            Some(Err(msg)) => Err(SyncError::Http {
                url: url.to_string(),
                status: None,
                message: msg.clone(),
            }),
            None => Ok(HttpResponse {
                status: 404,
                body: r#"{"code":404}"#.to_string(),
                retry_after_secs: None,
            }),
        }
    }
}

#[test]
fn ttl_boundaries_clock_skew_and_overflow_safety() {
    assert!(!should_skip_by_ttl(None, 10_000, 6, false));
    assert!(should_skip_by_ttl(
        Some(10_000),
        10_000 + 3600 * 5,
        6,
        false
    ));
    assert!(!should_skip_by_ttl(
        Some(10_000),
        10_000 + 3600 * 6,
        6,
        false
    ));
    assert!(!should_skip_by_ttl(Some(10_000), 10_000 + 100, 6, true));
    assert!(!should_skip_by_ttl(Some(10_000), 10_000 + 100, 0, false));
    assert!(!should_skip_by_ttl(Some(20_000), 10_000, 6, false));
    // Extreme i64::MIN must not panic or overflow.
    assert!(!should_skip_by_ttl(Some(i64::MIN), 10_000, 6, false));
}

#[test]
fn extract_status_id_validates_host_and_canonical_digits() {
    assert_eq!(
        extract_status_id("2126754224843473374").as_deref(),
        Some("2126754224843473374")
    );
    assert_eq!(
        extract_status_id("https://x.com/poteto/status/2128595523787431957?s=20").as_deref(),
        Some("2128595523787431957")
    );
    // Reject foreign hosts, trailing junk, leading zero, short IDs.
    assert_eq!(
        extract_status_id("https://evil.example/poteto/status/2128595523787431957"),
        None
    );
    assert_eq!(
        extract_status_id("https://x.com/poteto/status/2128595523787431957abc"),
        None
    );
    assert_eq!(extract_status_id("0123456789012345"), None);
    assert_eq!(extract_status_id("12345"), None);
}

#[test]
fn render_article_blocks_handles_nested_backticks_and_multiline_quotes() {
    let blocks = vec![
        FxArticleBlock {
            text: "Overview".into(),
            block_type: "header-two".into(),
        },
        FxArticleBlock {
            text: "Line 1\nLine 2".into(),
            block_type: "blockquote".into(),
        },
        FxArticleBlock {
            text: "```rust".into(),
            block_type: "code-block".into(),
        },
        FxArticleBlock {
            text: "fn main() {}".into(),
            block_type: "code-block".into(),
        },
    ];
    let md = render_article_blocks(&blocks);
    assert!(md.contains("> Line 1\n> Line 2"));
    // Uses 4-backtick outer fence because inner content contains 3 backticks.
    assert!(md.contains("````\n```rust\nfn main() {}\n````"));
}

#[test]
fn parse_syndication_supports_any_attribute_order_and_filters_non_poteto() {
    let html = r#"<html><script type="application/json" id="__NEXT_DATA__">{"props":{"pageProps":{"timeline":{"entries":[{"content":{"tweet":{"id_str":"2100000000000000001","user":{"screen_name":"poteto"}}}},{"content":{"tweet":{"id_str":"2199999999999999999","user":{"screen_name":"someone_else"}}}},{"content":{"tweet":{"id_str":"2150000000000000002","user":{"screen_name":"POTETO"}}}}]}}}}</script></html>"#;
    let ids = parse_syndication_poteto_ids(html).expect("valid syndication");
    assert_eq!(ids, vec!["2150000000000000002", "2100000000000000001"]);
}

#[test]
fn normalize_rejects_missing_author_id_mismatch_and_empty_article() {
    let missing_author: FxTweet =
        serde_json::from_str(r#"{"id":"2100000000000000001","text":"spoofed"}"#).expect("json");
    assert!(normalize_fx_tweet(missing_author, "2100000000000000001", 100).is_err());

    let mismatch: FxTweet = serde_json::from_str(
        r#"{"id":"2100000000000000002","text":"other","author":{"screen_name":"poteto"}}"#,
    )
    .expect("json");
    assert!(normalize_fx_tweet(mismatch, "2100000000000000001", 100).is_err());

    let empty_article: FxTweet = serde_json::from_str(
        r#"{"id":"2100000000000000001","text":"hi","author":{"screen_name":"poteto"},"article":{"title":"Only Title","content":{"blocks":[]}}}"#,
    )
    .expect("json");
    assert!(normalize_fx_tweet(empty_article, "2100000000000000001", 100).is_err());
}

#[test]
fn stale_discovery_cannot_be_hidden_by_a_recent_success() {
    let tmp = TempDir::new().unwrap();
    let corpus = tmp.path();
    let published = 1_797_137_517;
    let clock = FakeClock::new(published + 48 * 3600);
    std::fs::write(
        tweets_jsonl_path(corpus),
        r#"{"id":"2131975387907523067","url":"https://x.com/poteto/status/2131975387907523067","author":"poteto","created_at":"2026-12-13T04:51:57Z","created_timestamp":1797137517,"text":"reply"}"#,
    ).unwrap();
    let mut http = FakeHttp::new();
    http.ok(
        SYNDICATION_URL,
        r#"<script id="__NEXT_DATA__">{"props":{"pageProps":{"timeline":{"entries":[{"content":{"tweet":{"id_str":"2131975387907523067","user":{"screen_name":"poteto"}}}}]}}}}</script>"#,
    );
    let mut opts = SyncOptions {
        corpus_dir: corpus,
        latest_md: None,
        ttl_hours: 6,
        stale_hours: 48,
        force: false,
        max_new: 5,
        delay_ms: 0,
    };
    let sync = |opts: &SyncOptions<'_>| run_sync(&http, &clock, opts).unwrap();
    assert_eq!(sync(&opts).status, SyncStatus::Synced);
    let success = clock.now_epoch();
    clock.set(success + 1);
    let report = sync(&opts);
    assert_eq!(
        serde_json::to_value(&report).unwrap()["status"],
        "stale_suspected"
    );
    assert!(report.message.contains("48h"));
    let state = load_state(corpus).unwrap();
    assert_eq!(state.status, report.status);
    assert!(state.last_error.unwrap().contains("48h"));
    assert_eq!(state.last_success_epoch, Some(success));
    opts.force = true;
    assert_eq!(sync(&opts).status, report.status);
    opts.force = false;
    assert_eq!(sync(&opts).status, report.status);
    opts.stale_hours = 49;
    assert_eq!(sync(&opts).status, SyncStatus::Synced);
    assert_eq!(sync(&opts).status, SyncStatus::CachedFresh);
    opts.stale_hours = 1;
    clock.set(1_797_729_933);
    assert_eq!(sync(&opts).status, SyncStatus::StaleSuspected);
    opts.stale_hours = u64::MAX;
    assert_eq!(sync(&opts).status, SyncStatus::Synced);
}

#[test]
fn sync_enforces_max_new_degrades_on_all_errors_and_self_heals_links() {
    let tmp = TempDir::new().expect("tempdir");
    let corpus = tmp.path().join("로렌탄 코퍼스 테스트");
    let latest_md = corpus.join("latest.md");
    let clock = FakeClock::new(1_800_000_000);

    // Output collision with tweets.jsonl must be refused.
    assert!(matches!(
        validate_external_output_path(&corpus, &tweets_jsonl_path(&corpus)),
        Err(SyncError::InvalidArgument(_))
    ));

    // 1. All-500 hydration must NOT mark Synced or stamp last_success_epoch.
    let mut err_http = FakeHttp::new();
    err_http.ok(
        SYNDICATION_URL,
        r#"<script id="__NEXT_DATA__" type="application/json">{"props":{"pageProps":{"timeline":{"entries":[{"content":{"tweet":{"id_str":"2123159537016533493","user":{"screen_name":"poteto"}}}}]}}}}</script>"#,
    );
    err_http.status(
        format!("{FXTWITTER_STATUS_BASE}/2123159537016533493"),
        500,
        None,
    );
    let r_fail = run_sync(
        &err_http,
        &clock,
        &SyncOptions {
            corpus_dir: &corpus,
            latest_md: Some(&latest_md),
            ttl_hours: 6,
            stale_hours: 48,
            force: false,
            max_new: 5,
            delay_ms: 0,
        },
    )
    .expect("sync returns degraded report");
    assert_eq!(r_fail.status, SyncStatus::OfflineDegraded);
    assert_eq!(load_state(&corpus).expect("state").last_success_epoch, None);

    // 2. max_new=1 caps total hydrated items even when tweet A quotes self-tweet B.
    let mut http = FakeHttp::new();
    http.ok(
        SYNDICATION_URL,
        r#"<script id="__NEXT_DATA__" type="application/json">{"props":{"pageProps":{"timeline":{"entries":[{"content":{"tweet":{"id_str":"2123159537016533493","user":{"screen_name":"poteto"}}}}]}}}}</script>"#,
    );
    http.ok(
        FXTWITTER_PROFILE_URL,
        r#"{"code":200,"user":{"screen_name":"poteto","tweets":8608}}"#,
    );
    http.ok(
        format!("{FXTWITTER_STATUS_BASE}/2123159537016533493"),
        r#"{"code":200,"tweet":{"id":"2123159537016533493","text":"Automate with Grok Bot","author":{"screen_name":"poteto"},"created_at":"2026-11-18T21:00:54Z","created_timestamp":1795035654,"likes":500,"bookmarks":200,"quote":{"id":"2108697834581340358","author":{"screen_name":"poteto"},"text":"Earlier principle","likes":300},"article":{"id":"2122921713864171520","title":"Automate Anything","preview_text":"Intro","content":{"blocks":[{"type":"header-two","text":"Step 1"},{"type":"unstyled","text":"Build guardrails."}]}}}}"#,
    );
    http.ok(
        format!("{FXTWITTER_STATUS_BASE}/2108697834581340358"),
        r#"{"code":200,"tweet":{"id":"2108697834581340358","text":"Prove empirically and turn every bug into a property test.","author":{"screen_name":"poteto"},"created_at":"2026-10-10T10:00:00Z","created_timestamp":1791626400,"likes":300,"bookmarks":100}}"#,
    );

    let r1 = run_sync(
        &http,
        &clock,
        &SyncOptions {
            corpus_dir: &corpus,
            latest_md: Some(&latest_md),
            ttl_hours: 6,
            stale_hours: 48,
            force: false,
            max_new: 1,
            delay_ms: 0,
        },
    )
    .expect("sync capped at 1");
    assert_eq!(r1.status, SyncStatus::Synced);
    assert_eq!(r1.newly_hydrated, 1);
    assert_eq!(load_tweets(&corpus).expect("1 tweet").len(), 1);

    // 3. Subsequent forced sync self-heals the missing quoted self-tweet B!
    let r2 = run_sync(
        &http,
        &clock,
        &SyncOptions {
            corpus_dir: &corpus,
            latest_md: Some(&latest_md),
            ttl_hours: 6,
            stale_hours: 48,
            force: true,
            max_new: 5,
            delay_ms: 0,
        },
    )
    .expect("sync self-heals quoted tweet");
    assert_eq!(r2.newly_hydrated, 1);
    let tweets = load_tweets(&corpus).expect("2 tweets");
    assert_eq!(tweets.len(), 2);
    assert_eq!(tweets[0].category, TipCategory::Article);

    // 4. Within TTL after valid sync skips network completely.
    let calls_before = http.calls.load(Ordering::SeqCst);
    clock.set(1_800_000_000 + 3600);
    let r3 = run_sync(
        &http,
        &clock,
        &SyncOptions {
            corpus_dir: &corpus,
            latest_md: Some(&latest_md),
            ttl_hours: 6,
            stale_hours: 48,
            force: false,
            max_new: 5,
            delay_ms: 0,
        },
    )
    .expect("cached fresh");
    assert_eq!(r3.status, SyncStatus::CachedFresh);
    assert_eq!(http.calls.load(Ordering::SeqCst), calls_before);

    // 5. After TTL expires, offline transport error degrades gracefully without data loss.
    let mut offline_http = FakeHttp::new();
    offline_http.err(SYNDICATION_URL, "dns resolution failed");
    clock.set(1_800_000_000 + 3600 * 8);
    let r4 = run_sync(
        &offline_http,
        &clock,
        &SyncOptions {
            corpus_dir: &corpus,
            latest_md: Some(&latest_md),
            ttl_hours: 6,
            stale_hours: 48,
            force: false,
            max_new: 5,
            delay_ms: 0,
        },
    )
    .expect("offline degrades gracefully");
    assert_eq!(r4.status, SyncStatus::OfflineDegraded);
    assert_eq!(r4.total_records, 2);
    assert_eq!(load_tweets(&corpus).expect("preserved").len(), 2);
}

#[test]
fn hydrate_does_not_suppress_sync_ttl_and_recovers_backup_and_lock_ownership() {
    let tmp = TempDir::new().expect("tempdir");
    let corpus = tmp.path().join("corpus");
    let clock = FakeClock::new(2_000_000_000);

    // Lock ownership: stolen stale lock must NOT be deleted when older owner drops.
    let lock_a = CorpusLock::acquire(&corpus, 2_000_000_000).expect("lock A");
    let lock_b = CorpusLock::acquire(&corpus, 2_000_001_000).expect("lock B reclaims stale");
    drop(lock_a);
    // Lock B must still exist and block lock C!
    assert!(matches!(
        CorpusLock::acquire(&corpus, 2_000_001_010),
        Err(SyncError::LockBusy(_))
    ));
    drop(lock_b);

    // Backup recovery: missing tweets.jsonl with surviving .tweets.jsonl.bak recovers transparently.
    let tweets_path = tweets_jsonl_path(&corpus);
    std::fs::write(
        corpus.join(".tweets.jsonl.bak"),
        r#"{"id":"2126754224843473374","url":"https://x.com/poteto/status/2126754224843473374","author":"poteto","created_at":"2026-11-28T19:04:55Z","created_timestamp":1795892695,"text":"delusional","category":"prompting","signal_score":10,"fetched_at_epoch":2000000000}"#,
    )
    .expect("write bak");
    recover_backup_if_missing(&tweets_path).expect("recover");
    assert_eq!(load_tweets(&corpus).expect("recovered").len(), 1);

    // Hydrate must NOT stamp last_success_epoch (so subsequent sync still runs).
    let mut http = FakeHttp::new();
    http.ok(
        format!("{FXTWITTER_STATUS_BASE}/2127183911050690606"),
        r#"{"code":200,"tweet":{"id":"2127183911050690606","text":"be empirical","author":{"screen_name":"poteto"},"created_timestamp":1795979095,"likes":9000}}"#,
    );
    let rep = run_hydrate(
        &http,
        &clock,
        &HydrateOptions {
            corpus_dir: &corpus,
            raw_ids: &["2127183911050690606".to_string()],
            latest_md: None,
            delay_ms: 0,
            limit: None,
            chase_self_links: false,
        },
    )
    .expect("hydrate");
    assert_eq!(rep.status, SyncStatus::Hydrated);
    assert_eq!(load_state(&corpus).expect("state").last_success_epoch, None);

    // Merge invariant: article record is never downgraded by article-less record, and non-canonical id refused in save_articles.
    let mut t = load_tweets(&corpus).expect("tweets");
    let merged = merge_records(t.clone(), vec![]);
    assert_eq!(merged.len(), 2);
    t[0].id = "../escape".to_string();
    t[0].article = Some(poteto_sync::model::ArticleRecord {
        id: "1".into(),
        title: "bad".into(),
        preview_text: "".into(),
        markdown: "body".into(),
        created_at: None,
        modified_at: None,
    });
    assert!(save_articles(&corpus, &t).is_err());
}

#[test]
fn sync_all_404_is_stale_not_synced_and_truncation_notes_deferred() {
    let tmp = TempDir::new().expect("tempdir");
    let corpus = tmp.path().join("poteto-404-test");
    let latest_md = corpus.join("latest.md");
    let clock = FakeClock::new(1_800_000_000);

    let mut http_404 = FakeHttp::new();
    http_404.ok(
        SYNDICATION_URL,
        r#"<script id="__NEXT_DATA__" type="application/json">{"props":{"pageProps":{"timeline":{"entries":[{"content":{"tweet":{"id_str":"2123159537016533493","user":{"screen_name":"poteto"}}}}]}}}}</script>"#,
    );
    http_404.status(
        format!("{FXTWITTER_STATUS_BASE}/2123159537016533493"),
        404,
        None,
    );
    let r_missing = run_sync(
        &http_404,
        &clock,
        &SyncOptions {
            corpus_dir: &corpus,
            latest_md: Some(&latest_md),
            ttl_hours: 6,
            stale_hours: 48,
            force: false,
            max_new: 5,
            delay_ms: 0,
        },
    )
    .expect("all 404 returns report");
    assert_eq!(r_missing.status, SyncStatus::StaleSuspected);
    assert_eq!(load_state(&corpus).expect("state").last_success_epoch, None);
    assert!(
        r_missing.message.contains("404/missing"),
        "{}",
        r_missing.message
    );
}

#[test]
fn multi_handle_sync_and_import_support_bcherny_and_reject_bad_handle() {
    use poteto_sync::import::run_import_for_handle;
    use poteto_sync::model::{
        fxtwitter_profile_url, fxtwitter_status_base, normalize_handle, syndication_url,
    };
    use poteto_sync::sync::run_sync_for_handle;

    assert!(normalize_handle("../evil").is_err());
    assert_eq!(normalize_handle("@BCherny").unwrap(), "bcherny");

    let tmp = TempDir::new().expect("tempdir");
    let corpus = tmp.path().join("bcherny");
    let latest_md = tmp.path().join("bcherny-latest.md");
    let clock = FakeClock::new(1_800_000_000);

    let mut http = FakeHttp::new();
    http.ok(
        syndication_url("bcherny"),
        r#"<script id="__NEXT_DATA__" type="application/json">{"props":{"pageProps":{"timeline":{"entries":[{"content":{"tweet":{"id_str":"2135821781680509089","user":{"screen_name":"bcherny"}}}}]}}}}</script>"#,
    );
    http.ok(
        fxtwitter_profile_url("bcherny"),
        r#"{"code":200,"user":{"screen_name":"bcherny","tweets":2714}}"#,
    );
    http.ok(
        format!("{}/2135821781680509089", fxtwitter_status_base("bcherny")),
        r#"{"code":200,"tweet":{"id":"2135821781680509089","text":"Use Auto Mode and CLAUDE.md verification loops in Projects.","author":{"screen_name":"bcherny"},"created_at":"2026-12-23T00:00:00Z","created_timestamp":1797984000,"likes":81000,"bookmarks":10000}}"#,
    );

    let rep = run_sync_for_handle(
        &http,
        &clock,
        &SyncOptions {
            corpus_dir: &corpus,
            latest_md: Some(&latest_md),
            ttl_hours: 6,
            stale_hours: 48,
            force: false,
            max_new: 5,
            delay_ms: 0,
        },
        "bcherny",
    )
    .expect("bcherny sync");
    assert_eq!(rep.newly_hydrated, 1);
    let md = std::fs::read_to_string(&latest_md).expect("latest md");
    assert!(md.contains("`@bcherny`"));
    assert!(md.contains("Auto Mode"));

    let import_file = tmp.path().join("bcherny.jsonl");
    std::fs::write(
        &import_file,
        "{\"url\":\"https://x.com/bcherny/status/2007179832300581177\",\"timestamp\":\"2026-01-02T00:00:00Z\",\"text\":\"Give Claude a way to verify its work in plan mode\"}\n{\"url\":\"https://x.com/poteto/status/2134680206749352047\",\"timestamp\":\"2026-12-20T00:00:00Z\",\"text\":\"wrong author\"}\n",
    )
    .unwrap();
    let imp = run_import_for_handle(
        &import_file,
        &corpus,
        Some(&latest_md),
        1_800_000_000,
        "bcherny",
    )
    .expect("bcherny import");
    assert_eq!(imp.imported, 1);
    assert_eq!(imp.rejected.len(), 1);
    assert!(imp.rejected[0].reason.contains("bcherny"));
}
