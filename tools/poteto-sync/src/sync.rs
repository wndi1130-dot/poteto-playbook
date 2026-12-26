#![forbid(unsafe_code)]

use crate::model::{
    extract_status_id, fxtwitter_profile_url, fxtwitter_status_base, is_strict_status_id,
    merge_records, normalize_fx_tweet, normalize_handle, parse_syndication_ids, should_skip_by_ttl,
    syndication_url, FxProfileResponse, FxStatusResponse, SyncError, SyncReport, SyncState,
    SyncStatus, TweetRecord, MAX_HTTP_RESPONSE_BYTES,
};
use crate::storage::{
    load_state, load_tweets, save_articles, save_state, save_tweets, validate_external_output_path,
    write_latest_tips_md_for_handle, CorpusLock,
};
use std::collections::{HashSet, VecDeque};
use std::io::Read;
use std::path::Path;
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub struct HttpResponse {
    pub status: u16,
    pub body: String,
    pub retry_after_secs: Option<u64>,
}

pub trait HttpClient {
    fn get(&self, url: &str) -> Result<HttpResponse, SyncError>;
}

pub trait Clock {
    fn now_epoch(&self) -> i64;
    fn sleep_ms(&self, ms: u64);
}

pub struct SystemClock;

impl Clock for SystemClock {
    fn now_epoch(&self) -> i64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0)
    }

    fn sleep_ms(&self, ms: u64) {
        if ms > 0 {
            thread::sleep(Duration::from_millis(ms));
        }
    }
}

pub struct ReqwestHttpClient {
    client: reqwest::blocking::Client,
}

impl ReqwestHttpClient {
    pub fn new() -> Result<Self, SyncError> {
        let client = reqwest::blocking::Client::builder()
            .connect_timeout(Duration::from_secs(10))
            .timeout(Duration::from_secs(20))
            .user_agent("poteto-sync/0.1 (+https://github.com/wndi1130-dot/poteto-playbook)")
            .build()
            .map_err(|e| SyncError::Http {
                url: "client_init".to_string(),
                status: None,
                message: e.to_string(),
            })?;
        Ok(Self { client })
    }
}

impl HttpClient for ReqwestHttpClient {
    fn get(&self, url: &str) -> Result<HttpResponse, SyncError> {
        let resp = self.client.get(url).send().map_err(|e| SyncError::Http {
            url: url.to_string(),
            status: e.status().map(|s| s.as_u16()),
            message: e.to_string(),
        })?;
        let status = resp.status().as_u16();
        let retry_after_secs = resp
            .headers()
            .get("retry-after")
            .and_then(|v| v.to_str().ok())
            .and_then(|s| s.trim().parse::<u64>().ok());

        if let Some(len) = resp.content_length() {
            if len > MAX_HTTP_RESPONSE_BYTES {
                return Err(SyncError::Http {
                    url: url.to_string(),
                    status: Some(status),
                    message: format!(
                        "Response Content-Length {len} exceeds cap {MAX_HTTP_RESPONSE_BYTES}"
                    ),
                });
            }
        }

        let mut buf = Vec::new();
        let mut limited = resp.take(MAX_HTTP_RESPONSE_BYTES + 1);
        limited.read_to_end(&mut buf).map_err(|e| SyncError::Http {
            url: url.to_string(),
            status: Some(status),
            message: e.to_string(),
        })?;
        if (buf.len() as u64) > MAX_HTTP_RESPONSE_BYTES {
            return Err(SyncError::Http {
                url: url.to_string(),
                status: Some(status),
                message: format!("Response body exceeded cap {MAX_HTTP_RESPONSE_BYTES} bytes"),
            });
        }
        let body = String::from_utf8_lossy(&buf).into_owned();
        Ok(HttpResponse {
            status,
            body,
            retry_after_secs,
        })
    }
}

fn fetch_with_retry<H: HttpClient, C: Clock>(
    http: &H,
    clock: &C,
    url: &str,
) -> Result<HttpResponse, SyncError> {
    let mut attempt = 0u32;
    loop {
        let resp = http.get(url)?;
        if resp.status == 429 {
            let requested_wait = resp.retry_after_secs.unwrap_or(5);
            // If the server asks to wait > 30s, respect it by returning RateLimited immediately
            // rather than violating Retry-After with an early retry.
            if requested_wait > 30 || attempt >= 2 {
                return Err(SyncError::RateLimited {
                    url: url.to_string(),
                    retry_after_secs: requested_wait,
                });
            }
            clock.sleep_ms(requested_wait.saturating_mul(1000));
            attempt += 1;
            continue;
        }
        if resp.status >= 500 && attempt < 2 {
            clock.sleep_ms(1000u64.saturating_mul(u64::from(attempt + 1)));
            attempt += 1;
            continue;
        }
        return Ok(resp);
    }
}

fn fetch_handle_tweet<H: HttpClient, C: Clock>(
    http: &H,
    clock: &C,
    handle: &str,
    id: &str,
) -> Result<Option<TweetRecord>, SyncError> {
    if !is_strict_status_id(id) {
        return Err(SyncError::InvalidArgument(format!(
            "Non-canonical status id: {id}"
        )));
    }
    let url = format!("{}/{id}", fxtwitter_status_base(handle));
    let resp = fetch_with_retry(http, clock, &url)?;
    if resp.status == 404 || resp.status == 410 {
        return Ok(None);
    }
    if resp.status != 200 {
        return Err(SyncError::Http {
            url,
            status: Some(resp.status),
            message: resp.body.chars().take(200).collect(),
        });
    }
    if (resp.body.len() as u64) > MAX_HTTP_RESPONSE_BYTES {
        return Err(SyncError::Http {
            url,
            status: Some(200),
            message: format!("Response body exceeded cap {MAX_HTTP_RESPONSE_BYTES} bytes"),
        });
    }
    let parsed: FxStatusResponse = serde_json::from_str(&resp.body)?;
    match parsed.code {
        Some(404) | Some(410) => return Ok(None),
        Some(429) => {
            return Err(SyncError::RateLimited {
                url,
                retry_after_secs: 60,
            })
        }
        Some(code) if code != 200 => {
            return Err(SyncError::Http {
                url,
                status: Some(code),
                message: format!("Application-level error code {code}"),
            })
        }
        _ => {}
    }
    let Some(fx) = parsed.tweet else {
        return Ok(None);
    };
    let rec = normalize_fx_tweet(fx, id, clock.now_epoch())?;
    if !rec.author.eq_ignore_ascii_case(handle) {
        return Ok(None);
    }
    Ok(Some(rec))
}

fn fetch_profile_tweet_count<H: HttpClient, C: Clock>(
    http: &H,
    clock: &C,
    handle: &str,
) -> Option<u64> {
    let url = fxtwitter_profile_url(handle);
    let resp = fetch_with_retry(http, clock, &url).ok()?;
    if resp.status != 200 {
        return None;
    }
    let parsed: FxProfileResponse = serde_json::from_str(&resp.body).ok()?;
    let user = parsed.user?;
    if !user
        .screen_name
        .as_deref()
        .map(|s| s.eq_ignore_ascii_case(handle))
        .unwrap_or(false)
    {
        return None;
    }
    user.tweets
}

/// Collect any missing self-quotes or self-reply parents referenced by already-saved records.
/// Makes self-link discovery self-healing across crashes and 429 interruptions without separate queue state.
fn collect_missing_self_links(
    records: &[TweetRecord],
    known: &HashSet<String>,
    handle: &str,
) -> Vec<String> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for rec in records {
        if let Some(q) = &rec.quote {
            if q.author.eq_ignore_ascii_case(handle)
                && is_strict_status_id(&q.id)
                && !known.contains(&q.id)
                && seen.insert(q.id.clone())
            {
                out.push(q.id.clone());
            }
        }
        if rec
            .replying_to
            .as_deref()
            .map(|u| u.eq_ignore_ascii_case(handle))
            .unwrap_or(false)
        {
            if let Some(parent) = &rec.replying_to_status {
                if is_strict_status_id(parent)
                    && !known.contains(parent)
                    && seen.insert(parent.clone())
                {
                    out.push(parent.clone());
                }
            }
        }
    }
    out
}

pub struct SyncOptions<'a> {
    pub corpus_dir: &'a Path,
    pub latest_md: Option<&'a Path>,
    pub ttl_hours: u64,
    pub stale_hours: u64,
    pub force: bool,
    pub max_new: usize,
    pub delay_ms: u64,
}

fn stale_reason(records: &[TweetRecord], added: usize, now: i64, hours: u64) -> Option<String> {
    if added != 0 {
        return None;
    }
    let newest = records.iter().max_by_key(|r| r.created_timestamp)?;
    let age = i128::from(now) - i128::from(newest.created_timestamp);
    (age > i128::from(hours) * 3600).then(|| {
        format!("No new posts; newest post {} is {age}s old, exceeding {hours}h. Discovery may be stale.", newest.id)
    })
}

pub fn run_sync<H: HttpClient, C: Clock>(
    http: &H,
    clock: &C,
    opts: &SyncOptions<'_>,
) -> Result<SyncReport, SyncError> {
    run_sync_for_handle(http, clock, opts, "poteto")
}

pub fn run_sync_for_handle<H: HttpClient, C: Clock>(
    http: &H,
    clock: &C,
    opts: &SyncOptions<'_>,
    raw_handle: &str,
) -> Result<SyncReport, SyncError> {
    let handle = normalize_handle(raw_handle)?;
    let syn_url = syndication_url(&handle);
    if let Some(latest_md) = opts.latest_md {
        validate_external_output_path(opts.corpus_dir, latest_md)?;
    }
    let now = clock.now_epoch();
    let lock = CorpusLock::acquire(opts.corpus_dir, now)?;
    let existing = load_tweets(opts.corpus_dir)?;
    let mut state = load_state(opts.corpus_dir)?;

    let existing_articles = existing.iter().filter(|r| r.article.is_some()).count();
    let state_consistent = !existing.is_empty()
        && state.total_records == existing.len()
        && state.total_articles == existing_articles;

    if state_consistent
        && state.status == SyncStatus::Synced
        && should_skip_by_ttl(state.last_success_epoch, now, opts.ttl_hours, opts.force)
        && stale_reason(&existing, state.last_new_count, now, opts.stale_hours).is_none()
    {
        return Ok(SyncReport {
            status: SyncStatus::CachedFresh,
            skipped_by_ttl: true,
            discovered_ids: 0,
            newly_hydrated: 0,
            failed_ids: 0,
            total_records: existing.len(),
            total_articles: existing_articles,
            newest_id: existing.first().map(|r| r.id.clone()),
            profile_tweet_count: state.profile_tweet_count,
            message: format!(
                "Fresh within TTL ({}h); skipped network fetch",
                opts.ttl_hours
            ),
        });
    }

    state.last_attempt_epoch = Some(now);
    let syn_resp = match fetch_with_retry(http, clock, &syn_url) {
        Ok(r) if r.status == 200 => r,
        Ok(r) => {
            let msg = format!("Syndication HTTP {}", r.status);
            state.status = SyncStatus::OfflineDegraded;
            state.last_error = Some(msg.clone());
            save_state(opts.corpus_dir, &state)?;
            return Ok(SyncReport {
                status: SyncStatus::OfflineDegraded,
                skipped_by_ttl: false,
                discovered_ids: 0,
                newly_hydrated: 0,
                failed_ids: 0,
                total_records: existing.len(),
                total_articles: existing_articles,
                newest_id: existing.first().map(|r| r.id.clone()),
                profile_tweet_count: state.profile_tweet_count,
                message: format!("Degraded (kept cached corpus): {msg}"),
            });
        }
        Err(SyncError::RateLimited {
            retry_after_secs, ..
        }) => {
            let msg = format!("Rate limited; retry after {retry_after_secs}s");
            state.status = SyncStatus::RateLimited;
            state.last_error = Some(msg.clone());
            save_state(opts.corpus_dir, &state)?;
            return Ok(SyncReport {
                status: SyncStatus::RateLimited,
                skipped_by_ttl: false,
                discovered_ids: 0,
                newly_hydrated: 0,
                failed_ids: 0,
                total_records: existing.len(),
                total_articles: existing_articles,
                newest_id: existing.first().map(|r| r.id.clone()),
                profile_tweet_count: state.profile_tweet_count,
                message: msg,
            });
        }
        Err(e) => {
            let msg = e.to_string();
            state.status = SyncStatus::OfflineDegraded;
            state.last_error = Some(msg.clone());
            save_state(opts.corpus_dir, &state)?;
            return Ok(SyncReport {
                status: SyncStatus::OfflineDegraded,
                skipped_by_ttl: false,
                discovered_ids: 0,
                newly_hydrated: 0,
                failed_ids: 0,
                total_records: existing.len(),
                total_articles: existing_articles,
                newest_id: existing.first().map(|r| r.id.clone()),
                profile_tweet_count: state.profile_tweet_count,
                message: format!("Offline/degraded (kept cached corpus): {msg}"),
            });
        }
    };

    let discovered = parse_syndication_ids(&syn_resp.body, &handle)?;
    let known: HashSet<String> = existing.iter().map(|r| r.id.clone()).collect();
    let mut visited: HashSet<String> = known.clone();
    let mut queue: VecDeque<String> = VecDeque::new();
    let mut queued: HashSet<String> = HashSet::new();

    for id in &discovered {
        if !known.contains(id) && queued.insert(id.clone()) {
            queue.push_back(id.clone());
        }
    }
    // Self-heal any previously interrupted self-links from existing records.
    for id in collect_missing_self_links(&existing, &known, &handle) {
        if queued.insert(id.clone()) {
            queue.push_back(id);
        }
    }

    let mut incoming: Vec<TweetRecord> = Vec::new();
    let mut failed_ids = 0usize;
    let mut not_found_ids = 0usize;
    let mut hit_rate_limit = false;
    let mut attempted = 0usize;

    while let Some(id) = queue.pop_front() {
        // Hard cap on hydrated records per sync run (including chased self-links).
        if incoming.len() >= opts.max_new || attempted >= opts.max_new.saturating_mul(2).max(1) {
            break;
        }
        if !visited.insert(id.clone()) {
            continue;
        }
        if attempted > 0 {
            clock.sleep_ms(opts.delay_ms);
        }
        attempted += 1;
        if attempted.is_multiple_of(20) {
            let _ = lock.heartbeat(clock.now_epoch());
        }
        match fetch_handle_tweet(http, clock, &handle, &id) {
            Ok(Some(rec)) => {
                if incoming.len() + 1 < opts.max_new {
                    if let Some(q) = &rec.quote {
                        if q.author.eq_ignore_ascii_case(&handle)
                            && is_strict_status_id(&q.id)
                            && !visited.contains(&q.id)
                            && queued.insert(q.id.clone())
                        {
                            queue.push_back(q.id.clone());
                        }
                    }
                    if rec
                        .replying_to
                        .as_deref()
                        .map(|u| u.eq_ignore_ascii_case(&handle))
                        .unwrap_or(false)
                    {
                        if let Some(parent) = &rec.replying_to_status {
                            if is_strict_status_id(parent)
                                && !visited.contains(parent)
                                && queued.insert(parent.clone())
                            {
                                queue.push_back(parent.clone());
                            }
                        }
                    }
                }
                incoming.push(rec);
            }
            Ok(None) => {
                not_found_ids += 1;
            }
            Err(SyncError::RateLimited { .. }) => {
                hit_rate_limit = true;
                failed_ids += 1;
                break;
            }
            Err(_) => {
                failed_ids += 1;
            }
        }
    }

    let truncated_remaining = queue.len();
    let newly_hydrated = incoming.len();
    let merged = merge_records(existing, incoming);
    save_tweets(opts.corpus_dir, &merged)?;
    let total_articles = save_articles(opts.corpus_dir, &merged)?;
    if let Some(latest_md) = opts.latest_md {
        write_latest_tips_md_for_handle(latest_md, &merged, now, 35, &handle)?;
    }

    let profile_count = if hit_rate_limit {
        None
    } else {
        fetch_profile_tweet_count(http, clock, &handle)
    };

    let all_new_failed = attempted > 0 && newly_hydrated == 0 && failed_ids > 0;
    let all_new_missing =
        attempted > 0 && newly_hydrated == 0 && failed_ids == 0 && not_found_ids > 0;
    let stale = stale_reason(&merged, newly_hydrated, now, opts.stale_hours);
    let status = if hit_rate_limit {
        SyncStatus::RateLimited
    } else if all_new_failed {
        SyncStatus::OfflineDegraded
    } else if all_new_missing || stale.is_some() {
        SyncStatus::StaleSuspected
    } else {
        SyncStatus::Synced
    };
    let last_success_epoch = if status == SyncStatus::Synced {
        Some(now)
    } else {
        state.last_success_epoch
    };
    let last_error = if hit_rate_limit {
        Some("Hit HTTP 429 during hydration; partial progress saved".to_string())
    } else if all_new_failed {
        Some(format!(
            "All {failed_ids} hydration attempts failed; keeping prior last_success_epoch"
        ))
    } else if all_new_missing {
        Some(format!(
            "All {not_found_ids} attempted item(s) returned 404/missing; keeping prior last_success_epoch"
        ))
    } else {
        let mut notes = Vec::new();
        if failed_ids > 0 {
            notes.push(format!(
                "{failed_ids} item(s) failed during sync; {newly_hydrated} succeeded"
            ));
        }
        if truncated_remaining > 0 {
            notes.push(format!(
                "Truncated by max_new={}: {truncated_remaining} queued item(s) deferred to next sync",
                opts.max_new
            ));
        }
        if let Some(s) = stale {
            notes.push(s);
        }
        if notes.is_empty() {
            None
        } else {
            Some(notes.join("; "))
        }
    };

    state = SyncState {
        status,
        last_attempt_epoch: Some(now),
        last_success_epoch,
        newest_id: merged.first().map(|r| r.id.clone()),
        total_records: merged.len(),
        total_articles,
        profile_tweet_count: profile_count.or(state.profile_tweet_count),
        last_new_count: newly_hydrated,
        last_error,
    };
    save_state(opts.corpus_dir, &state)?;

    Ok(SyncReport {
        status,
        skipped_by_ttl: false,
        discovered_ids: discovered.len(),
        newly_hydrated,
        failed_ids,
        total_records: merged.len(),
        total_articles,
        newest_id: state.newest_id,
        profile_tweet_count: state.profile_tweet_count,
        message: format!(
            "Sync {:?}: discovered={} newly_hydrated={} failed={} total={}{}",
            status,
            discovered.len(),
            newly_hydrated,
            failed_ids,
            merged.len(),
            state
                .last_error
                .map(|reason| format!(" — {reason}"))
                .unwrap_or_default()
        ),
    })
}

pub struct HydrateOptions<'a> {
    pub corpus_dir: &'a Path,
    pub raw_ids: &'a [String],
    pub latest_md: Option<&'a Path>,
    pub delay_ms: u64,
    pub limit: Option<usize>,
    pub chase_self_links: bool,
}

pub fn run_hydrate<H: HttpClient, C: Clock>(
    http: &H,
    clock: &C,
    opts: &HydrateOptions<'_>,
) -> Result<SyncReport, SyncError> {
    run_hydrate_for_handle(http, clock, opts, "poteto")
}

pub fn run_hydrate_for_handle<H: HttpClient, C: Clock>(
    http: &H,
    clock: &C,
    opts: &HydrateOptions<'_>,
    raw_handle: &str,
) -> Result<SyncReport, SyncError> {
    let handle = normalize_handle(raw_handle)?;
    if let Some(latest_md) = opts.latest_md {
        validate_external_output_path(opts.corpus_dir, latest_md)?;
    }
    let now = clock.now_epoch();
    let lock = CorpusLock::acquire(opts.corpus_dir, now)?;
    let mut records = load_tweets(opts.corpus_dir)?;
    let prev_state = load_state(opts.corpus_dir)?;
    let mut known: HashSet<String> = records.iter().map(|r| r.id.clone()).collect();

    let mut queue: VecDeque<String> = VecDeque::new();
    let mut queued: HashSet<String> = HashSet::new();
    for line in opts.raw_ids {
        if let Some(id) = extract_status_id(line) {
            if !known.contains(&id) && queued.insert(id.clone()) {
                queue.push_back(id);
            }
        }
    }
    if opts.chase_self_links {
        for id in collect_missing_self_links(&records, &known, &handle) {
            if queued.insert(id.clone()) {
                queue.push_back(id);
            }
        }
    }

    let discovered_ids = queue.len();
    let max_requests = opts.limit.unwrap_or(2000).max(discovered_ids);
    let mut newly_hydrated = 0usize;
    let mut failed_ids = 0usize;
    let mut attempted = 0usize;
    let mut batch: Vec<TweetRecord> = Vec::new();
    let mut hit_rate_limit = false;

    while let Some(id) = queue.pop_front() {
        if let Some(max) = opts.limit {
            if newly_hydrated >= max {
                break;
            }
        }
        if attempted >= max_requests {
            break;
        }
        if attempted > 0 {
            clock.sleep_ms(opts.delay_ms);
        }
        attempted += 1;
        match fetch_handle_tweet(http, clock, &handle, &id) {
            Ok(Some(rec)) => {
                if opts.chase_self_links {
                    if let Some(q) = &rec.quote {
                        if q.author.eq_ignore_ascii_case(&handle)
                            && is_strict_status_id(&q.id)
                            && !known.contains(&q.id)
                            && queued.insert(q.id.clone())
                        {
                            queue.push_back(q.id.clone());
                        }
                    }
                    if rec
                        .replying_to
                        .as_deref()
                        .map(|u| u.eq_ignore_ascii_case(&handle))
                        .unwrap_or(false)
                    {
                        if let Some(parent) = &rec.replying_to_status {
                            if is_strict_status_id(parent)
                                && !known.contains(parent)
                                && queued.insert(parent.clone())
                            {
                                queue.push_back(parent.clone());
                            }
                        }
                    }
                }
                known.insert(rec.id.clone());
                batch.push(rec);
                newly_hydrated += 1;

                // Checkpoint every 25 records and refresh lock heartbeat.
                if batch.len() >= 25 {
                    records = merge_records(records, std::mem::take(&mut batch));
                    save_tweets(opts.corpus_dir, &records)?;
                    let _ = lock.heartbeat(clock.now_epoch());
                }
            }
            Ok(None) => {}
            Err(SyncError::RateLimited { .. }) => {
                hit_rate_limit = true;
                failed_ids += 1;
                break;
            }
            Err(_) => {
                failed_ids += 1;
            }
        }
    }

    if !batch.is_empty() {
        records = merge_records(records, batch);
        save_tweets(opts.corpus_dir, &records)?;
    }

    let total_articles = save_articles(opts.corpus_dir, &records)?;
    if let Some(latest_md) = opts.latest_md {
        write_latest_tips_md_for_handle(latest_md, &records, now, 35, &handle)?;
    }
    let profile_count = if hit_rate_limit {
        None
    } else {
        fetch_profile_tweet_count(http, clock, &handle)
    };
    let status = if hit_rate_limit {
        SyncStatus::RateLimited
    } else {
        SyncStatus::Hydrated
    };
    // Never overwrite `last_success_epoch` from `hydrate` — reserve it strictly for `sync` TTL!
    let state = SyncState {
        status,
        last_attempt_epoch: Some(now),
        last_success_epoch: prev_state.last_success_epoch,
        newest_id: records.first().map(|r| r.id.clone()),
        total_records: records.len(),
        total_articles,
        profile_tweet_count: profile_count.or(prev_state.profile_tweet_count),
        last_new_count: newly_hydrated,
        last_error: if hit_rate_limit {
            Some("Rate limited during hydration; checkpoint saved".to_string())
        } else if failed_ids > 0 {
            Some(format!("{failed_ids} item(s) failed during hydration"))
        } else {
            None
        },
    };
    save_state(opts.corpus_dir, &state)?;

    Ok(SyncReport {
        status,
        skipped_by_ttl: false,
        discovered_ids,
        newly_hydrated,
        failed_ids,
        total_records: records.len(),
        total_articles,
        newest_id: state.newest_id,
        profile_tweet_count: state.profile_tweet_count,
        message: format!(
            "Hydrated: queued={} newly_hydrated={} failed={} total={} articles={}",
            discovered_ids,
            newly_hydrated,
            failed_ids,
            records.len(),
            total_articles
        ),
    })
}
