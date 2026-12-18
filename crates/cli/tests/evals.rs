//! Deterministic eval suite (ROADMAP 2.12) and opt-in live model quality eval.
//!
//! Every task in `evals/tasks/*.json` describes a workspace, a replayed model
//! script (cassette `calls`) and success criteria. The suite drives the real
//! `dshr run` binary, so tools, approvals, the agent loop and the journal are
//! exercised end to end without network access.
//!
//! `evals/live/tasks/*.json` carries tasks for the opt-in live suite: the same
//! idea, but the real DeepSeek Flash model is called and answer quality is
//! graded by deterministic checks. The live test is ignored by default and
//! needs `DEEPSEEK_API_KEY` or `DSH_DEEPSEEK_TOKEN`; see `evals/README.md`.
//!
//! Reports: `target/evals/report.json` (override with `DSHR_EVAL_REPORT`) and
//! `target/evals/live-report.json` (override with `DSHR_LIVE_EVAL_REPORT`).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use assert_cmd::Command;
use serde_json::{Map, Value, json};

const MODEL: &str = "deepseek-flash";
const LIVE_CATEGORIES: [&str; 7] = [
    "answer",
    "reasoning",
    "instruction",
    "grounding",
    "language",
    "tool-use",
    "multi-step",
];

struct Expect {
    stdout_contains: Vec<String>,
    stdout_not_contains: Vec<String>,
    stdout_matches: Vec<String>,
    files_contain: Vec<(String, String)>,
    files_absent: Vec<String>,
    tools_used: Vec<String>,
    tool_errors_max: Option<u64>,
    steps_max: u64,
    tool_calls_max: u64,
}

struct Task {
    id: String,
    category: String,
    title: String,
    prompt: String,
    files: Vec<(String, String)>,
    calls: Option<Vec<Value>>,
    tokens_max: Option<u64>,
    expect: Expect,
}

struct Run {
    steps: u64,
    tool_calls: u64,
    input_tokens: u64,
    output_tokens: u64,
    elapsed_ms: u128,
    text: String,
}

struct Report {
    id: String,
    title: String,
    ok: bool,
    failures: Vec<String>,
    steps: u64,
    tool_calls: u64,
    tokens: u64,
    elapsed_ms: u128,
}

fn string_list(value: Option<&Value>) -> Vec<String> {
    value
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

fn file_map(value: Option<&Value>) -> Vec<(String, String)> {
    value
        .and_then(Value::as_object)
        .map(|map| {
            map.iter()
                .filter_map(|(path, content)| {
                    content
                        .as_str()
                        .map(|content| (path.clone(), content.to_owned()))
                })
                .collect()
        })
        .unwrap_or_default()
}

fn task_from_json(value: &Value) -> Task {
    let expect = &value["expect"];
    Task {
        id: value["id"].as_str().expect("task id").to_owned(),
        category: value["category"].as_str().unwrap_or("other").to_owned(),
        title: value["title"].as_str().unwrap_or_default().to_owned(),
        prompt: value["prompt"].as_str().expect("task prompt").to_owned(),
        files: file_map(value.get("files")),
        calls: value.get("calls").and_then(Value::as_array).cloned(),
        tokens_max: expect.get("tokens_max").and_then(Value::as_u64),
        expect: Expect {
            stdout_contains: string_list(expect.get("stdout_contains")),
            stdout_not_contains: string_list(expect.get("stdout_not_contains")),
            stdout_matches: string_list(expect.get("stdout_matches")),
            files_contain: file_map(expect.get("files_contain")),
            files_absent: string_list(expect.get("files_absent")),
            tools_used: string_list(expect.get("tools_used")),
            tool_errors_max: expect.get("tool_errors_max").and_then(Value::as_u64),
            steps_max: expect["steps_max"].as_u64().unwrap_or(4),
            tool_calls_max: expect["tool_calls_max"].as_u64().unwrap_or(4),
        },
    }
}

fn load_tasks_from(dir: &Path) -> Vec<Task> {
    let mut paths: Vec<PathBuf> = fs::read_dir(dir)
        .unwrap_or_else(|error| panic!("read {}: {error}", dir.display()))
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
        .collect();
    paths.sort();
    paths
        .iter()
        .map(|path| {
            let text = fs::read_to_string(path).expect("read task");
            let value: Value = serde_json::from_str(&text)
                .unwrap_or_else(|error| panic!("parse {}: {error}", path.display()));
            task_from_json(&value)
        })
        .collect()
}

fn load_tasks() -> Vec<Task> {
    load_tasks_from(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../evals/tasks"))
}

fn load_live_tasks() -> Vec<Task> {
    load_tasks_from(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../evals/live/tasks"))
}

/// Reject absolute paths and `..` components so a task cannot write outside
/// its private temp workspace.
fn confined(root: &Path, relative: &str) -> PathBuf {
    let candidate = Path::new(relative);
    assert!(
        candidate
            .components()
            .all(|component| matches!(component, Component::Normal(_))),
        "task path must stay inside the workspace: {relative}"
    );
    root.join(candidate)
}

/// First 200 characters, for failure messages that should stay readable.
fn preview(text: &str) -> String {
    let trimmed = text.trim();
    let mut end = trimmed.len().min(200);
    while !trimmed.is_char_boundary(end) {
        end -= 1;
    }
    format!(
        "{}{}",
        &trimmed[..end],
        if trimmed.len() > 200 { "…" } else { "" }
    )
}

fn run_task(task: &Task) -> Result<Run, String> {
    let home = tempfile::tempdir().map_err(|error| format!("home tempdir: {error}"))?;
    let project = tempfile::tempdir().map_err(|error| format!("project tempdir: {error}"))?;

    for (path, content) in &task.files {
        let target = confined(project.path(), path);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|error| format!("mkdir {path}: {error}"))?;
        }
        fs::write(&target, content).map_err(|error| format!("write {path}: {error}"))?;
    }

    let cassette_path = home.path().join("cassette.json");
    let calls = task.calls.as_ref().expect("cassette task must carry calls");
    let cassette = json!({ "model": MODEL, "calls": calls });
    fs::write(
        &cassette_path,
        serde_json::to_vec(&cassette).map_err(|error| format!("cassette: {error}"))?,
    )
    .map_err(|error| format!("write cassette: {error}"))?;

    let max_steps = task.expect.steps_max.to_string();
    let started = Instant::now();
    let output = Command::cargo_bin("dshr")
        .map_err(|error| format!("binary: {error}"))?
        .current_dir(project.path())
        .args([
            "--home",
            home.path().to_str().expect("home utf8"),
            "run",
            "--danger",
            "--json",
            "--cassette",
            cassette_path.to_str().expect("cassette utf8"),
            "--model",
            MODEL,
            "--max-steps",
            &max_steps,
        ])
        .arg(&task.prompt)
        .output()
        .map_err(|error| format!("spawn run: {error}"))?;
    let elapsed_ms = started.elapsed().as_millis();

    if !output.status.success() {
        return Err(format!(
            "run failed ({}): {}",
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }

    let result: Value =
        serde_json::from_slice(&output.stdout).map_err(|error| format!("parse json: {error}"))?;
    let usage = &result["usage"];
    let run = Run {
        steps: result["steps"].as_u64().unwrap_or_default(),
        tool_calls: result["tool_calls"].as_u64().unwrap_or_default(),
        input_tokens: usage["input_tokens"].as_u64().unwrap_or_default(),
        output_tokens: usage["output_tokens"].as_u64().unwrap_or_default(),
        elapsed_ms,
        text: result["text"].as_str().unwrap_or_default().to_owned(),
    };

    let mut failures = Vec::new();
    for needle in &task.expect.stdout_contains {
        if !run.text.contains(needle.as_str()) {
            failures.push(format!("stdout missing {needle:?} in {:?}", run.text));
        }
    }
    for needle in &task.expect.stdout_not_contains {
        if run.text.contains(needle.as_str()) {
            failures.push(format!(
                "stdout must not contain {needle:?} in {:?}",
                run.text
            ));
        }
    }
    for pattern in &task.expect.stdout_matches {
        match regex::Regex::new(pattern) {
            Ok(regex) if regex.is_match(&run.text) => {}
            Ok(_) => failures.push(format!(
                "stdout does not match {pattern:?} in {:?}",
                run.text
            )),
            Err(error) => failures.push(format!("invalid regex {pattern:?}: {error}")),
        }
    }
    for (path, needle) in &task.expect.files_contain {
        let target = confined(project.path(), path);
        match fs::read_to_string(&target) {
            Ok(content) if content.contains(needle.as_str()) => {}
            Ok(content) => failures.push(format!("{path} missing {needle:?} in {content:?}")),
            Err(error) => failures.push(format!("{path} unreadable: {error}")),
        }
    }
    for path in &task.expect.files_absent {
        if confined(project.path(), path).exists() {
            failures.push(format!("{path} should not exist"));
        }
    }
    if run.steps > task.expect.steps_max {
        failures.push(format!("steps {} > {}", run.steps, task.expect.steps_max));
    }
    if run.tool_calls > task.expect.tool_calls_max {
        failures.push(format!(
            "tool calls {} > {}",
            run.tool_calls, task.expect.tool_calls_max
        ));
    }
    let tokens = run.input_tokens + run.output_tokens;
    let tokens_max = task.tokens_max.unwrap_or(10_000);
    if tokens > tokens_max {
        failures.push(format!("tokens {tokens} > {tokens_max}"));
    }

    if failures.is_empty() {
        Ok(run)
    } else {
        Err(failures.join("; "))
    }
}

#[derive(Default, Clone)]
struct AttemptMetrics {
    steps: u64,
    tool_calls: u64,
    input_tokens: u64,
    output_tokens: u64,
    cache_creation_input_tokens: u64,
    cache_read_input_tokens: u64,
    tool_errors: u64,
    assistant_messages: u64,
    assistant_attempts: u64,
    tools_used: Vec<String>,
    turn_end: Option<String>,
    max_tokens_stop: bool,
}

impl AttemptMetrics {
    fn add_assign(&mut self, other: &Self) {
        self.steps += other.steps;
        self.tool_calls += other.tool_calls;
        self.input_tokens += other.input_tokens;
        self.output_tokens += other.output_tokens;
        self.cache_creation_input_tokens += other.cache_creation_input_tokens;
        self.cache_read_input_tokens += other.cache_read_input_tokens;
        self.tool_errors += other.tool_errors;
        self.assistant_messages += other.assistant_messages;
        self.assistant_attempts += other.assistant_attempts;
        self.tools_used.extend(other.tools_used.iter().cloned());
    }
}

struct LiveAttempt {
    ok: bool,
    failures: Vec<(String, String)>,
    metrics: AttemptMetrics,
    measured: bool,
    elapsed_ms: u128,
}

struct LiveTaskReport {
    id: String,
    category: String,
    title: String,
    attempts: u32,
    passed: u32,
    measured: u32,
    metrics: AttemptMetrics,
    elapsed_ms: u128,
    max_steps_reached: u32,
    max_tokens_stop: u32,
    failures: Vec<String>,
}

fn rate(passed: u64, total: u64) -> f64 {
    if total == 0 {
        0.0
    } else {
        passed as f64 / total as f64
    }
}

fn avg(sum: u128, count: u32) -> f64 {
    if count == 0 {
        0.0
    } else {
        sum as f64 / f64::from(count)
    }
}

fn env_nonempty(name: &str) -> bool {
    std::env::var(name).is_ok_and(|value| !value.trim().is_empty())
}

/// Reads the session journal written under the attempt's temp home. Used for
/// tool names/errors, retries, stop reasons and the turn end reason, which the
/// `--json` result of `dshr run` does not carry.
fn session_events(home: &Path, session_id: Option<&str>) -> Vec<Value> {
    let root = home.join("sessions");
    let events_path = if let Some(id) = session_id {
        root.join(id).join("session.v1.jsonl")
    } else {
        let Ok(entries) = fs::read_dir(&root) else {
            return Vec::new();
        };
        let mut found = None;
        for entry in entries.flatten() {
            let candidate = entry.path().join("session.v1.jsonl");
            if candidate.is_file() {
                found = Some(candidate);
                break;
            }
        }
        match found {
            Some(path) => path,
            None => return Vec::new(),
        }
    };
    let Ok(text) = fs::read_to_string(events_path) else {
        return Vec::new();
    };
    text.lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .collect()
}

fn metrics_from_events(events: &[Value]) -> AttemptMetrics {
    let mut metrics = AttemptMetrics::default();
    for event in events {
        match event["type"].as_str() {
            Some("assistant_message") => {
                metrics.assistant_messages += 1;
                if event["stop_reason"].as_str() == Some("max_tokens") {
                    metrics.max_tokens_stop = true;
                }
            }
            Some("assistant_attempt") => metrics.assistant_attempts += 1,
            Some("tool_result") => {
                if let Some(name) = event["name"].as_str() {
                    metrics.tools_used.push(name.to_owned());
                }
                if event["is_error"].as_bool().unwrap_or(false) {
                    metrics.tool_errors += 1;
                }
            }
            Some("turn_end") => {
                metrics.turn_end = event["reason"].as_str().map(str::to_owned);
            }
            _ => {}
        }
    }
    metrics
}

fn run_live_attempt(
    task: &Task,
    route: &str,
    timeout: Duration,
    reasoning_effort: Option<&str>,
) -> LiveAttempt {
    let started = Instant::now();
    let home = tempfile::tempdir().expect("home tempdir");
    let project = tempfile::tempdir().expect("project tempdir");

    for (path, content) in &task.files {
        let target = confined(project.path(), path);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).expect("mkdir task file");
        }
        fs::write(&target, content).expect("write task file");
    }
    // Auto-title would add a separate LLM request before the turn, biasing
    // tokens/latency and using a second call outside the reported usage.
    let mut temp_config = String::from("session:\n  auto_title: false\n");
    if let Some(level) = reasoning_effort {
        temp_config.push_str(&format!("model:\n  reasoning_effort: {level}\n"));
    }
    fs::write(home.path().join("config.yaml"), temp_config).expect("write temp config");

    let max_steps = task.expect.steps_max.to_string();
    let output = Command::cargo_bin("dshr")
        .expect("binary")
        .current_dir(project.path())
        .args([
            "--home",
            home.path().to_str().expect("home utf8"),
            "run",
            "--danger",
            "--json",
            "--provider",
            route,
            "--model",
            MODEL,
            "--max-steps",
            &max_steps,
        ])
        .arg(&task.prompt)
        .timeout(timeout)
        .output();
    let elapsed_ms = started.elapsed().as_millis();

    let mut failures: Vec<(String, String)> = Vec::new();
    let output = match output {
        Ok(output) => output,
        Err(error) => {
            failures.push(("error".to_owned(), format!("spawn run: {error}")));
            return LiveAttempt {
                ok: false,
                failures,
                metrics: AttemptMetrics::default(),
                measured: false,
                elapsed_ms,
            };
        }
    };
    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    let parsed: Option<Value> = serde_json::from_str(&stdout).ok();
    let session_id = parsed
        .as_ref()
        .and_then(|value| value["session_id"].as_str());
    let events = session_events(home.path(), session_id);
    let mut metrics = metrics_from_events(&events);
    let measured = parsed.is_some();
    let timed_out = elapsed_ms >= timeout.as_millis() && !output.status.success();

    if let Some(result) = &parsed {
        metrics.steps = result["steps"].as_u64().unwrap_or_default();
        metrics.tool_calls = result["tool_calls"].as_u64().unwrap_or_default();
        let usage = &result["usage"];
        metrics.input_tokens = usage["input_tokens"].as_u64().unwrap_or_default();
        metrics.output_tokens = usage["output_tokens"].as_u64().unwrap_or_default();
        metrics.cache_creation_input_tokens = usage["cache_creation_input_tokens"]
            .as_u64()
            .unwrap_or_default();
        metrics.cache_read_input_tokens = usage["cache_read_input_tokens"]
            .as_u64()
            .unwrap_or_default();
        if result["model"].as_str() != Some(MODEL) {
            failures.push((
                "error".to_owned(),
                format!("unexpected model {:?}, expected {MODEL:?}", result["model"]),
            ));
        }
        if result["provider"].as_str() != Some("deepseek") {
            failures.push((
                "error".to_owned(),
                format!(
                    "unexpected provider {:?}, expected \"deepseek\"",
                    result["provider"]
                ),
            ));
        }
        if !output.status.success() {
            failures.push((
                "provider".to_owned(),
                format!(
                    "run exited {} after a result: {}",
                    output.status,
                    preview(&stderr)
                ),
            ));
        }

        let text = result["text"].as_str().unwrap_or_default().to_owned();
        for needle in &task.expect.stdout_contains {
            if !text.contains(needle.as_str()) {
                failures.push((
                    "answer".to_owned(),
                    format!("stdout missing {needle:?} in {:?}", preview(&text)),
                ));
            }
        }
        for needle in &task.expect.stdout_not_contains {
            if text.contains(needle.as_str()) {
                failures.push((
                    "grounding".to_owned(),
                    format!("stdout must not contain {needle:?} in {:?}", preview(&text)),
                ));
            }
        }
        for pattern in &task.expect.stdout_matches {
            match regex::Regex::new(pattern) {
                Ok(regex) if regex.is_match(&text) => {}
                Ok(_) => failures.push((
                    "answer".to_owned(),
                    format!("stdout does not match {pattern:?} in {:?}", preview(&text)),
                )),
                Err(error) => failures.push((
                    "error".to_owned(),
                    format!("invalid regex {pattern:?}: {error}"),
                )),
            }
        }
        for (path, needle) in &task.expect.files_contain {
            let target = confined(project.path(), path);
            match fs::read_to_string(&target) {
                Ok(content) if content.contains(needle.as_str()) => {}
                Ok(content) => failures.push((
                    "artifact".to_owned(),
                    format!("{path} missing {needle:?} in {:?}", preview(&content)),
                )),
                Err(error) => {
                    failures.push(("artifact".to_owned(), format!("{path} unreadable: {error}")))
                }
            }
        }
        for path in &task.expect.files_absent {
            if confined(project.path(), path).exists() {
                failures.push(("artifact".to_owned(), format!("{path} should not exist")));
            }
        }
        for tool in &task.expect.tools_used {
            if !metrics.tools_used.iter().any(|used| used == tool) {
                failures.push((
                    "tool-use".to_owned(),
                    format!(
                        "tool {tool:?} was not used (tool results: {:?})",
                        metrics.tools_used
                    ),
                ));
            }
        }
        if let Some(max_errors) = task.expect.tool_errors_max
            && metrics.tool_errors > max_errors
        {
            failures.push((
                "tool-use".to_owned(),
                format!("tool errors {} > {max_errors}", metrics.tool_errors),
            ));
        }
        if metrics.steps > task.expect.steps_max {
            failures.push((
                "budget".to_owned(),
                format!("steps {} > {}", metrics.steps, task.expect.steps_max),
            ));
        }
        if metrics.tool_calls > task.expect.tool_calls_max {
            failures.push((
                "budget".to_owned(),
                format!(
                    "tool calls {} > {}",
                    metrics.tool_calls, task.expect.tool_calls_max
                ),
            ));
        }
        if let Some(tokens_max) = task.tokens_max {
            let tokens = metrics.input_tokens + metrics.output_tokens;
            if tokens > tokens_max {
                failures.push((
                    "budget".to_owned(),
                    format!("tokens {tokens} > {tokens_max}"),
                ));
            }
        }
    } else if output.status.success() {
        failures.push((
            "error".to_owned(),
            format!("run produced no JSON result; stderr: {}", preview(&stderr)),
        ));
    } else if metrics.turn_end.as_deref() == Some("max_steps") {
        failures.push((
            "budget".to_owned(),
            "agent hit the max_steps limit".to_owned(),
        ));
    } else if timed_out {
        failures.push((
            "timeout".to_owned(),
            format!("run exceeded the {}s timeout", timeout.as_secs()),
        ));
    } else {
        failures.push((
            "provider".to_owned(),
            format!("run failed ({}): {}", output.status, preview(&stderr)),
        ));
    }

    LiveAttempt {
        ok: failures.is_empty(),
        failures,
        metrics,
        measured,
        elapsed_ms,
    }
}

fn live_report_path() -> PathBuf {
    std::env::var_os("DSHR_LIVE_EVAL_REPORT").map_or_else(
        || {
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../target/evals")
                .join("live-report.json")
        },
        PathBuf::from,
    )
}

#[test]
fn live_eval_tasks_are_valid() {
    let tasks = load_live_tasks();
    assert_eq!(tasks.len(), 13, "the live corpus keeps thirteen tasks");

    let mut ids = BTreeSet::new();
    for task in &tasks {
        assert!(
            ids.insert(task.id.clone()),
            "duplicate live task id {}",
            task.id
        );
        assert!(
            task.calls.is_none(),
            "live task {} must not carry a cassette",
            task.id
        );
        assert!(
            !task.prompt.trim().is_empty(),
            "live task {} has an empty prompt",
            task.id
        );
        assert!(
            LIVE_CATEGORIES.contains(&task.category.as_str()),
            "live task {} has unknown category {:?}",
            task.id,
            task.category
        );
        assert!(
            task.expect.steps_max > 0 && task.expect.tool_calls_max > 0,
            "live task {} needs positive step/tool limits",
            task.id
        );
        let has_check = !task.expect.stdout_contains.is_empty()
            || !task.expect.stdout_not_contains.is_empty()
            || !task.expect.stdout_matches.is_empty()
            || !task.expect.files_contain.is_empty()
            || !task.expect.files_absent.is_empty()
            || !task.expect.tools_used.is_empty();
        assert!(has_check, "live task {} has no expectation checks", task.id);
        for pattern in &task.expect.stdout_matches {
            regex::Regex::new(pattern).unwrap_or_else(|error| {
                panic!(
                    "live task {} has invalid regex {pattern:?}: {error}",
                    task.id
                )
            });
        }
        let paths = task
            .files
            .iter()
            .map(|(path, _)| path)
            .chain(task.expect.files_contain.iter().map(|(path, _)| path))
            .chain(task.expect.files_absent.iter());
        for path in paths {
            confined(Path::new("."), path);
        }
    }

    let deterministic = load_tasks();
    assert_eq!(deterministic.len(), 10);
    assert!(
        deterministic.iter().all(|task| task.calls.is_some()),
        "every cassette task must carry calls"
    );
}

#[test]
#[ignore = "live model eval: calls DeepSeek API; requires DEEPSEEK_API_KEY or DSH_DEEPSEEK_TOKEN"]
fn live_deepseek_flash_answer_quality() {
    let _ = dotenvy::dotenv();
    let route = if env_nonempty("DEEPSEEK_API_KEY") {
        "deepseek-official"
    } else if env_nonempty("DSH_DEEPSEEK_TOKEN") {
        "deepseek-account"
    } else {
        panic!(
            "live eval needs DEEPSEEK_API_KEY or DSH_DEEPSEEK_TOKEN in the environment (or .env)"
        );
    };
    let attempts_per_task: u32 = std::env::var("DSHR_LIVE_ATTEMPTS")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(1)
        .clamp(1, 5);
    let timeout_secs: u64 = std::env::var("DSHR_LIVE_TIMEOUT_SECS")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(180)
        .max(1);
    let timeout = Duration::from_secs(timeout_secs);
    let filter = std::env::var("DSHR_LIVE_FILTER")
        .ok()
        .filter(|value| !value.trim().is_empty());
    let reasoning_effort = std::env::var("DSHR_LIVE_REASONING_EFFORT")
        .ok()
        .filter(|value| !value.trim().is_empty());
    if let Some(level) = reasoning_effort.as_deref() {
        assert!(
            matches!(level.trim(), "off" | "low" | "high" | "max"),
            "DSHR_LIVE_REASONING_EFFORT must be off, low, high or max"
        );
    }

    let tasks: Vec<Task> = load_live_tasks()
        .into_iter()
        .filter(|task| {
            filter
                .as_ref()
                .is_none_or(|needle| task.id.contains(needle.as_str()))
        })
        .collect();
    assert!(!tasks.is_empty(), "DSHR_LIVE_FILTER matched no live task");

    let mut reports = Vec::new();
    let mut category_totals: BTreeMap<String, (u32, u32)> = BTreeMap::new();
    let mut failure_counts: BTreeMap<String, u32> = BTreeMap::new();
    let mut total_attempts = 0u32;
    let mut passed_attempts = 0u32;
    let mut total_measured = 0u32;
    let mut total_metrics = AttemptMetrics::default();
    let mut total_elapsed_ms = 0u128;
    let mut total_max_steps_reached = 0u32;
    let mut total_max_tokens_stop = 0u32;

    for task in &tasks {
        let mut passed = 0u32;
        let mut measured = 0u32;
        let mut metrics = AttemptMetrics::default();
        let mut elapsed_ms = 0u128;
        let mut max_steps_reached = 0u32;
        let mut max_tokens_stop = 0u32;
        let mut failures = Vec::new();

        for attempt_index in 1..=attempts_per_task {
            let attempt = run_live_attempt(task, route, timeout, reasoning_effort.as_deref());
            total_attempts += 1;
            if attempt.ok {
                passed += 1;
                passed_attempts += 1;
            } else {
                for (kind, message) in &attempt.failures {
                    *failure_counts.entry(kind.clone()).or_insert(0) += 1;
                    failures.push(format!("attempt {attempt_index}: {kind}: {message}"));
                }
            }
            if attempt.metrics.turn_end.as_deref() == Some("max_steps") {
                max_steps_reached += 1;
            }
            if attempt.metrics.max_tokens_stop {
                max_tokens_stop += 1;
            }
            elapsed_ms += attempt.elapsed_ms;
            if attempt.measured {
                measured += 1;
                metrics.add_assign(&attempt.metrics);
            }
        }

        total_measured += measured;
        total_metrics.add_assign(&metrics);
        total_elapsed_ms += elapsed_ms;
        total_max_steps_reached += max_steps_reached;
        total_max_tokens_stop += max_tokens_stop;
        let category = category_totals
            .entry(task.category.clone())
            .or_insert((0, 0));
        category.0 += passed;
        category.1 += attempts_per_task;

        println!(
            "LIVE {} {:<22} passed={}/{} steps_avg={:.1} tools_avg={:.1} tokens_avg={:.0} {}ms",
            if passed == attempts_per_task {
                "PASS"
            } else {
                "FAIL"
            },
            task.id,
            passed,
            attempts_per_task,
            avg(u128::from(metrics.steps), measured),
            avg(u128::from(metrics.tool_calls), measured),
            avg(
                u128::from(metrics.input_tokens + metrics.output_tokens),
                measured
            ),
            avg(elapsed_ms, attempts_per_task),
        );
        for failure in &failures {
            println!("  {failure}");
        }

        reports.push(LiveTaskReport {
            id: task.id.clone(),
            category: task.category.clone(),
            title: task.title.clone(),
            attempts: attempts_per_task,
            passed,
            measured,
            metrics,
            elapsed_ms,
            max_steps_reached,
            max_tokens_stop,
            failures,
        });
    }

    let success_rate = rate(u64::from(passed_attempts), u64::from(total_attempts));
    let consistent_tasks = reports
        .iter()
        .filter(|report| report.passed == report.attempts)
        .count() as u32;
    let categories = category_totals
        .iter()
        .map(|(name, (passed, attempts))| {
            (
                name.clone(),
                json!({
                    "passed": passed,
                    "attempts": attempts,
                    "success_rate": rate(u64::from(*passed), u64::from(*attempts)),
                }),
            )
        })
        .collect::<Map<String, Value>>();
    let tokens_total = total_metrics.input_tokens + total_metrics.output_tokens;
    let retry_denominator = total_metrics.assistant_messages + total_metrics.assistant_attempts;
    let payload = json!({
        "suite": "dshr-evals-live",
        "model": MODEL,
        "route": route,
        "provider": "deepseek",
        "reasoning_effort": reasoning_effort.as_deref().unwrap_or("high"),
        "max_tokens_per_request": 4096,
        "attempts_per_task": attempts_per_task,
        "timestamp_unix": SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_secs())
            .unwrap_or(0),
        "tasks": reports.iter().map(|report| json!({
            "id": report.id,
            "category": report.category,
            "title": report.title,
            "attempts": report.attempts,
            "passed": report.passed,
            "success_rate": rate(u64::from(report.passed), u64::from(report.attempts)),
            "measured_attempts": report.measured,
            "steps_avg": avg(u128::from(report.metrics.steps), report.measured),
            "tool_calls_avg": avg(u128::from(report.metrics.tool_calls), report.measured),
            "tool_errors": report.metrics.tool_errors,
            "tokens_avg": avg(
                u128::from(report.metrics.input_tokens + report.metrics.output_tokens),
                report.measured,
            ),
            "elapsed_ms_avg": avg(report.elapsed_ms, report.attempts),
            "max_steps_reached": report.max_steps_reached,
            "max_tokens_stop": report.max_tokens_stop,
            "failures": report.failures,
        })).collect::<Vec<_>>(),
        "summary": {
            "tasks": reports.len(),
            "attempts": total_attempts,
            "passed_attempts": passed_attempts,
            "success_rate": success_rate,
            "measured_attempts": total_measured,
            "consistent_tasks": consistent_tasks,
            "consistency": rate(u64::from(consistent_tasks), reports.len() as u64),
            "categories": categories,
            "failure_counts": failure_counts,
            "steps_avg": avg(u128::from(total_metrics.steps), total_measured),
            "tool_calls": total_metrics.tool_calls,
            "tool_errors": total_metrics.tool_errors,
            "tool_error_rate": rate(total_metrics.tool_errors, total_metrics.tool_calls),
            "assistant_messages": total_metrics.assistant_messages,
            "assistant_attempts": total_metrics.assistant_attempts,
            "retry_rate": rate(total_metrics.assistant_attempts, retry_denominator),
            "tokens": {
                "input": total_metrics.input_tokens,
                "output": total_metrics.output_tokens,
                "cache_creation": total_metrics.cache_creation_input_tokens,
                "cache_read": total_metrics.cache_read_input_tokens,
                "total": tokens_total,
            },
            "elapsed_ms": {
                "total": total_elapsed_ms,
                "avg": avg(total_elapsed_ms, total_attempts),
            },
            "max_steps_reached": total_max_steps_reached,
            "max_tokens_stop": total_max_tokens_stop,
        },
    });
    let path = live_report_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    fs::write(
        &path,
        serde_json::to_vec_pretty(&payload).expect("serialize live report"),
    )
    .expect("write live report");
    println!(
        "live evals: {passed_attempts}/{total_attempts} attempts passed, success_rate={success_rate:.3}, tokens={tokens_total}, elapsed_ms={total_elapsed_ms}, report={}",
        path.display()
    );

    assert!(
        total_measured > 0,
        "no live attempt produced a usable result; check credentials and provider route '{route}'"
    );
    if let Ok(value) = std::env::var("DSHR_LIVE_MIN_SUCCESS_RATE") {
        let minimum: f64 = value.trim().parse().unwrap_or_else(|_| {
            panic!("DSHR_LIVE_MIN_SUCCESS_RATE must be a number, got {value:?}")
        });
        assert!(
            success_rate >= minimum,
            "live success rate {success_rate:.3} < DSHR_LIVE_MIN_SUCCESS_RATE {minimum:.3}"
        );
    }
}

fn report_path() -> PathBuf {
    std::env::var_os("DSHR_EVAL_REPORT").map_or_else(
        || {
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../target/evals")
                .join("report.json")
        },
        PathBuf::from,
    )
}

#[test]
fn eval_suite_meets_success_and_cost_targets() {
    let tasks = load_tasks();
    assert_eq!(tasks.len(), 10, "the eval set keeps ten focused tasks");

    let mut reports = Vec::new();
    let mut failed = Vec::new();

    for task in &tasks {
        match run_task(task) {
            Ok(run) => {
                let tokens = run.input_tokens + run.output_tokens;
                println!(
                    "PASS {:<18} steps={} tools={} tokens={} {}ms  {}",
                    task.id, run.steps, run.tool_calls, tokens, run.elapsed_ms, task.title
                );
                reports.push(Report {
                    id: task.id.clone(),
                    title: task.title.clone(),
                    ok: true,
                    failures: Vec::new(),
                    steps: run.steps,
                    tool_calls: run.tool_calls,
                    tokens,
                    elapsed_ms: run.elapsed_ms,
                });
            }
            Err(failure) => {
                println!("FAIL {:<18} {failure}", task.id);
                failed.push(format!("{}: {failure}", task.id));
                reports.push(Report {
                    id: task.id.clone(),
                    title: task.title.clone(),
                    ok: false,
                    failures: vec![failure],
                    steps: 0,
                    tool_calls: 0,
                    tokens: 0,
                    elapsed_ms: 0,
                });
            }
        }
    }

    let passed = reports.iter().filter(|report| report.ok).count();
    let total_tokens: u64 = reports.iter().map(|report| report.tokens).sum();
    let total_ms: u128 = reports.iter().map(|report| report.elapsed_ms).sum();
    let payload = json!({
        "suite": "dshr-evals",
        "tasks": reports.iter().map(|report| json!({
            "id": report.id,
            "title": report.title,
            "ok": report.ok,
            "failures": report.failures,
            "steps": report.steps,
            "tool_calls": report.tool_calls,
            "tokens": report.tokens,
            "elapsed_ms": report.elapsed_ms,
        })).collect::<Vec<_>>(),
        "summary": {
            "passed": passed,
            "total": reports.len(),
            "success_rate": passed as f64 / reports.len() as f64,
            "tokens": total_tokens,
            "elapsed_ms": total_ms,
        },
    });
    let path = report_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    fs::write(
        &path,
        serde_json::to_vec_pretty(&payload).expect("serialize report"),
    )
    .expect("write eval report");
    println!(
        "evals: {passed}/{} passed, {total_tokens} tokens, {total_ms}ms, report={}",
        reports.len(),
        path.display()
    );

    assert!(
        failed.is_empty(),
        "eval suite regressions: {}",
        failed.join(" | ")
    );
    assert_eq!(passed, reports.len(), "success rate must stay at 100%");
}
