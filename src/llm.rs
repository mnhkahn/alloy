//! Multi-protocol generation for models registered through Alloy's UI.
use serde::{Deserialize, Serialize};
use std::{
    io::{BufRead, BufReader},
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

const CONNECT_TIMEOUT: Duration = Duration::from_secs(15);
const READ_TIMEOUT: Duration = Duration::from_secs(25);
const IDLE_TIMEOUT: Duration = Duration::from_secs(30);
const TOTAL_TIMEOUT: Duration = Duration::from_secs(120);
const RETRIES: usize = 2;
const CANCEL_POLL: Duration = Duration::from_millis(50);

fn is_cancelled(cancel: Option<&AtomicBool>) -> bool {
    cancel.is_some_and(|flag| flag.load(Ordering::SeqCst))
}

#[derive(Clone, Copy)]
struct Timeouts {
    connect: Duration,
    read: Duration,
    idle: Duration,
    total: Duration,
}

impl Default for Timeouts {
    fn default() -> Self {
        Self {
            connect: CONNECT_TIMEOUT,
            read: READ_TIMEOUT,
            idle: IDLE_TIMEOUT,
            total: TOTAL_TIMEOUT,
        }
    }
}

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Protocol {
    #[default]
    OpenaiChat,
    OpenaiResponses,
    Anthropic,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct ModelConfig {
    #[serde(default)]
    pub protocol: Protocol,
    pub name: String,
    pub base_url: String,
    pub model: String,
    #[serde(default)]
    pub api_key: Option<String>,
    #[serde(default = "default_max_tokens")]
    pub max_tokens: u64,
}
fn default_max_tokens() -> u64 {
    4096
}

impl ModelConfig {
    pub fn validate(&mut self) -> Result<(), String> {
        self.name = self.name.trim().to_owned();
        self.base_url = self.base_url.trim().trim_end_matches('/').to_owned();
        self.model = self.model.trim().to_owned();
        self.api_key = self
            .api_key
            .take()
            .map(|k| k.trim().to_owned())
            .filter(|k| !k.is_empty());
        if self.name.is_empty() || self.model.is_empty() {
            return Err("请填写名称和模型名。".into());
        }
        let url = reqwest::Url::parse(&self.base_url).map_err(|_| "请填写有效的 Base URL。")?;
        if !matches!(url.scheme(), "http" | "https")
            || url.host_str().is_none()
            || !url.username().is_empty()
            || url.password().is_some()
            || url.query().is_some()
            || url.fragment().is_some()
        {
            return Err(
                "Base URL 必须为 HTTP/HTTPS 地址，不能包含用户名、密码、查询参数或片段。".into(),
            );
        }
        if self.max_tokens == 0 {
            return Err("输出 token 上限必须大于零。".into());
        }
        Ok(())
    }
}

/// Dispatch through the provider selected beside Commit; never read Xiaoli config.
pub fn generate_selected(cwd: &Path, system: &str, user: &str) -> Result<String, String> {
    let settings = crate::projects::Projects::read(&crate::projects::store_path()?)?;
    generate_using(&settings, cwd, system, user, None)
}

pub fn generate_selected_cancellable(
    cwd: &Path,
    system: &str,
    user: &str,
    cancel: &AtomicBool,
) -> Result<String, String> {
    if cancel.load(Ordering::SeqCst) {
        return Err(crate::pre_commit::CANCELLED_MESSAGE.into());
    }
    let settings = crate::projects::Projects::read(&crate::projects::store_path()?)?;
    generate_using(&settings, cwd, system, user, Some(cancel))
}

fn generate_using(
    settings: &crate::projects::Projects,
    cwd: &Path,
    system: &str,
    user: &str,
    cancel: Option<&AtomicBool>,
) -> Result<String, String> {
    if is_cancelled(cancel) {
        return Err(crate::pre_commit::CANCELLED_MESSAGE.into());
    }
    if settings.selected_model.is_empty() {
        crate::diagnostics::event("model.acp_start", serde_json::json!({}));
        let started = Instant::now();
        let result = match cancel {
            Some(flag) => crate::acp::generate_cancellable(cwd, system, user, flag),
            None => crate::acp::generate(cwd, system, user),
        };
        crate::diagnostics::event(
            "model.acp_finish",
            serde_json::json!({
                "ok": result.is_ok(), "elapsed_ms": started.elapsed().as_millis(),
            }),
        );
        result
    } else {
        let config = settings
            .direct_models
            .iter()
            .find(|m| m.name == settings.selected_model)
            .ok_or("所选直连模型已不存在，请重新选择。")?;
        generate_with_timeouts_and_cancel(config, system, user, Timeouts::default(), cancel)
    }
}

fn endpoint(base_url: &str, protocol: Protocol) -> String {
    let trimmed = base_url.trim_end_matches('/');
    let suffix = match protocol {
        Protocol::OpenaiChat => "/chat/completions",
        Protocol::OpenaiResponses => "/responses",
        Protocol::Anthropic => "/messages",
    };
    if trimmed.ends_with(suffix) {
        return trimmed.to_owned();
    }
    // Accept both a server root and an API base ending in /v1.
    let url = reqwest::Url::parse(trimmed).ok();
    let version = if url
        .as_ref()
        .is_some_and(|u| u.path().is_empty() || u.path() == "/")
    {
        "/v1"
    } else {
        ""
    };
    format!("{trimmed}{version}{suffix}")
}

fn request_body(config: &ModelConfig, system: &str, user: &str) -> serde_json::Value {
    match config.protocol {
        Protocol::OpenaiChat => serde_json::json!({
            "model":config.model,"temperature":0.2,"max_tokens":config.max_tokens,
            "stream":true,"messages":[{"role":"system","content":system},{"role":"user","content":user}]
        }),
        Protocol::OpenaiResponses => serde_json::json!({
            "model":config.model,"max_output_tokens":config.max_tokens,"stream":true,
            "instructions":system,"input":user
        }),
        Protocol::Anthropic => serde_json::json!({
            "model":config.model,"max_tokens":config.max_tokens,"stream":true,
            "system":system,"messages":[{"role":"user","content":user}]
        }),
    }
}

fn response_text(payload: &serde_json::Value, protocol: Protocol) -> String {
    match protocol {
        Protocol::OpenaiChat => payload
            .pointer("/choices/0/message/content")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_owned(),
        Protocol::Anthropic => payload["content"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|b| b["type"] == "text")
            .filter_map(|b| b["text"].as_str())
            .collect::<Vec<_>>()
            .join(""),
        Protocol::OpenaiResponses => payload["output"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|item| item["type"] == "message")
            .flat_map(|item| item["content"].as_array().into_iter().flatten())
            .filter(|b| b["type"] == "output_text")
            .filter_map(|b| b["text"].as_str())
            .collect::<Vec<_>>()
            .join(""),
    }
    .trim()
    .to_owned()
}

/// Streaming SSE generation with graceful JSON fallback:
/// per-chunk read timeout (25s), idle progress timeout (30s, ignoring SSE
/// keep-alive comments), and total timeout (120s), with up to 2 retries on
/// timeouts, rate limits, server errors, network/stream drops, and empty bodies.
/// Auth and quota errors fail immediately.
pub fn generate(config: &ModelConfig, system: &str, user: &str) -> Result<String, String> {
    generate_with_timeouts_and_cancel(config, system, user, Timeouts::default(), None)
}

#[cfg(test)]
fn generate_with_timeouts(
    config: &ModelConfig,
    system: &str,
    user: &str,
    timeouts: Timeouts,
) -> Result<String, String> {
    generate_with_timeouts_and_cancel(config, system, user, timeouts, None)
}

fn generate_with_timeouts_and_cancel(
    config: &ModelConfig,
    system: &str,
    user: &str,
    timeouts: Timeouts,
    cancel: Option<&AtomicBool>,
) -> Result<String, String> {
    let client = reqwest::blocking::Client::builder()
        .connect_timeout(timeouts.connect)
        .timeout(timeouts.total)
        .build()
        .map_err(|e| e.to_string())?;
    let body = request_body(config, system, user);
    let mut attempt = 0;
    loop {
        if is_cancelled(cancel) {
            return Err(crate::pre_commit::CANCELLED_MESSAGE.into());
        }
        let started = Instant::now();
        crate::diagnostics::event(
            "model.request",
            serde_json::json!({
                "provider": config.name, "model": config.model, "protocol": config.protocol,
                "attempt": attempt + 1, "max_tokens": config.max_tokens,
                "input_bytes": system.len() + user.len(), "stream": true,
            }),
        );
        let mut request = client
            .post(endpoint(&config.base_url, config.protocol))
            .header("accept", "text/event-stream, application/json")
            .json(&body);
        if config.protocol == Protocol::Anthropic {
            request = request.header("anthropic-version", "2023-06-01");
        }
        if let Some(key) = &config.api_key {
            request = if config.protocol == Protocol::Anthropic {
                request.header("x-api-key", key)
            } else {
                request.bearer_auth(key)
            };
        }
        match send(request, config.protocol, timeouts, cancel) {
            Ok(text) => {
                crate::diagnostics::event(
                    "model.success",
                    serde_json::json!({
                        "attempt": attempt + 1, "elapsed_ms": started.elapsed().as_millis(),
                        "output_bytes": text.len(),
                    }),
                );
                return Ok(text);
            }
            Err((retryable, error)) => {
                crate::diagnostics::event(
                    "model.failure",
                    serde_json::json!({
                        "attempt": attempt + 1, "elapsed_ms": started.elapsed().as_millis(),
                        "retrying": retryable && attempt < RETRIES && !is_cancelled(cancel),
                    }),
                );
                if is_cancelled(cancel) {
                    return Err(crate::pre_commit::CANCELLED_MESSAGE.into());
                }
                if !retryable || attempt >= RETRIES {
                    return Err(error);
                }
                attempt += 1;
                let sleep_until = Instant::now() + Duration::from_secs(attempt as u64);
                while Instant::now() < sleep_until {
                    if is_cancelled(cancel) {
                        return Err(crate::pre_commit::CANCELLED_MESSAGE.into());
                    }
                    std::thread::sleep(
                        sleep_until
                            .saturating_duration_since(Instant::now())
                            .min(CANCEL_POLL),
                    );
                }
            }
        }
    }
}

fn send(
    request: reqwest::blocking::RequestBuilder,
    protocol: Protocol,
    timeouts: Timeouts,
    cancel: Option<&AtomicBool>,
) -> Result<String, (bool, String)> {
    let response = if cancel.is_some() {
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(request.send());
        });
        loop {
            if is_cancelled(cancel) {
                return Err((false, crate::pre_commit::CANCELLED_MESSAGE.into()));
            }
            match rx.recv_timeout(CANCEL_POLL) {
                Ok(result) => break result,
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => continue,
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                    return Err((true, "Model request interrupted.".into()));
                }
            }
        }
    } else {
        request.send()
    }
    .map_err(|e| {
        let retryable = e.is_timeout() || e.is_connect() || e.status().is_none();
        crate::diagnostics::event(
            "model.network_error",
            serde_json::json!({
                "timeout": e.is_timeout(), "connect": e.is_connect(),
            }),
        );
        (retryable, format!("Model request failed: {e}"))
    })?;
    if is_cancelled(cancel) {
        return Err((false, crate::pre_commit::CANCELLED_MESSAGE.into()));
    }
    let status = response.status();
    let content_type = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_ascii_lowercase();
    crate::diagnostics::event(
        "model.http_status",
        serde_json::json!({"status": status.as_u16(), "sse": content_type.contains("text/event-stream")}),
    );
    if !status.is_success() {
        let detail = response.text().unwrap_or_default();
        let retryable = status.as_u16() == 429 || status.is_server_error();
        return Err((
            retryable,
            format!("Model returned {status}: {}", detail.trim()),
        ));
    }
    if content_type.contains("text/event-stream") {
        return read_sse(response, protocol, timeouts, cancel);
    }
    read_json_response(response, protocol, cancel)
}

fn read_json_response(
    response: reqwest::blocking::Response,
    protocol: Protocol,
    cancel: Option<&AtomicBool>,
) -> Result<String, (bool, String)> {
    let raw = if cancel.is_some() {
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(response.text());
        });
        loop {
            if is_cancelled(cancel) {
                return Err((false, crate::pre_commit::CANCELLED_MESSAGE.into()));
            }
            match rx.recv_timeout(CANCEL_POLL) {
                Ok(result) => break result,
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => continue,
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                    return Err((true, "Model response interrupted.".into()));
                }
            }
        }
    } else {
        response.text()
    }
    .map_err(|e| {
        let retryable = e.is_timeout() || e.is_body() || e.is_decode();
        crate::diagnostics::event(
            "model.body_error",
            serde_json::json!({
                "timeout": e.is_timeout(),
                "body": e.is_body(),
                "decode": e.is_decode(),
            }),
        );
        let kind = if e.is_timeout() {
            "Model response timed out while reading body"
        } else {
            "Failed to read model response body"
        };
        (retryable, format!("{kind}: {e}"))
    })?;
    if raw.trim().is_empty() {
        crate::diagnostics::event(
            "model.empty_body",
            serde_json::json!({"body_bytes": raw.len()}),
        );
        return Err((true, "Model returned an empty response body.".into()));
    }
    let payload: serde_json::Value = serde_json::from_str(&raw).map_err(|e| {
        let retryable = e.is_eof();
        crate::diagnostics::event(
            "model.invalid_json",
            serde_json::json!({"eof": e.is_eof(), "body_bytes": raw.len()}),
        );
        (retryable, format!("Cannot parse model response: {e}"))
    })?;
    let text = response_text(&payload, protocol);
    crate::diagnostics::event("model.response", response_diagnostics(&payload, &text));
    if text.is_empty() {
        return Err((true, "Model returned an empty response.".into()));
    }
    Ok(text)
}

#[derive(Default)]
struct StreamState {
    text: String,
    actual_model: serde_json::Value,
    finish_reason: serde_json::Value,
    stop_reason: serde_json::Value,
    status: serde_json::Value,
    incomplete_reason: serde_json::Value,
    prompt_tokens: serde_json::Value,
    completion_tokens: serde_json::Value,
    reasoning_tokens: serde_json::Value,
    has_error: bool,
    has_refusal: bool,
    done: bool,
}

impl StreamState {
    fn diagnostics(&self, trimmed: &str) -> serde_json::Value {
        serde_json::json!({
            "actual_model": self.actual_model,
            "finish_reason": self.finish_reason,
            "stop_reason": self.stop_reason,
            "status": self.status,
            "incomplete_reason": self.incomplete_reason,
            "prompt_tokens": self.prompt_tokens,
            "completion_tokens": self.completion_tokens,
            "reasoning_tokens": self.reasoning_tokens,
            "has_error": self.has_error,
            "has_refusal": self.has_refusal,
            "output_bytes": trimmed.len(),
            "stream": true,
        })
    }

    /// Apply one SSE JSON payload; returns true if it represents real model progress.
    fn apply(&mut self, payload: &serde_json::Value, event_name: &str, protocol: Protocol) -> bool {
        if payload.get("error").is_some_and(|v| !v.is_null()) {
            self.has_error = true;
            return false;
        }
        let mut progressed = false;
        match protocol {
            Protocol::OpenaiChat => {
                if payload["model"].is_string() {
                    self.actual_model = payload["model"].clone();
                }
                if let Some(choice) = payload.pointer("/choices/0") {
                    if let Some(content) = choice.pointer("/delta/content").and_then(|v| v.as_str())
                        && !content.is_empty()
                    {
                        self.text.push_str(content);
                        progressed = true;
                    }
                    if choice
                        .pointer("/delta/reasoning")
                        .or_else(|| choice.pointer("/delta/reasoning_content"))
                        .and_then(|v| v.as_str())
                        .is_some_and(|s| !s.is_empty())
                    {
                        progressed = true;
                    }
                    if choice
                        .pointer("/delta/refusal")
                        .is_some_and(|v| !v.is_null() && v.as_str() != Some(""))
                    {
                        self.has_refusal = true;
                        progressed = true;
                    }
                    if let Some(reason) = choice.get("finish_reason")
                        && !reason.is_null()
                    {
                        self.finish_reason = reason.clone();
                        progressed = true;
                    }
                }
                if let Some(usage) = payload.get("usage")
                    && usage.is_object()
                {
                    if !usage["prompt_tokens"].is_null() {
                        self.prompt_tokens = usage["prompt_tokens"].clone();
                    }
                    if !usage["completion_tokens"].is_null() {
                        self.completion_tokens = usage["completion_tokens"].clone();
                    }
                    if let Some(r) = usage.pointer("/completion_tokens_details/reasoning_tokens")
                        && !r.is_null()
                    {
                        self.reasoning_tokens = r.clone();
                    }
                    progressed = true;
                }
            }
            Protocol::OpenaiResponses => {
                let kind = payload["type"].as_str().unwrap_or(event_name);
                match kind {
                    "response.output_text.delta" => {
                        if let Some(delta) = payload["delta"].as_str()
                            && !delta.is_empty()
                        {
                            self.text.push_str(delta);
                            progressed = true;
                        }
                    }
                    "response.reasoning_summary_text.delta"
                    | "response.reasoning.delta"
                    | "response.reasoning_text.delta" => {
                        progressed = true;
                    }
                    "response.created" | "response.in_progress" => {
                        if let Some(model) = payload.pointer("/response/model")
                            && !model.is_null()
                        {
                            self.actual_model = model.clone();
                        }
                        progressed = true;
                    }
                    "response.completed" | "response.incomplete" | "response.failed" => {
                        if let Some(resp) = payload.get("response") {
                            if !resp["model"].is_null() {
                                self.actual_model = resp["model"].clone();
                            }
                            if !resp["status"].is_null() {
                                self.status = resp["status"].clone();
                            }
                            if let Some(r) = resp.pointer("/incomplete_details/reason")
                                && !r.is_null()
                            {
                                self.incomplete_reason = r.clone();
                            }
                            if let Some(u) = resp.pointer("/usage/input_tokens")
                                && !u.is_null()
                            {
                                self.prompt_tokens = u.clone();
                            }
                            if let Some(u) = resp.pointer("/usage/output_tokens")
                                && !u.is_null()
                            {
                                self.completion_tokens = u.clone();
                            }
                            if self.text.trim().is_empty() {
                                let fallback = response_text(resp, Protocol::OpenaiResponses);
                                if !fallback.is_empty() {
                                    self.text = fallback;
                                }
                            }
                        }
                        if kind == "response.failed" {
                            self.has_error = true;
                        }
                        self.done = true;
                        progressed = true;
                    }
                    "error" => {
                        self.has_error = true;
                    }
                    _ => {}
                }
            }
            Protocol::Anthropic => {
                let kind = payload["type"].as_str().unwrap_or(event_name);
                match kind {
                    "message_start" => {
                        if let Some(model) = payload.pointer("/message/model")
                            && !model.is_null()
                        {
                            self.actual_model = model.clone();
                        }
                        if let Some(u) = payload.pointer("/message/usage/input_tokens")
                            && !u.is_null()
                        {
                            self.prompt_tokens = u.clone();
                        }
                        progressed = true;
                    }
                    "content_block_delta" => {
                        let delta_type = payload.pointer("/delta/type").and_then(|v| v.as_str());
                        if delta_type == Some("text_delta") {
                            if let Some(t) = payload.pointer("/delta/text").and_then(|v| v.as_str())
                                && !t.is_empty()
                            {
                                self.text.push_str(t);
                                progressed = true;
                            }
                        } else if delta_type == Some("thinking_delta") {
                            progressed = true;
                        }
                    }
                    "message_delta" => {
                        if let Some(sr) = payload.pointer("/delta/stop_reason")
                            && !sr.is_null()
                        {
                            self.stop_reason = sr.clone();
                        }
                        if let Some(u) = payload.pointer("/usage/output_tokens")
                            && !u.is_null()
                        {
                            self.completion_tokens = u.clone();
                        }
                        progressed = true;
                    }
                    "message_stop" => {
                        self.done = true;
                        progressed = true;
                    }
                    "error" => {
                        self.has_error = true;
                    }
                    _ => {}
                }
            }
        }
        progressed
    }
}

fn read_sse(
    response: reqwest::blocking::Response,
    protocol: Protocol,
    timeouts: Timeouts,
    cancel: Option<&AtomicBool>,
) -> Result<String, (bool, String)> {
    let (tx, rx) = std::sync::mpsc::channel::<Result<Option<String>, (bool, String)>>();
    std::thread::spawn(move || {
        let mut reader = BufReader::new(response);
        loop {
            let mut line = String::new();
            match reader.read_line(&mut line) {
                Ok(0) => {
                    let _ = tx.send(Ok(None));
                    break;
                }
                Ok(_) => {
                    if tx.send(Ok(Some(line))).is_err() {
                        break;
                    }
                }
                Err(e) => {
                    let is_timeout = matches!(
                        e.kind(),
                        std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock
                    );
                    let msg = if is_timeout {
                        format!("Model stream timed out while reading: {e}")
                    } else {
                        format!("Model stream disconnected: {e}")
                    };
                    let _ = tx.send(Err((is_timeout, msg)));
                    break;
                }
            }
        }
    });

    let mut state = StreamState::default();
    let started = Instant::now();
    let mut last_progress = Instant::now();
    let mut event_name = String::new();
    let mut data_buf = String::new();
    let dispatch = |event_name: &mut String,
                    data_buf: &mut String,
                    state: &mut StreamState,
                    last_progress: &mut Instant|
     -> Result<(), (bool, String)> {
        let data = data_buf.trim();
        if data.is_empty() {
            event_name.clear();
            data_buf.clear();
            return Ok(());
        }
        if data == "[DONE]" {
            state.done = true;
            event_name.clear();
            data_buf.clear();
            return Ok(());
        }
        let payload: serde_json::Value = serde_json::from_str(data).map_err(|e| {
            crate::diagnostics::event(
                "model.invalid_json",
                serde_json::json!({"eof": e.is_eof(), "body_bytes": data.len(), "stream": true}),
            );
            (true, format!("Cannot parse streamed model event: {e}"))
        })?;
        if state.apply(&payload, event_name, protocol) {
            *last_progress = Instant::now();
        }
        event_name.clear();
        data_buf.clear();
        Ok(())
    };

    loop {
        if is_cancelled(cancel) {
            return Err((false, crate::pre_commit::CANCELLED_MESSAGE.into()));
        }
        let total_left = timeouts.total.saturating_sub(started.elapsed());
        if total_left.is_zero() {
            crate::diagnostics::event(
                "model.stream_timeout",
                serde_json::json!({"kind": "total", "output_bytes": state.text.len()}),
            );
            return Err((true, "Model stream exceeded total timeout.".into()));
        }
        let idle_left = timeouts.idle.saturating_sub(last_progress.elapsed());
        if idle_left.is_zero() {
            crate::diagnostics::event(
                "model.stream_timeout",
                serde_json::json!({"kind": "idle", "output_bytes": state.text.len()}),
            );
            return Err((
                true,
                "Model stream stalled without producing output.".into(),
            ));
        }
        let wait = timeouts.read.min(idle_left).min(total_left);
        let wait_deadline = Instant::now() + wait;
        let line = loop {
            if is_cancelled(cancel) {
                return Err((false, crate::pre_commit::CANCELLED_MESSAGE.into()));
            }
            let remaining = wait_deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                let kind = if started.elapsed() >= timeouts.total {
                    "total"
                } else if last_progress.elapsed() >= timeouts.idle {
                    "idle"
                } else {
                    "read"
                };
                crate::diagnostics::event(
                    "model.stream_timeout",
                    serde_json::json!({"kind": kind, "output_bytes": state.text.len()}),
                );
                return Err((true, format!("Model stream timed out ({kind}).")));
            }
            match rx.recv_timeout(remaining.min(CANCEL_POLL)) {
                Ok(Ok(Some(line))) => break line,
                Ok(Ok(None)) => {
                    dispatch(
                        &mut event_name,
                        &mut data_buf,
                        &mut state,
                        &mut last_progress,
                    )?;
                    break String::new();
                }
                Ok(Err((is_timeout, msg))) => {
                    crate::diagnostics::event(
                        "model.stream_error",
                        serde_json::json!({"timeout": is_timeout, "output_bytes": state.text.len()}),
                    );
                    return Err((true, msg));
                }
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => continue,
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                    dispatch(
                        &mut event_name,
                        &mut data_buf,
                        &mut state,
                        &mut last_progress,
                    )?;
                    break String::new();
                }
            }
        };
        if line.is_empty() {
            break;
        }
        let trimmed = line.trim_end_matches(['\r', '\n']);
        if trimmed.is_empty() {
            dispatch(
                &mut event_name,
                &mut data_buf,
                &mut state,
                &mut last_progress,
            )?;
            if state.done {
                break;
            }
            continue;
        }
        if trimmed.starts_with(':') {
            // SSE comment / keep-alive heartbeat (e.g. ": OPENROUTER PROCESSING").
            // Intentionally does NOT refresh last_progress so stalled upstreams fail fast.
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("event:") {
            event_name = rest.trim().to_owned();
        } else if let Some(rest) = trimmed.strip_prefix("data:") {
            if !data_buf.is_empty() {
                data_buf.push('\n');
            }
            data_buf.push_str(rest.strip_prefix(' ').unwrap_or(rest));
        }
    }

    let trimmed = state.text.trim().to_owned();
    crate::diagnostics::event("model.response", state.diagnostics(&trimmed));
    if trimmed.is_empty() {
        let msg = if state.has_error {
            "Model stream returned an error."
        } else {
            "Model returned an empty response."
        };
        return Err((true, msg.into()));
    }
    Ok(trimmed)
}

// Select only diagnostic fields; never store headers, request bodies, reasoning,
// or arbitrary provider error messages (which may echo credentials).
fn response_diagnostics(payload: &serde_json::Value, text: &str) -> serde_json::Value {
    serde_json::json!({
        "actual_model": payload["model"],
        "finish_reason": payload.pointer("/choices/0/finish_reason").unwrap_or(&serde_json::Value::Null),
        "stop_reason": payload["stop_reason"],
        "status": payload["status"],
        "incomplete_reason": payload.pointer("/incomplete_details/reason").unwrap_or(&serde_json::Value::Null),
        "prompt_tokens": payload.pointer("/usage/prompt_tokens").or_else(|| payload.pointer("/usage/input_tokens")),
        "completion_tokens": payload.pointer("/usage/completion_tokens").or_else(|| payload.pointer("/usage/output_tokens")),
        "reasoning_tokens": payload.pointer("/usage/completion_tokens_details/reasoning_tokens"),
        "has_error": payload.get("error").is_some_and(|v| !v.is_null()),
        "has_refusal": payload.pointer("/choices/0/message/refusal").is_some_and(|v| !v.is_null()),
        "output_bytes": text.len(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::{Read, Write},
        net::TcpListener,
    };

    #[test]
    fn diagnostics_capture_empty_reasoning_exhaustion_without_private_fields() {
        let payload = serde_json::json!({
            "model":"routed-model", "api_key":"secret-key",
            "choices":[{"finish_reason":"length", "message":{
                "content":"", "reasoning":"private reasoning", "refusal":null
            }}],
            "usage":{"completion_tokens":4096,"completion_tokens_details":{"reasoning_tokens":4096}},
            "error":{"message":"secret-key"}
        });
        let diagnostic = response_diagnostics(&payload, "");
        assert_eq!(diagnostic["actual_model"], "routed-model");
        assert_eq!(diagnostic["finish_reason"], "length");
        assert_eq!(diagnostic["reasoning_tokens"], 4096);
        assert_eq!(diagnostic["output_bytes"], 0);
        assert_eq!(diagnostic["has_error"], true);
        let serialized = diagnostic.to_string();
        assert!(!serialized.contains("secret-key"));
        assert!(!serialized.contains("private reasoning"));
    }

    #[test]
    fn direct_selection_sends_registered_endpoint_model_key_and_messages() {
        for protocol in [
            Protocol::OpenaiChat,
            Protocol::OpenaiResponses,
            Protocol::Anthropic,
        ] {
            check_direct_request(protocol);
        }
    }

    fn check_direct_request(protocol: Protocol) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}/v1/", listener.local_addr().unwrap());
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let mut bytes = Vec::new();
            let (header_end, content_length) = loop {
                let mut buf = [0; 1024];
                let n = stream.read(&mut buf).unwrap();
                assert!(n > 0);
                bytes.extend_from_slice(&buf[..n]);
                if let Some(end) = bytes.windows(4).position(|w| w == b"\r\n\r\n") {
                    let headers = String::from_utf8_lossy(&bytes[..end]).to_lowercase();
                    let len: usize = headers
                        .lines()
                        .find_map(|line| line.strip_prefix("content-length: "))
                        .unwrap()
                        .parse()
                        .unwrap();
                    break (end + 4, len);
                }
            };
            while bytes.len() < header_end + content_length {
                let mut buf = [0; 4096];
                let n = stream.read(&mut buf).unwrap();
                assert!(n > 0);
                bytes.extend_from_slice(&buf[..n]);
            }
            let response = match protocol {
                Protocol::OpenaiChat => {
                    r#"{"choices":[{"message":{"content":"feat: 恢复直连模型"}}]}"#
                }
                Protocol::OpenaiResponses => {
                    r#"{"output":[{"type":"message","content":[{"type":"output_text","text":"feat: 恢复直连模型"}]}]}"#
                }
                Protocol::Anthropic => {
                    r#"{"content":[{"type":"text","text":"feat: 恢复直连模型"}]}"#
                }
            };
            write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", response.len(), response).unwrap();
            bytes
        });
        let mut settings = crate::projects::Projects::default();
        settings
            .register_model(ModelConfig {
                protocol,
                name: "local mock".into(),
                base_url: base,
                model: "test-model".into(),
                api_key: Some("test-key".into()),
                max_tokens: 4096,
            })
            .unwrap();
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(
            generate_using(&settings, dir.path(), "system prompt", "staged diff", None).unwrap(),
            "feat: 恢复直连模型"
        );
        let bytes = server.join().unwrap();
        let request = String::from_utf8(bytes).unwrap();
        let path = match protocol {
            Protocol::OpenaiChat => "chat/completions",
            Protocol::OpenaiResponses => "responses",
            Protocol::Anthropic => "messages",
        };
        assert!(request.starts_with(&format!("POST /v1/{path} HTTP/1.1")));
        let headers = request.to_lowercase();
        if protocol == Protocol::Anthropic {
            assert!(headers.contains("x-api-key: test-key"));
            assert!(headers.contains("anthropic-version: 2023-06-01"));
            assert!(!headers.contains("authorization:"));
        } else {
            assert!(headers.contains("authorization: bearer test-key"));
        }
        let body: serde_json::Value =
            serde_json::from_str(request.split_once("\r\n\r\n").unwrap().1).unwrap();
        assert_eq!(body["model"], "test-model");
        assert_eq!(
            body,
            request_body(&settings.direct_models[0], "system prompt", "staged diff")
        );
        assert_eq!(body["stream"], true);
    }

    #[test]
    fn protocols_use_distinct_wire_formats() {
        for (protocol, path, payload, expected) in [
            (
                Protocol::OpenaiResponses,
                "responses",
                serde_json::json!({"output":[{"type":"reasoning"},{"type":"message","content":[{"type":"output_text","text":"hello"}]}]}),
                "hello",
            ),
            (
                Protocol::Anthropic,
                "messages",
                serde_json::json!({"content":[{"type":"thinking","thinking":"private"},{"type":"text","text":"hello"}]}),
                "hello",
            ),
        ] {
            for base in ["http://localhost:8790", "http://localhost:8790/v1/"] {
                assert_eq!(
                    endpoint(base, protocol),
                    format!("http://localhost:8790/v1/{path}")
                );
            }
            let full = format!("http://localhost:8790/v1/{path}");
            assert_eq!(endpoint(&full, protocol), full);
            assert_eq!(response_text(&payload, protocol), expected);
            let config = ModelConfig {
                protocol,
                name: "test".into(),
                base_url: full,
                model: "test".into(),
                api_key: None,
                max_tokens: 128,
            };
            let body = request_body(&config, "system", "user");
            if protocol == Protocol::Anthropic {
                assert_eq!(body["system"], "system");
                assert_eq!(body["messages"][0]["content"], "user");
                assert_eq!(body["max_tokens"], 128);
            } else {
                assert_eq!(body["instructions"], "system");
                assert_eq!(body["input"], "user");
                assert_eq!(body["max_output_tokens"], 128);
                assert!(body.get("max_tokens").is_none());
            }
        }
        let config: ModelConfig = serde_json::from_value(serde_json::json!({
            "name":"old","base_url":"http://localhost/v1","model":"test"
        }))
        .unwrap();
        assert_eq!(config.protocol, Protocol::OpenaiChat);
    }

    #[test]
    fn endpoints_and_invalid_registration() {
        assert_eq!(
            endpoint("https://example.test/v1/", Protocol::OpenaiChat),
            "https://example.test/v1/chat/completions"
        );
        assert_eq!(
            endpoint(
                "https://example.test/v1/chat/completions",
                Protocol::OpenaiChat
            ),
            "https://example.test/v1/chat/completions"
        );
        for url in [
            "",
            "ftp://example.test",
            "https://user:password@example.test",
            "https://example.test?api_key=secret",
        ] {
            let mut model = ModelConfig {
                protocol: Protocol::default(),
                name: "test".into(),
                base_url: url.into(),
                model: "m".into(),
                api_key: None,
                max_tokens: 4096,
            };
            assert!(model.validate().is_err());
        }
    }

    #[test]
    fn retries_on_truncated_body_whitespace_only_and_eof_json() {
        for first_response in [
            // Connection dropped mid-chunked body (reqwest body decode error)
            "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nContent-Type: application/json\r\n\r\n5\r\n{\"id\"",
            // OpenRouter keep-alive whitespace only before closing
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 4\r\n\r\n   \n",
            // Truncated JSON (EOF)
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 10\r\n\r\n{\"choices\"",
        ] {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let base = format!("http://{}/v1", listener.local_addr().unwrap());
            let first = first_response.to_string();
            let server = std::thread::spawn(move || {
                for attempt in 0..2 {
                    let (mut stream, _) = listener.accept().unwrap();
                    stream
                        .set_read_timeout(Some(Duration::from_secs(5)))
                        .unwrap();
                    let mut buf = [0; 2048];
                    let _ = stream.read(&mut buf);
                    if attempt == 0 {
                        stream.write_all(first.as_bytes()).unwrap();
                    } else {
                        let ok_body = r#"{"choices":[{"message":{"content":"feat: retry ok"}}]}"#;
                        let resp = format!(
                            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                            ok_body.len(),
                            ok_body
                        );
                        stream.write_all(resp.as_bytes()).unwrap();
                    }
                    stream.flush().unwrap();
                }
            });
            let config = ModelConfig {
                protocol: Protocol::OpenaiChat,
                name: "local mock".into(),
                base_url: base,
                model: "test-model".into(),
                api_key: None,
                max_tokens: 128,
            };
            let output = generate(&config, "sys", "usr").unwrap();
            assert_eq!(output, "feat: retry ok");
            server.join().unwrap();
        }
    }

    #[test]
    fn non_eof_invalid_json_fails_without_retrying() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}/v1", listener.local_addr().unwrap());
        let attempts = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let count = attempts.clone();
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            count.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            let mut buf = [0; 2048];
            let _ = stream.read(&mut buf);
            let html = "<html>bad gateway</html>";
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                html.len(),
                html
            );
            stream.write_all(resp.as_bytes()).unwrap();
            stream.flush().unwrap();
        });
        let config = ModelConfig {
            protocol: Protocol::OpenaiChat,
            name: "local mock".into(),
            base_url: base,
            model: "test-model".into(),
            api_key: None,
            max_tokens: 128,
        };
        let err = generate(&config, "sys", "usr").unwrap_err();
        assert!(err.contains("Cannot parse model response"));
        assert_eq!(attempts.load(std::sync::atomic::Ordering::SeqCst), 1);
        server.join().unwrap();
    }

    #[test]
    fn sse_streaming_works_across_all_three_protocols() {
        let cases = [
            (
                Protocol::OpenaiChat,
                concat!(
                    ": OPENROUTER PROCESSING\n\n",
                    "data: {\"model\":\"free/reasoner\",\"choices\":[{\"delta\":{\"reasoning\":\"thinking...\"}}]}\n\n",
                    "data: {\"model\":\"free/reasoner\",\"choices\":[{\"delta\":{\"content\":\"feat: \"}}]}\n\n",
                    "data: {\"model\":\"free/reasoner\",\"choices\":[{\"delta\":{\"content\":\"支持 SSE 流式输出\"},\"finish_reason\":\"stop\"}],\"usage\":{\"prompt_tokens\":10,\"completion_tokens\":20}}\n\n",
                    "data: [DONE]\n\n"
                ),
            ),
            (
                Protocol::OpenaiResponses,
                concat!(
                    "event: response.created\n",
                    "data: {\"type\":\"response.created\",\"response\":{\"model\":\"gpt-test\"}}\n\n",
                    "event: response.output_text.delta\n",
                    "data: {\"type\":\"response.output_text.delta\",\"delta\":\"feat: \"}\n\n",
                    "event: response.output_text.delta\n",
                    "data: {\"type\":\"response.output_text.delta\",\"delta\":\"支持 SSE 流式输出\"}\n\n",
                    "event: response.completed\n",
                    "data: {\"type\":\"response.completed\",\"response\":{\"model\":\"gpt-test\",\"status\":\"completed\",\"usage\":{\"input_tokens\":10,\"output_tokens\":20}}}\n\n"
                ),
            ),
            (
                Protocol::Anthropic,
                concat!(
                    "event: message_start\n",
                    "data: {\"type\":\"message_start\",\"message\":{\"model\":\"claude-test\",\"usage\":{\"input_tokens\":10}}}\n\n",
                    "event: content_block_delta\n",
                    "data: {\"type\":\"content_block_delta\",\"delta\":{\"type\":\"thinking_delta\",\"thinking\":\"hmm\"}}\n\n",
                    "event: content_block_delta\n",
                    "data: {\"type\":\"content_block_delta\",\"delta\":{\"type\":\"text_delta\",\"text\":\"feat: \"}}\n\n",
                    "event: content_block_delta\n",
                    "data: {\"type\":\"content_block_delta\",\"delta\":{\"type\":\"text_delta\",\"text\":\"支持 SSE 流式输出\"}}\n\n",
                    "event: message_delta\n",
                    "data: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"end_turn\"},\"usage\":{\"output_tokens\":20}}\n\n",
                    "event: message_stop\n",
                    "data: {\"type\":\"message_stop\"}\n\n"
                ),
            ),
        ];
        for (protocol, sse_body) in cases {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let base = format!("http://{}/v1", listener.local_addr().unwrap());
            let body = sse_body.to_string();
            let server = std::thread::spawn(move || {
                let (mut stream, _) = listener.accept().unwrap();
                let mut buf = [0; 2048];
                let _ = stream.read(&mut buf);
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream; charset=utf-8\r\nConnection: close\r\n\r\n{}",
                    body
                );
                stream.write_all(resp.as_bytes()).unwrap();
                stream.flush().unwrap();
            });
            let config = ModelConfig {
                protocol,
                name: "local sse".into(),
                base_url: base,
                model: "test-model".into(),
                api_key: None,
                max_tokens: 128,
            };
            assert_eq!(
                generate(&config, "sys", "usr").unwrap(),
                "feat: 支持 SSE 流式输出"
            );
            server.join().unwrap();
        }
    }

    #[test]
    fn sse_keepalive_only_stall_triggers_idle_timeout_and_retries() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}/v1", listener.local_addr().unwrap());
        let server = std::thread::spawn(move || {
            for attempt in 0..2 {
                let (mut stream, _) = listener.accept().unwrap();
                let mut buf = [0; 2048];
                let _ = stream.read(&mut buf);
                let headers = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nConnection: close\r\n\r\n";
                stream.write_all(headers.as_bytes()).unwrap();
                stream.flush().unwrap();
                if attempt == 0 {
                    // Emit only OpenRouter-style keepalive comments until client disconnects.
                    for _ in 0..15 {
                        if stream.write_all(b": OPENROUTER PROCESSING\n\n").is_err() {
                            break;
                        }
                        let _ = stream.flush();
                        std::thread::sleep(Duration::from_millis(50));
                    }
                } else {
                    let ok = "data: {\"choices\":[{\"delta\":{\"content\":\"feat: recovered after stall\"},\"finish_reason\":\"stop\"}]}\n\ndata: [DONE]\n\n";
                    stream.write_all(ok.as_bytes()).unwrap();
                    stream.flush().unwrap();
                }
            }
        });
        let config = ModelConfig {
            protocol: Protocol::OpenaiChat,
            name: "local sse".into(),
            base_url: base,
            model: "test-model".into(),
            api_key: None,
            max_tokens: 128,
        };
        let timeouts = Timeouts {
            connect: Duration::from_secs(2),
            read: Duration::from_secs(2),
            idle: Duration::from_millis(200),
            total: Duration::from_secs(5),
        };
        let output = generate_with_timeouts(&config, "sys", "usr", timeouts).unwrap();
        assert_eq!(output, "feat: recovered after stall");
        server.join().unwrap();
    }

    #[test]
    fn sse_steady_reasoning_stream_succeeds_past_idle_timeout() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}/v1", listener.local_addr().unwrap());
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buf = [0; 2048];
            let _ = stream.read(&mut buf);
            let headers =
                "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nConnection: close\r\n\r\n";
            stream.write_all(headers.as_bytes()).unwrap();
            stream.flush().unwrap();
            // Total duration ~400ms (> idle 200ms), but each reasoning chunk arrives every 80ms.
            for _ in 0..5 {
                stream
                    .write_all(b"data: {\"choices\":[{\"delta\":{\"reasoning\":\"step\"}}]}\n\n")
                    .unwrap();
                stream.flush().unwrap();
                std::thread::sleep(Duration::from_millis(80));
            }
            stream
                .write_all(b"data: {\"choices\":[{\"delta\":{\"content\":\"feat: slow reasoning ok\"},\"finish_reason\":\"stop\"}]}\n\ndata: [DONE]\n\n")
                .unwrap();
            stream.flush().unwrap();
        });
        let config = ModelConfig {
            protocol: Protocol::OpenaiChat,
            name: "local sse".into(),
            base_url: base,
            model: "test-model".into(),
            api_key: None,
            max_tokens: 128,
        };
        let timeouts = Timeouts {
            connect: Duration::from_secs(2),
            read: Duration::from_secs(2),
            idle: Duration::from_millis(200),
            total: Duration::from_secs(5),
        };
        let output = generate_with_timeouts(&config, "sys", "usr", timeouts).unwrap();
        assert_eq!(output, "feat: slow reasoning ok");
        server.join().unwrap();
    }
}
