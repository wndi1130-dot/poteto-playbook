#![forbid(unsafe_code)]

use chrono::{DateTime, TimeZone, Utc};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::fmt;

pub const SYNDICATION_URL: &str =
    "https://syndication.twitter.com/srv/timeline-profile/screen-name/poteto";
pub const FXTWITTER_PROFILE_URL: &str = "https://api.fxtwitter.com/poteto";
pub const FXTWITTER_STATUS_BASE: &str = "https://api.fxtwitter.com/poteto/status";
pub const MAX_HTTP_RESPONSE_BYTES: u64 = 10 * 1024 * 1024; // 10 MiB hard cap

pub fn normalize_handle(handle: &str) -> Result<String, SyncError> {
    let clean = handle.trim().trim_start_matches('@').to_ascii_lowercase();
    if clean.is_empty()
        || clean.len() > 30
        || !clean
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_')
    {
        return Err(SyncError::InvalidArgument(format!(
            "Invalid X handle: '{handle}'"
        )));
    }
    Ok(clean)
}

pub fn syndication_url(handle: &str) -> String {
    format!("https://syndication.twitter.com/srv/timeline-profile/screen-name/{handle}")
}

pub fn fxtwitter_profile_url(handle: &str) -> String {
    format!("https://api.fxtwitter.com/{handle}")
}

pub fn fxtwitter_status_base(handle: &str) -> String {
    format!("https://api.fxtwitter.com/{handle}/status")
}

#[derive(Debug)]
pub enum SyncError {
    Io(std::io::Error),
    Json(serde_json::Error),
    Http {
        url: String,
        status: Option<u16>,
        message: String,
    },
    RateLimited {
        url: String,
        retry_after_secs: u64,
    },
    Parse(String),
    LockBusy(String),
    InvalidArgument(String),
}

impl fmt::Display for SyncError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "I/O error: {e}"),
            Self::Json(e) => write!(f, "JSON error: {e}"),
            Self::Http {
                url,
                status,
                message,
            } => match status {
                Some(code) => write!(f, "HTTP {code} for {url}: {message}"),
                None => write!(f, "HTTP transport error for {url}: {message}"),
            },
            Self::RateLimited {
                url,
                retry_after_secs,
            } => write!(
                f,
                "Rate limited (HTTP 429) for {url}; retry after {retry_after_secs}s"
            ),
            Self::Parse(msg) => write!(f, "Parse error: {msg}"),
            Self::LockBusy(msg) => write!(f, "Corpus lock busy: {msg}"),
            Self::InvalidArgument(msg) => write!(f, "Invalid argument: {msg}"),
        }
    }
}

impl std::error::Error for SyncError {}

impl From<std::io::Error> for SyncError {
    fn from(value: std::io::Error) -> Self {
        Self::Io(value)
    }
}

impl From<serde_json::Error> for SyncError {
    fn from(value: serde_json::Error) -> Self {
        Self::Json(value)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TipCategory {
    Article,
    ReviewGuardrail,
    Prompting,
    AgentWorkflow,
    Lexicon,
    ReplyTip,
    General,
}

impl TipCategory {
    pub fn label(self) -> &'static str {
        match self {
            Self::Article => "Article",
            Self::ReviewGuardrail => "Review & Guardrails",
            Self::Prompting => "Prompting & Evals",
            Self::AgentWorkflow => "Agent Workflows & Loops",
            Self::Lexicon => "Engineering Lexicon",
            Self::ReplyTip => "Reply Insight",
            Self::General => "General",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuotedTweet {
    pub id: String,
    pub author: String,
    pub url: String,
    pub text: String,
    #[serde(default)]
    pub created_at: Option<String>,
    #[serde(default)]
    pub likes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArticleRecord {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub preview_text: String,
    pub markdown: String,
    #[serde(default)]
    pub created_at: Option<String>,
    #[serde(default)]
    pub modified_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TweetRecord {
    pub id: String,
    pub url: String,
    pub author: String,
    pub created_at: String,
    pub created_timestamp: i64,
    pub text: String,
    #[serde(default)]
    pub is_note_tweet: bool,
    #[serde(default)]
    pub lang: Option<String>,
    #[serde(default)]
    pub likes: u64,
    #[serde(default)]
    pub retweets: u64,
    #[serde(default)]
    pub replies: u64,
    #[serde(default)]
    pub bookmarks: u64,
    #[serde(default)]
    pub quotes: u64,
    #[serde(default)]
    pub views: Option<u64>,
    #[serde(default)]
    pub replying_to: Option<String>,
    #[serde(default)]
    pub replying_to_status: Option<String>,
    #[serde(default)]
    pub quote: Option<QuotedTweet>,
    #[serde(default)]
    pub article: Option<ArticleRecord>,
    #[serde(default = "default_category")]
    pub category: TipCategory,
    #[serde(default)]
    pub signal_score: u32,
    #[serde(default)]
    pub fetched_at_epoch: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub captured_via: Option<String>,
}

fn default_category() -> TipCategory {
    TipCategory::General
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SyncStatus {
    NeverSynced,
    Synced,
    CachedFresh,
    StaleSuspected,
    Imported,
    OfflineDegraded,
    RateLimited,
    Hydrated,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncState {
    pub status: SyncStatus,
    pub last_attempt_epoch: Option<i64>,
    /// Epoch of the last completed `sync` run (never stamped by `hydrate` or failed runs).
    pub last_success_epoch: Option<i64>,
    pub newest_id: Option<String>,
    pub total_records: usize,
    pub total_articles: usize,
    pub profile_tweet_count: Option<u64>,
    pub last_new_count: usize,
    pub last_error: Option<String>,
}

impl Default for SyncState {
    fn default() -> Self {
        Self {
            status: SyncStatus::NeverSynced,
            last_attempt_epoch: None,
            last_success_epoch: None,
            newest_id: None,
            total_records: 0,
            total_articles: 0,
            profile_tweet_count: None,
            last_new_count: 0,
            last_error: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncReport {
    pub status: SyncStatus,
    pub skipped_by_ttl: bool,
    pub discovered_ids: usize,
    pub newly_hydrated: usize,
    pub failed_ids: usize,
    pub total_records: usize,
    pub total_articles: usize,
    pub newest_id: Option<String>,
    pub profile_tweet_count: Option<u64>,
    pub message: String,
}

// --- Raw fxtwitter deserialization structs ---

#[derive(Debug, Deserialize)]
pub struct FxStatusResponse {
    pub code: Option<u16>,
    pub tweet: Option<FxTweet>,
}

#[derive(Debug, Deserialize)]
pub struct FxProfileResponse {
    pub code: Option<u16>,
    pub user: Option<FxUser>,
}

#[derive(Debug, Deserialize)]
pub struct FxUser {
    pub screen_name: Option<String>,
    pub tweets: Option<u64>,
}

#[derive(Debug, Deserialize)]
pub struct FxTweet {
    pub id: String,
    pub url: Option<String>,
    pub text: Option<String>,
    pub author: Option<FxAuthor>,
    pub created_at: Option<String>,
    pub created_timestamp: Option<i64>,
    pub is_note_tweet: Option<bool>,
    pub lang: Option<String>,
    pub likes: Option<u64>,
    pub retweets: Option<u64>,
    pub replies: Option<u64>,
    pub bookmarks: Option<u64>,
    pub quotes: Option<u64>,
    pub views: Option<u64>,
    pub replying_to: Option<String>,
    pub replying_to_status: Option<String>,
    pub quote: Option<Box<FxTweet>>,
    pub article: Option<FxArticle>,
}

#[derive(Debug, Deserialize)]
pub struct FxAuthor {
    pub screen_name: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct FxArticle {
    pub id: Option<String>,
    pub title: Option<String>,
    pub preview_text: Option<String>,
    pub created_at: Option<String>,
    pub modified_at: Option<String>,
    pub content: Option<FxArticleContent>,
}

#[derive(Debug, Deserialize)]
pub struct FxArticleContent {
    #[serde(default)]
    pub blocks: Vec<FxArticleBlock>,
}

#[derive(Debug, Deserialize)]
pub struct FxArticleBlock {
    #[serde(default)]
    pub text: String,
    #[serde(rename = "type", default)]
    pub block_type: String,
}

/// Pure function: checks whether a sync run should be skipped due to TTL freshness.
/// Uses overflow-safe `i128` subtraction and never skips on clock skew or empty corpus.
pub fn should_skip_by_ttl(
    last_success_epoch: Option<i64>,
    now_epoch: i64,
    ttl_hours: u64,
    force: bool,
) -> bool {
    if force || ttl_hours == 0 {
        return false;
    }
    let Some(last) = last_success_epoch else {
        return false;
    };
    let diff = i128::from(now_epoch) - i128::from(last);
    if diff < 0 {
        return false;
    }
    let ttl_secs = i128::from(ttl_hours).saturating_mul(3600);
    diff < ttl_secs
}

/// Strict canonical X snowflake status ID: 15..=20 ASCII digits, no leading zero.
pub fn is_strict_status_id(s: &str) -> bool {
    (15..=20).contains(&s.len()) && !s.starts_with('0') && s.bytes().all(|b| b.is_ascii_digit())
}

/// Pure function: extract a valid X status ID from a bare canonical ID or `x.com`/`twitter.com` status URL.
pub fn extract_status_id(input: &str) -> Option<String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return None;
    }
    if is_strict_status_id(trimmed) {
        return Some(trimmed.to_string());
    }
    let rest = trimmed
        .strip_prefix("https://")
        .or_else(|| trimmed.strip_prefix("http://"))?;
    let (host, path) = rest.split_once('/')?;
    let host_l = host.to_ascii_lowercase();
    let valid_host = matches!(
        host_l.as_str(),
        "x.com"
            | "www.x.com"
            | "mobile.x.com"
            | "twitter.com"
            | "www.twitter.com"
            | "mobile.twitter.com"
    );
    if !valid_host {
        return None;
    }
    let path_clean = path.split(['?', '#']).next().unwrap_or("");
    let segments: Vec<&str> = path_clean.split('/').collect();
    for pair in segments.windows(2) {
        if pair[0].eq_ignore_ascii_case("status") && is_strict_status_id(pair[1]) {
            return Some(pair[1].to_string());
        }
    }
    None
}

fn code_fence_for(lines: &[String]) -> String {
    let mut max_run = 0usize;
    for line in lines {
        let mut run = 0usize;
        for ch in line.chars() {
            if ch == '`' {
                run += 1;
                if run > max_run {
                    max_run = run;
                }
            } else {
                run = 0;
            }
        }
    }
    "`".repeat((max_run + 1).max(3))
}

/// Pure function: convert fxtwitter DraftJS-like article blocks to clean Markdown.
pub fn render_article_blocks(blocks: &[FxArticleBlock]) -> String {
    let mut out = Vec::new();
    let mut code_buf: Vec<String> = Vec::new();
    let mut ordered_idx: usize = 0;

    let flush_code = |buf: &mut Vec<String>, out: &mut Vec<String>| {
        if !buf.is_empty() {
            let fence = code_fence_for(buf);
            let mut block = String::new();
            block.push_str(&fence);
            block.push('\n');
            block.push_str(&buf.join("\n"));
            block.push('\n');
            block.push_str(&fence);
            out.push(block);
            buf.clear();
        }
    };

    for block in blocks {
        let bt = block.block_type.as_str();
        let text = block.text.trim_end();

        if bt == "code-block" {
            code_buf.push(text.to_string());
            ordered_idx = 0;
            continue;
        } else {
            flush_code(&mut code_buf, &mut out);
        }

        if bt == "atomic" && text.is_empty() {
            ordered_idx = 0;
            continue;
        }
        if text.trim().is_empty() {
            ordered_idx = 0;
            continue;
        }

        match bt {
            "header-one" => {
                ordered_idx = 0;
                out.push(format!("# {}", text.trim()));
            }
            "header-two" => {
                ordered_idx = 0;
                out.push(format!("## {}", text.trim()));
            }
            "header-three" => {
                ordered_idx = 0;
                out.push(format!("### {}", text.trim()));
            }
            "unordered-list-item" => {
                ordered_idx = 0;
                out.push(format!("- {}", text.trim()));
            }
            "ordered-list-item" => {
                ordered_idx += 1;
                out.push(format!("{ordered_idx}. {}", text.trim()));
            }
            "blockquote" => {
                ordered_idx = 0;
                let quoted = text
                    .trim()
                    .lines()
                    .map(|l| format!("> {l}"))
                    .collect::<Vec<_>>()
                    .join("\n");
                out.push(quoted);
            }
            _ => {
                ordered_idx = 0;
                out.push(text.trim().to_string());
            }
        }
    }

    flush_code(&mut code_buf, &mut out);
    out.join("\n\n")
}

/// Pure function: parse `@poteto` tweet IDs from X syndication HTML (`__NEXT_DATA__`),
/// independent of `<script>` attribute order.
pub fn parse_syndication_poteto_ids(html: &str) -> Result<Vec<String>, SyncError> {
    parse_syndication_ids(html, "poteto")
}

/// Pure function: parse `<handle>` tweet IDs from X syndication HTML (`__NEXT_DATA__`).
pub fn parse_syndication_ids(html: &str, handle: &str) -> Result<Vec<String>, SyncError> {
    let mut search_from = 0usize;
    let json_slice = loop {
        let rel = html[search_from..]
            .find("<script")
            .ok_or_else(|| SyncError::Parse("Missing __NEXT_DATA__ script block".to_string()))?;
        let tag_start = search_from + rel;
        let tag_end = html[tag_start..]
            .find('>')
            .ok_or_else(|| SyncError::Parse("Malformed <script> tag".to_string()))?
            + tag_start;
        let open_tag = &html[tag_start..=tag_end];
        if open_tag.contains(r#"id="__NEXT_DATA__""#) || open_tag.contains("id='__NEXT_DATA__'") {
            let content_start = tag_end + 1;
            let content_end = html[content_start..].find("</script>").ok_or_else(|| {
                SyncError::Parse("Unterminated __NEXT_DATA__ script block".to_string())
            })? + content_start;
            break &html[content_start..content_end];
        }
        search_from = tag_end + 1;
    };

    let val: serde_json::Value = serde_json::from_str(json_slice)?;
    let entries = val
        .pointer("/props/pageProps/timeline/entries")
        .and_then(|v| v.as_array())
        .ok_or_else(|| SyncError::Parse("Missing timeline.entries array".to_string()))?;

    let mut seen = HashSet::new();
    let mut ids = Vec::new();
    for entry in entries {
        let Some(tweet) = entry.pointer("/content/tweet") else {
            continue;
        };
        let screen = tweet
            .pointer("/user/screen_name")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        if !screen.eq_ignore_ascii_case(handle) {
            continue;
        }
        if let Some(id_str) = tweet.get("id_str").and_then(|v| v.as_str()) {
            if is_strict_status_id(id_str) && seen.insert(id_str.to_string()) {
                ids.push(id_str.to_string());
            }
        }
    }
    sort_ids_desc(&mut ids);
    Ok(ids)
}

pub fn sort_ids_desc(ids: &mut [String]) {
    ids.sort_by(|a, b| compare_numeric_id(b, a));
}

pub fn compare_numeric_id(a: &str, b: &str) -> std::cmp::Ordering {
    match (a.parse::<u128>(), b.parse::<u128>()) {
        (Ok(na), Ok(nb)) => na.cmp(&nb).then_with(|| a.cmp(b)),
        _ => a.cmp(b),
    }
}

fn parse_created_at_timestamp(created_at: &str) -> Option<i64> {
    if let Ok(dt) = DateTime::parse_from_rfc3339(created_at) {
        return Some(dt.timestamp());
    }
    if let Ok(dt) = DateTime::parse_from_str(created_at, "%a %b %d %H:%M:%S %z %Y") {
        return Some(dt.timestamp());
    }
    None
}

/// Pure validated conversion from fxtwitter payload to normalized `TweetRecord`.
/// Enforces:
/// - `fx.id` is a strict canonical status ID and equals `expected_id`
/// - `fx.author.screen_name` is explicitly present (never defaults to `"poteto"`)
/// - Articles without rendered markdown body are rejected as incomplete (not cached as complete)
pub fn normalize_fx_tweet(
    fx: FxTweet,
    expected_id: &str,
    fetched_at_epoch: i64,
) -> Result<TweetRecord, SyncError> {
    if !is_strict_status_id(&fx.id) || fx.id != expected_id {
        return Err(SyncError::Parse(format!(
            "Response tweet id '{}' does not match requested canonical id '{}'",
            fx.id, expected_id
        )));
    }
    let author = fx
        .author
        .and_then(|a| a.screen_name)
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| SyncError::Parse(format!("Missing author.screen_name for {}", fx.id)))?;

    let url = format!("https://x.com/{author}/status/{}", fx.id);
    let created_timestamp = fx
        .created_timestamp
        .or_else(|| {
            fx.created_at
                .as_deref()
                .and_then(parse_created_at_timestamp)
        })
        .unwrap_or(0);
    let created_at = fx.created_at.unwrap_or_else(|| {
        Utc.timestamp_opt(created_timestamp, 0)
            .single()
            .map(|dt: DateTime<Utc>| dt.to_rfc3339())
            .unwrap_or_default()
    });
    let text = fx.text.unwrap_or_default();

    let quote = fx.quote.and_then(|q| {
        if !is_strict_status_id(&q.id) {
            return None;
        }
        let q_author = q
            .author
            .and_then(|a| a.screen_name)
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "unknown".to_string());
        let q_url = format!("https://x.com/{q_author}/status/{}", q.id);
        Some(QuotedTweet {
            id: q.id,
            author: q_author,
            url: q_url,
            text: q.text.unwrap_or_default(),
            created_at: q.created_at,
            likes: q.likes.unwrap_or(0),
        })
    });

    let article = if let Some(a) = fx.article {
        let title = a.title.unwrap_or_default();
        let blocks = a.content.map(|c| c.blocks).unwrap_or_default();
        let markdown = render_article_blocks(&blocks);
        if markdown.trim().is_empty() {
            return Err(SyncError::Parse(format!(
                "Incomplete article payload (empty body) for {}",
                fx.id
            )));
        }
        Some(ArticleRecord {
            id: a
                .id
                .filter(|s| is_strict_status_id(s))
                .unwrap_or_else(|| fx.id.clone()),
            title,
            preview_text: a.preview_text.unwrap_or_default(),
            markdown,
            created_at: a.created_at,
            modified_at: a.modified_at,
        })
    } else {
        None
    };

    let replying_to_status = fx.replying_to_status.filter(|s| is_strict_status_id(s));

    let mut rec = TweetRecord {
        id: fx.id,
        url,
        author,
        created_at,
        created_timestamp,
        text,
        is_note_tweet: fx.is_note_tweet.unwrap_or(false),
        lang: fx.lang,
        likes: fx.likes.unwrap_or(0),
        retweets: fx.retweets.unwrap_or(0),
        replies: fx.replies.unwrap_or(0),
        bookmarks: fx.bookmarks.unwrap_or(0),
        quotes: fx.quotes.unwrap_or(0),
        views: fx.views,
        replying_to: fx.replying_to,
        replying_to_status,
        quote,
        article,
        category: TipCategory::General,
        signal_score: 0,
        fetched_at_epoch,
        captured_via: None,
    };

    let (cat, score) = classify_record(&rec);
    rec.category = cat;
    rec.signal_score = score;
    Ok(rec)
}

/// Pure function: deterministic classification & engineering-signal scoring.
pub fn classify_record(rec: &TweetRecord) -> (TipCategory, u32) {
    if rec.article.is_some() {
        return (TipCategory::Article, 100);
    }

    let mut hay = rec.text.to_ascii_lowercase().replace("timeline slop", " ");
    if let Some(q) = &rec.quote {
        hay.push(' ');
        hay.push_str(&q.text.to_ascii_lowercase().replace("timeline slop", " "));
    }

    let review_terms = [
        "invariant",
        "property test",
        "lint",
        "guardrail",
        "inverted pyramid",
        "code review",
        "slop",
        "unstructured",
        "ablation",
        "dead code",
        "type system",
        "compiler",
        "formal",
        "counterexample",
        "static analysis",
        "ci ",
        "test",
        "refactor",
        "rewrite",
        "counting prs",
        "mechanical checks",
        "delete half",
        "shift left",
        "bug duty",
        "software testing and verification",
    ];
    let prompt_terms = [
        "prompt",
        "empirical",
        "delusional",
        "eval",
        "evals",
        "rageprompt",
        "agents.md",
        "claude.md",
        "skill",
        "skills",
        "context window",
        "ablation",
    ];
    let workflow_terms = [
        "agent",
        "pstack",
        "harness",
        "loop",
        "verify",
        "verification",
        "parallel",
        "software factory",
        "grok",
        "cursor",
        "claude",
        "codex",
        "automate",
        "automation",
        "shipping",
        "2,500",
        "2000 prs",
        "aie talk",
        "deepcoding",
        "vibecoding",
        "supervis",
        "understand it deeply",
        "high output management",
        "worktree",
        "plan mode",
        "auto mode",
        "subagent",
        "/simplify",
        "/checkup",
        "/batch",
        "routines",
        "code-simplifier",
    ];
    let lexicon_terms = [
        "learn new words",
        "learn more words",
        "diegetic ui",
        "coyote time",
        "hitstop",
        "linearizability",
        "vacuously true",
        "information scent",
        "perceived latency",
        "liveness",
        "deadlock freedom",
    ];

    let hits = |terms: &[&str]| -> u32 {
        terms
            .iter()
            .filter(|t| hay.contains(**t))
            .count()
            .try_into()
            .unwrap_or(0)
    };

    let review_h = hits(&review_terms);
    let prompt_h = hits(&prompt_terms);
    let workflow_h = hits(&workflow_terms);
    let lexicon_h = hits(&lexicon_terms);
    let total_kw = review_h + prompt_h + workflow_h + lexicon_h;

    let mut score: u32 = total_kw.saturating_mul(3);
    if rec.is_note_tweet || rec.text.len() >= 280 {
        score = score.saturating_add(4);
    } else if rec.text.len() >= 140 {
        score = score.saturating_add(2);
    }
    if rec.likes >= 500 || rec.bookmarks >= 200 {
        score = score.saturating_add(4);
    } else if rec.likes >= 50 || rec.bookmarks >= 20 {
        score = score.saturating_add(2);
    } else if rec.likes >= 10 {
        score = score.saturating_add(1);
    }

    let category = if lexicon_h >= 2 || (lexicon_h == 1 && total_kw == 1) {
        TipCategory::Lexicon
    } else if total_kw == 0 {
        TipCategory::General
    } else if rec.replying_to.is_some()
        && rec.replying_to.as_deref() != Some("poteto")
        && total_kw <= 2
    {
        TipCategory::ReplyTip
    } else if review_h >= prompt_h && review_h >= workflow_h && review_h > 0 {
        TipCategory::ReviewGuardrail
    } else if prompt_h >= workflow_h && prompt_h > 0 {
        TipCategory::Prompting
    } else if workflow_h > 0 {
        TipCategory::AgentWorkflow
    } else {
        TipCategory::General
    };

    (category, score)
}

pub fn format_utc_date(ts: i64) -> String {
    if ts <= 0 {
        return "unknown-date".to_string();
    }
    Utc.timestamp_opt(ts, 0)
        .single()
        .map(|dt| dt.format("%Y-%m-%d").to_string())
        .unwrap_or_else(|| "unknown-date".to_string())
}

pub fn slugify(input: &str) -> String {
    let mut slug = String::new();
    let mut prev_dash = false;
    for ch in input.chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash && !slug.is_empty() {
            slug.push('-');
            prev_dash = true;
        }
        if slug.len() >= 48 {
            break;
        }
    }
    slug.trim_matches('-').to_string()
}

/// Merge records strictly keyed by canonical status ID string, sorting numerically descending.
/// Never downgrades an existing record with an article body into an article-less record.
pub fn merge_records(existing: Vec<TweetRecord>, incoming: Vec<TweetRecord>) -> Vec<TweetRecord> {
    let mut map: BTreeMap<(u128, String), TweetRecord> = BTreeMap::new();
    for rec in existing.into_iter().chain(incoming) {
        if !is_strict_status_id(&rec.id) {
            continue;
        }
        let Ok(num) = rec.id.parse::<u128>() else {
            continue;
        };
        let key = (num, rec.id.clone());
        match map.get(&key) {
            Some(prev) if prev.article.is_some() && rec.article.is_none() => {
                // Preserve richer existing article record rather than downgrading.
            }
            _ => {
                map.insert(key, rec);
            }
        }
    }
    map.into_values().rev().collect()
}
