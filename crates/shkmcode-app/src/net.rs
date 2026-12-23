//! 后台网络线程：聊天流式请求（含本地工具循环）、拉取模型列表、抓取网页正文。
//!
//! 全部通过 mpsc 通道向 UI 线程回报 [`NetEvent`]；取消标志由 UI 持有，流式读取时轮询。

use std::io::Read;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::Arc;
use std::time::Duration;

use serde_json::Value;
use shkmcode_core::chat::{
    self, build_chat_request, build_models_request, parse_stream_data, SseParser,
    ToolCallAccumulator,
};
use shkmcode_core::permission::{catastrophic_rm, ToolPermissionPolicyEngine, PI_ROUTE_AUTO_APPROVE};
use shkmcode_core::providers::{models_url, ProviderKind};
use shkmcode_core::reasoning::ReasoningEffort;
use shkmcode_core::session::{Message, Role, ToolCall};
use shkmcode_core::tools::{tool_specs, Workspace};

/// 抓取到的网页正文（浏览器页用）。
#[derive(Clone, Debug)]
pub struct PageInfo {
    pub url: String,
    pub status: u16,
    pub title: String,
    pub text: String,
}

#[derive(Clone, Debug)]
pub enum ChatEvent {
    /// 流式增量（文本 / 思考）。
    Delta { text: String, reasoning: String },
    /// 一轮响应结束：最终文本、思考与（可能为空的）工具调用。
    RoundFinished {
        text: String,
        reasoning: String,
        tool_calls: Vec<ToolCall>,
    },
    /// 某次本地工具执行完成。
    ToolResult {
        call: ToolCall,
        output: String,
        is_error: bool,
    },
    /// 整个请求（含全部工具轮次）结束。
    Done { error: Option<String> },
}

#[derive(Clone, Debug)]
pub enum NetEvent {
    Chat { session_id: u64, event: ChatEvent },
    Models { provider_id: String, result: Result<Vec<String>, String> },
    Page { url: String, result: Result<PageInfo, String> },
}

pub struct ChatJob {
    pub session_id: u64,
    pub kind: ProviderKind,
    pub base_url: String,
    pub api_key: String,
    pub model: String,
    pub messages: Vec<Message>,
    pub effort: ReasoningEffort,
    pub thinking: bool,
    pub stream: bool,
    pub safety_interception_disabled: bool,
    pub workspace: Workspace,
}

const MAX_TOOL_ROUNDS: usize = 8;

fn build_agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .http_status_as_error(false)
        .timeout_connect(Some(Duration::from_secs(20)))
        .timeout_recv_response(Some(Duration::from_secs(180)))
        .timeout_per_read(Some(Duration::from_secs(120)))
        .timeout_global(Some(Duration::from_secs(900)))
        .build()
        .into()
}

fn emit(tx: &Sender<NetEvent>, ev: NetEvent) {
    let _ = tx.send(ev);
}

/// 启动聊天任务（后台线程）。事件按 [NetEvent::Chat] 回报。
pub fn spawn_chat(job: ChatJob, tx: Sender<NetEvent>, cancel: Arc<AtomicBool>) {
    std::thread::spawn(move || {
        let session_id = job.session_id;
        let result = run_chat(&job, &tx, &cancel);
        let error = result.err();
        emit(
            &tx,
            NetEvent::Chat {
                session_id,
                event: ChatEvent::Done { error },
            },
        );
    });
}

fn run_chat(job: &ChatJob, tx: &Sender<NetEvent>, cancel: &AtomicBool) -> Result<(), String> {
    let agent = build_agent();
    let tools = tool_specs();
    let engine = ToolPermissionPolicyEngine::with_auto_approve(PI_ROUTE_AUTO_APPROVE);
    let mut history: Vec<Message> = job.messages.clone();

    for _round in 0..MAX_TOOL_ROUNDS {
        if cancel.load(Ordering::Relaxed) {
            return Ok(());
        }
        let spec = build_chat_request(
            job.kind,
            &job.base_url,
            &job.api_key,
            &job.model,
            &history,
            job.effort,
            job.thinking,
            &tools,
            job.stream,
        );
        let body = spec.body.clone().unwrap_or(Value::Null);
        let mut req = agent.post(&spec.url).header("User-Agent", "ShkmCode/3.0");
        for (name, value) in &spec.headers {
            req = req.header(name.as_str(), value.as_str());
        }
        let resp = req
            .send_json(&body)
            .map_err(|e| format!("网络请求失败：{e}"))?;
        let status = resp.status().as_u16();
        let mut resp = resp;
        if status >= 400 {
            let text = resp.body_mut().read_to_string().unwrap_or_default();
            let message = serde_json::from_str::<Value>(&text)
                .ok()
                .and_then(|v| chat::extract_error(&v))
                .unwrap_or_else(|| text.chars().take(300).collect());
            return Err(format!("HTTP {status}：{message}"));
        }

        let mut text = String::new();
        let mut reasoning = String::new();
        let calls: Vec<ToolCall>;

        if job.stream {
            let mut parser = SseParser::default();
            let mut acc = ToolCallAccumulator::default();
            let mut pending: Vec<u8> = Vec::new();
            let mut done = false;
            {
                let mut reader = resp.body_mut().as_reader();
                let mut buf = [0u8; 4096];
                loop {
                    if cancel.load(Ordering::Relaxed) {
                        break;
                    }
                    match reader.read(&mut buf) {
                        Ok(0) => break,
                        Ok(n) => {
                            pending.extend_from_slice(&buf[..n]);
                            let chunk = drain_utf8(&mut pending);
                            for data in parser.feed(&chunk) {
                                if process_stream_data(
                                    job.kind,
                                    &data,
                                    &mut text,
                                    &mut reasoning,
                                    &mut acc,
                                    &mut done,
                                    session_id(job),
                                    tx,
                                )? {
                                    done = true;
                                    break;
                                }
                            }
                            if done {
                                break;
                            }
                        }
                        Err(e) => {
                            if cancel.load(Ordering::Relaxed) {
                                break;
                            }
                            return Err(format!("读取响应流失败：{e}"));
                        }
                    }
                }
                if !done && !cancel.load(Ordering::Relaxed) {
                    // 冲刷剩余缓冲与尾部事件
                    let tail = drain_utf8(&mut pending);
                    let mut events = parser.feed(&tail);
                    events.extend(parser.finish());
                    for data in events {
                        let _ = process_stream_data(
                            job.kind,
                            &data,
                            &mut text,
                            &mut reasoning,
                            &mut acc,
                            &mut done,
                            session_id(job),
                            tx,
                        )?;
                    }
                }
            }
            calls = acc.finish();
        } else {
            let body_text = resp
                .body_mut()
                .read_to_string()
                .map_err(|e| format!("读取响应失败：{e}"))?;
            let value: Value =
                serde_json::from_str(&body_text).map_err(|e| format!("响应不是合法 JSON：{e}"))?;
            let parsed = chat::parse_completion(job.kind, &value)?;
            text = parsed.text;
            reasoning = parsed.reasoning;
            calls = parsed.tool_calls;
        }

        emit(
            tx,
            NetEvent::Chat {
                session_id: session_id(job),
                event: ChatEvent::RoundFinished {
                    text: text.clone(),
                    reasoning: reasoning.clone(),
                    tool_calls: calls.clone(),
                },
            },
        );

        if calls.is_empty() {
            return Ok(());
        }

        history.push(Message {
            role: Role::Assistant,
            content: text,
            reasoning: if reasoning.is_empty() {
                None
            } else {
                Some(reasoning)
            },
            tool_calls: calls.clone(),
            tool_call_id: None,
            tool_name: None,
            created_at: Some(shkmcode_core::session::unix_now()),
            is_error: false,
        });

        for call in &calls {
            if cancel.load(Ordering::Relaxed) {
                return Ok(());
            }
            let (output, is_error) = execute_tool_guarded(job, &engine, call);
            emit(
                tx,
                NetEvent::Chat {
                    session_id: session_id(job),
                    event: ChatEvent::ToolResult {
                        call: call.clone(),
                        output: output.clone(),
                        is_error,
                    },
                },
            );
            history.push(Message::tool_result(call, output, is_error));
        }
    }
    Err(format!("工具调用超过 {MAX_TOOL_ROUNDS} 轮，已停止"))
}

fn session_id(job: &ChatJob) -> u64 {
    job.session_id
}

/// 执行一次工具调用。Pi 路线默认全部放行；对 `run_command` 额外保留灾难性 rm 防护
/// （可通过「禁用安全拦截」关闭，对应 Kotlin 版 AUTO 模式的安全拦截设置）。
fn execute_tool_guarded(
    job: &ChatJob,
    engine: &ToolPermissionPolicyEngine,
    call: &ToolCall,
) -> (String, bool) {
    if !engine.auto_approve_all() {
        return ("错误：非自动放行模式未实现交互审批".to_string(), true);
    }
    if call.name == "run_command" && !job.safety_interception_disabled {
        let command = serde_json::from_str::<Value>(&call.arguments)
            .ok()
            .and_then(|v| v.get("command").and_then(|c| c.as_str()).map(|s| s.to_string()))
            .unwrap_or_default();
        if let Some(reason) = catastrophic_rm(&command) {
            return (format!("错误：{reason}"), true);
        }
    }
    job.workspace.execute(&call.name, &call.arguments)
}

/// 处理一个 SSE data 负载；返回 true 表示流已结束。
#[allow(clippy::too_many_arguments)]
fn process_stream_data(
    kind: ProviderKind,
    data: &str,
    text: &mut String,
    reasoning: &mut String,
    acc: &mut ToolCallAccumulator,
    done: &mut bool,
    sid: u64,
    tx: &Sender<NetEvent>,
) -> Result<bool, String> {
    let delta = parse_stream_data(kind, data);
    if let Some(err) = delta.error {
        return Err(format!("服务端返回错误：{err}"));
    }
    let mut changed = false;
    if let Some(t) = delta.text {
        text.push_str(&t);
        changed = true;
        emit(
            tx,
            NetEvent::Chat {
                session_id: sid,
                event: ChatEvent::Delta {
                    text: t,
                    reasoning: String::new(),
                },
            },
        );
    }
    if let Some(r) = delta.reasoning {
        reasoning.push_str(&r);
        changed = true;
        emit(
            tx,
            NetEvent::Chat {
                session_id: sid,
                event: ChatEvent::Delta {
                    text: String::new(),
                    reasoning: r,
                },
            },
        );
    }
    let _ = changed;
    acc.apply(&delta.tool_deltas);
    if delta.done {
        *done = true;
        return Ok(true);
    }
    Ok(false)
}

/// 增量 UTF-8 解码：保留不完整的多字节尾部，非法字节替换为 U+FFFD。
fn drain_utf8(pending: &mut Vec<u8>) -> String {
    let mut out = String::new();
    loop {
        match std::str::from_utf8(pending) {
            Ok(s) => {
                out.push_str(s);
                pending.clear();
                break;
            }
            Err(err) => {
                let valid = err.valid_up_to();
                if valid > 0 {
                    if let Ok(s) = std::str::from_utf8(&pending[..valid]) {
                        out.push_str(s);
                    }
                    pending.drain(..valid);
                }
                match err.error_len() {
                    Some(len) => {
                        out.push('\u{FFFD}');
                        pending.drain(..len);
                    }
                    None => break,
                }
            }
        }
    }
    out
}

/// 拉取供应商模型列表。
pub fn spawn_fetch_models(
    provider_id: String,
    kind: ProviderKind,
    base_url: String,
    api_key: String,
    tx: Sender<NetEvent>,
) {
    std::thread::spawn(move || {
        let result = fetch_models(kind, &base_url, &api_key);
        emit(&tx, NetEvent::Models { provider_id, result });
    });
}

fn fetch_models(kind: ProviderKind, base_url: &str, api_key: &str) -> Result<Vec<String>, String> {
    if api_key.trim().is_empty() {
        return Err("请先填写 API Key".to_string());
    }
    let spec = build_models_request(kind, base_url, api_key);
    let _ = models_url(kind, base_url); // 端点规则与展示保持一致
    let agent = build_agent();
    let mut req = agent.get(&spec.url).header("User-Agent", "ShkmCode/3.0");
    for (name, value) in &spec.headers {
        req = req.header(name.as_str(), value.as_str());
    }
    let mut resp = req.call().map_err(|e| format!("网络请求失败：{e}"))?;
    let status = resp.status().as_u16();
    let body = resp
        .body_mut()
        .read_to_string()
        .map_err(|e| format!("读取响应失败：{e}"))?;
    if status >= 400 {
        let message = serde_json::from_str::<Value>(&body)
            .ok()
            .and_then(|v| chat::extract_error(&v))
            .unwrap_or_else(|| body.chars().take(200).collect());
        return Err(format!("HTTP {status}：{message}"));
    }
    chat::parse_models_str(kind, &body)
}

/// 抓取网页（浏览器页：纯 HTTP 读取正文，不执行 JS）。
pub fn spawn_fetch_page(url: String, tx: Sender<NetEvent>) {
    std::thread::spawn(move || {
        let result = fetch_page(&url);
        emit(&tx, NetEvent::Page { url, result });
    });
}

fn normalize_url(input: &str) -> String {
    let trimmed = input.trim();
    if trimmed.contains("://") {
        trimmed.to_string()
    } else {
        format!("https://{trimmed}")
    }
}

fn fetch_page(input: &str) -> Result<PageInfo, String> {
    let url = normalize_url(input);
    if url.trim().is_empty() || url == "https://" {
        return Err("请输入网址".to_string());
    }
    let agent = build_agent();
    let mut resp = agent
        .get(&url)
        .header(
            "User-Agent",
            "Mozilla/5.0 (Linux; Android 16) AppleWebKit/537.36 (KHTML, like Gecko) ShkmCode/3.0",
        )
        .header("Accept", "text/html,application/xhtml+xml,text/plain,*/*")
        .call()
        .map_err(|e| format!("请求失败：{e}"))?;
    let status = resp.status().as_u16();
    let body = resp
        .body_mut()
        .read_to_string()
        .map_err(|e| format!("读取网页失败：{e}"))?;
    if status >= 400 {
        return Err(format!("HTTP {status}"));
    }
    let (title, text) = html_to_text(&body);
    let text: String = text.chars().take(60_000).collect();
    Ok(PageInfo {
        url,
        status,
        title,
        text,
    })
}

fn find_between(hay: &str, open: &str, close: &str) -> Option<(usize, usize)> {
    let s = hay.find(open)?;
    let e_rel = hay[s..].find(close)?;
    Some((s, s + e_rel))
}

fn decode_entities(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(pos) = rest.find('&') {
        out.push_str(&rest[..pos]);
        let after = &rest[pos..];
        if let Some(semi) = after[..after.len().min(12)].find(';') {
            let entity = &after[1..semi];
            let decoded = match entity {
                "amp" => Some("&"),
                "lt" => Some("<"),
                "gt" => Some(">"),
                "quot" => Some("\""),
                "apos" | "#39" => Some("'"),
                "nbsp" => Some(" "),
                _ if entity.starts_with("#x") || entity.starts_with("#X") => {
                    u32::from_str_radix(&entity[2..], 16)
                        .ok()
                        .and_then(char::from_u32)
                        .map(|c| {
                            out.push(c);
                            ""
                        })
                }
                _ if entity.starts_with('#') => entity[1..]
                    .parse::<u32>()
                    .ok()
                    .and_then(char::from_u32)
                    .map(|c| {
                        out.push(c);
                        ""
                    }),
                _ => None,
            };
            if let Some(s) = decoded {
                out.push_str(s);
            } else {
                out.push_str(&after[..=semi]);
            }
            rest = &after[semi + 1..];
        } else {
            out.push('&');
            rest = &after[1..];
        }
    }
    out.push_str(rest);
    out
}

/// 简易 HTML → (title, 正文文本)。不追求完整解析，只保留可读正文。
pub fn html_to_text(html: &str) -> (String, String) {
    let lower = html.to_lowercase();
    let title = find_between(&lower, "<title", "</title>")
        .map(|range| {
            let open_end = html[range.0..].find('>').map(|i| range.0 + i + 1).unwrap_or(range.0);
            decode_entities(&html[open_end..range.1]).trim().to_string()
        })
        .unwrap_or_default();

    let mut cleaned = String::with_capacity(html.len());
    let mut i = 0usize;
    let bytes = html.as_bytes();
    // 跳过 script/style/head 内容
    while i < bytes.len() {
        let rest_lower = &lower[i..];
        let skip_tag = ["<script", "<style", "<noscript", "<!--"]
            .iter()
            .find(|t| rest_lower.starts_with(**t))
            .copied();
        if let Some(start_tag) = skip_tag {
            let end_marker = match start_tag {
                "<!--" => "-->",
                "<script" => "</script>",
                "<style" => "</style>",
                _ => "</noscript>",
            };
            if let Some(end_rel) = lower[i..].find(end_marker) {
                let end = i + end_rel + end_marker.len();
                i = end;
                continue;
            } else {
                break;
            }
        }
        if bytes[i] == b'<' {
            if let Some(rel) = lower[i..].find('>') {
                let tag = &lower[i + 1..i + rel];
                let tag_name: String = tag
                    .trim_start_matches('/')
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric())
                    .collect();
                if matches!(
                    tag_name.as_str(),
                    "br" | "p" | "div" | "li" | "tr" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6"
                        | "section" | "article" | "blockquote" | "pre" | "hr" | "title"
                ) {
                    cleaned.push('\n');
                } else {
                    cleaned.push(' ');
                }
                i = i + rel + 1;
                continue;
            }
            break;
        }
        let ch = html[i..].chars().next().unwrap_or(' ');
        cleaned.push(ch);
        i += ch.len_utf8();
    }
    let decoded = decode_entities(&cleaned);
    let mut lines: Vec<String> = Vec::new();
    for raw in decoded.lines() {
        let line = raw.split_whitespace().collect::<Vec<_>>().join(" ");
        if line.is_empty() {
            if !lines.last().map(|l: &String| l.is_empty()).unwrap_or(true) {
                lines.push(String::new());
            }
        } else {
            lines.push(line);
        }
    }
    (title, lines.join("\n").trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utf8_decoder_keeps_partial_tail() {
        let mut pending = vec![0xE4, 0xBD]; // "你" 的前两个字节
        assert_eq!(drain_utf8(&mut pending), "");
        pending.push(0xA0);
        assert_eq!(drain_utf8(&mut pending), "你");
        assert!(pending.is_empty());
    }

    #[test]
    fn utf8_decoder_replaces_invalid_bytes() {
        let mut pending = vec![0x61, 0xFF, 0x62];
        assert_eq!(drain_utf8(&mut pending), "a\u{FFFD}b");
    }

    #[test]
    fn html_extracts_title_and_text() {
        let html = "<html><head><title>ShkmCode &amp; Docs</title><style>body{}</style></head><body><h1>标题</h1><p>Hello <b>世界</b></p><script>alert(1)</script></body></html>";
        let (title, text) = html_to_text(html);
        assert_eq!(title, "ShkmCode & Docs");
        assert!(text.contains("标题"));
        assert!(text.contains("Hello 世界"));
        assert!(!text.contains("alert"));
        assert!(!text.contains("body{}"));
    }

    #[test]
    fn normalize_url_adds_scheme() {
        assert_eq!(normalize_url("example.com/a"), "https://example.com/a");
        assert_eq!(normalize_url("http://x.test"), "http://x.test");
    }
}
