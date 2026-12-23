//! 聊天协议层：三种供应商（OpenAI 兼容 / Anthropic / Gemini）的请求构造、
//! 非流式响应解析、SSE 流式事件解析、工具调用累积与模型列表解析。
//!
//! 纯逻辑、无网络依赖，便于单测覆盖（网络 I/O 由 app crate 的 `net` 模块负责）。

use serde_json::{json, Map, Value};

use crate::providers::{auth_headers, chat_url, models_url, ProviderKind};
use crate::reasoning::ReasoningEffort;
use crate::session::{Message, Role, ToolCall};
use crate::tools::ToolSpec;

/// 与实际 HTTP 客户端解耦的请求描述。
#[derive(Clone, Debug)]
pub struct HttpRequestSpec {
    pub method: &'static str,
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: Option<Value>,
}

fn header(headers: &mut Vec<(String, String)>, name: &str, value: &str) {
    headers.push((name.to_string(), value.to_string()));
}

fn json_headers(kind: ProviderKind, api_key: &str, stream: bool) -> Vec<(String, String)> {
    let mut headers = Vec::new();
    header(&mut headers, "Content-Type", "application/json");
    if stream {
        header(&mut headers, "Accept", "text/event-stream");
    }
    headers.extend(auth_headers(kind, api_key));
    headers
}

/// 构造一次聊天请求（流式或非流式）。
#[allow(clippy::too_many_arguments)]
pub fn build_chat_request(
    kind: ProviderKind,
    base_url: &str,
    api_key: &str,
    model: &str,
    messages: &[Message],
    effort: ReasoningEffort,
    thinking: bool,
    tools: &[ToolSpec],
    stream: bool,
) -> HttpRequestSpec {
    let url = chat_url(kind, base_url, model, stream);
    let body = match kind {
        ProviderKind::OpenAi => build_openai_body(model, messages, effort, thinking, tools, stream),
        ProviderKind::Anthropic => build_anthropic_body(model, messages, effort, thinking, tools, stream),
        ProviderKind::Gemini => build_gemini_body(messages, effort, thinking, tools),
    };
    HttpRequestSpec {
        method: "POST",
        url,
        headers: json_headers(kind, api_key, stream),
        body: Some(body),
    }
}

fn openai_messages(messages: &[Message]) -> Vec<Value> {
    messages
        .iter()
        .map(|m| match m.role {
            Role::System => json!({ "role": "system", "content": m.content }),
            Role::User => json!({ "role": "user", "content": m.content }),
            Role::Assistant => {
                if m.tool_calls.is_empty() {
                    json!({ "role": "assistant", "content": m.content })
                } else {
                    let calls: Vec<Value> = m
                        .tool_calls
                        .iter()
                        .map(|c| {
                            json!({
                                "id": c.id,
                                "type": "function",
                                "function": { "name": c.name, "arguments": c.arguments }
                            })
                        })
                        .collect();
                    let content = if m.content.is_empty() {
                        Value::Null
                    } else {
                        Value::String(m.content.clone())
                    };
                    json!({ "role": "assistant", "content": content, "tool_calls": calls })
                }
            }
            Role::Tool => json!({
                "role": "tool",
                "tool_call_id": m.tool_call_id.clone().unwrap_or_default(),
                "content": m.content
            }),
        })
        .collect()
}

fn build_openai_body(
    model: &str,
    messages: &[Message],
    effort: ReasoningEffort,
    thinking: bool,
    tools: &[ToolSpec],
    stream: bool,
) -> Value {
    let mut body = Map::new();
    body.insert("model".into(), json!(model));
    body.insert("stream".into(), json!(stream));
    body.insert("messages".into(), Value::Array(openai_messages(messages)));
    if thinking && effort != ReasoningEffort::None {
        body.insert("reasoning_effort".into(), json!(effort.api_value()));
    }
    if !tools.is_empty() {
        let defs: Vec<Value> = tools
            .iter()
            .map(|t| {
                json!({
                    "type": "function",
                    "function": {
                        "name": t.name,
                        "description": t.description,
                        "parameters": t.parameters
                    }
                })
            })
            .collect();
        body.insert("tools".into(), Value::Array(defs));
    }
    Value::Object(body)
}

/// Anthropic 要求 user/assistant 交替：合并相邻同角色消息的 content block 数组。
fn push_anthropic_block(list: &mut Vec<Value>, role: &str, block: Value) {
    if let Some(last) = list.last_mut() {
        if last["role"] == role {
            if let Some(arr) = last["content"].as_array_mut() {
                arr.push(block);
                return;
            }
        }
    }
    list.push(json!({ "role": role, "content": [block] }));
}

fn parse_tool_arguments(args: &str) -> Value {
    serde_json::from_str::<Value>(args).unwrap_or_else(|_| json!({}))
}

fn build_anthropic_body(
    model: &str,
    messages: &[Message],
    effort: ReasoningEffort,
    thinking: bool,
    tools: &[ToolSpec],
    stream: bool,
) -> Value {
    let mut system_parts: Vec<String> = Vec::new();
    let mut list: Vec<Value> = Vec::new();
    for m in messages {
        match m.role {
            Role::System => {
                if !m.content.trim().is_empty() {
                    system_parts.push(m.content.clone());
                }
            }
            Role::User => push_anthropic_block(&mut list, "user", json!({ "type": "text", "text": m.content })),
            Role::Assistant => {
                if !m.content.is_empty() {
                    push_anthropic_block(&mut list, "assistant", json!({ "type": "text", "text": m.content }));
                }
                for c in &m.tool_calls {
                    push_anthropic_block(
                        &mut list,
                        "assistant",
                        json!({
                            "type": "tool_use",
                            "id": c.id,
                            "name": c.name,
                            "input": parse_tool_arguments(&c.arguments)
                        }),
                    );
                }
                if m.content.is_empty() && m.tool_calls.is_empty() {
                    push_anthropic_block(&mut list, "assistant", json!({ "type": "text", "text": "" }));
                }
            }
            Role::Tool => push_anthropic_block(
                &mut list,
                "user",
                json!({
                    "type": "tool_result",
                    "tool_use_id": m.tool_call_id.clone().unwrap_or_default(),
                    "content": m.content
                }),
            ),
        }
    }
    if list.is_empty() {
        list.push(json!({ "role": "user", "content": [{ "type": "text", "text": "" }] }));
    }
    let mut body = Map::new();
    body.insert("model".into(), json!(model));
    body.insert("max_tokens".into(), json!(8192));
    body.insert("stream".into(), json!(stream));
    if !system_parts.is_empty() {
        body.insert("system".into(), json!(system_parts.join("\n\n")));
    }
    body.insert("messages".into(), Value::Array(list));
    if thinking && effort != ReasoningEffort::None {
        // 与 Kotlin 侧默认预算一致的轻量开启；不发送时由模型默认行为决定。
        body.insert(
            "thinking".into(),
            json!({ "type": "enabled", "budget_tokens": 4096 }),
        );
    }
    if !tools.is_empty() {
        let defs: Vec<Value> = tools
            .iter()
            .map(|t| {
                json!({
                    "name": t.name,
                    "description": t.description,
                    "input_schema": t.parameters
                })
            })
            .collect();
        body.insert("tools".into(), Value::Array(defs));
    }
    Value::Object(body)
}

fn push_gemini_parts(list: &mut Vec<Value>, role: &str, parts: Vec<Value>) {
    if parts.is_empty() {
        return;
    }
    if let Some(last) = list.last_mut() {
        if last["role"] == role {
            if let Some(arr) = last["parts"].as_array_mut() {
                arr.extend(parts);
                return;
            }
        }
    }
    list.push(json!({ "role": role, "parts": parts }));
}

fn gemini_thinking_budget(effort: ReasoningEffort) -> Option<u32> {
    match effort {
        ReasoningEffort::None => None,
        ReasoningEffort::Minimal => Some(512),
        ReasoningEffort::Low => Some(1024),
        ReasoningEffort::Medium => Some(8192),
        ReasoningEffort::High => Some(16384),
        ReasoningEffort::XHigh => Some(24576),
        ReasoningEffort::Max => Some(32768),
    }
}

fn build_gemini_body(
    messages: &[Message],
    effort: ReasoningEffort,
    thinking: bool,
    tools: &[ToolSpec],
) -> Value {
    let mut system_parts: Vec<String> = Vec::new();
    let mut contents: Vec<Value> = Vec::new();
    for m in messages {
        match m.role {
            Role::System => {
                if !m.content.trim().is_empty() {
                    system_parts.push(m.content.clone());
                }
            }
            Role::User => {
                push_gemini_parts(&mut contents, "user", vec![json!({ "text": m.content })]);
            }
            Role::Assistant => {
                let mut parts = Vec::new();
                if !m.content.is_empty() {
                    parts.push(json!({ "text": m.content }));
                }
                for c in &m.tool_calls {
                    parts.push(json!({
                        "functionCall": {
                            "name": c.name,
                            "args": parse_tool_arguments(&c.arguments)
                        }
                    }));
                }
                push_gemini_parts(&mut contents, "model", parts);
            }
            Role::Tool => {
                push_gemini_parts(
                    &mut contents,
                    "user",
                    vec![json!({
                        "functionResponse": {
                            "name": m.tool_name.clone().unwrap_or_default(),
                            "response": { "result": m.content }
                        }
                    })],
                );
            }
        }
    }
    let mut body = Map::new();
    body.insert("contents".into(), Value::Array(contents));
    if !system_parts.is_empty() {
        let parts: Vec<Value> = system_parts
            .iter()
            .map(|t| json!({ "text": t }))
            .collect();
        body.insert("systemInstruction".into(), json!({ "parts": parts }));
    }
    if !tools.is_empty() {
        let decls: Vec<Value> = tools
            .iter()
            .map(|t| {
                json!({
                    "name": t.name,
                    "description": t.description,
                    "parameters": t.parameters
                })
            })
            .collect();
        body.insert(
            "tools".into(),
            json!([{ "functionDeclarations": decls }]),
        );
    }
    if thinking {
        if let Some(budget) = gemini_thinking_budget(effort) {
            body.insert(
                "generationConfig".into(),
                json!({ "thinkingConfig": { "thinkingBudget": budget } }),
            );
        }
    }
    Value::Object(body)
}

// ── 模型列表 ────────────────────────────────────────────────────

/// GET 模型列表请求。
pub fn build_models_request(
    kind: ProviderKind,
    base_url: &str,
    api_key: &str,
) -> HttpRequestSpec {
    HttpRequestSpec {
        method: "GET",
        url: models_url(kind, base_url),
        headers: json_headers(kind, api_key, false),
        body: None,
    }
}

/// 解析模型列表响应（OpenAI / Anthropic `data[].id`，Gemini `models[].name`）。
pub fn parse_models(kind: ProviderKind, body: &Value) -> Result<Vec<String>, String> {
    if let Some(err) = body.get("error") {
        return Err(err_message(err));
    }
    let arr = match kind {
        ProviderKind::Gemini => body.get("models").and_then(|v| v.as_array()),
        _ => body.get("data").and_then(|v| v.as_array()),
    }
    .ok_or_else(|| "响应缺少模型列表字段（data / models）".to_string())?;
    let mut out: Vec<String> = arr
        .iter()
        .filter_map(|item| {
            let key = if kind == ProviderKind::Gemini { "name" } else { "id" };
            item.get(key).and_then(|v| v.as_str()).map(|s| {
                if kind == ProviderKind::Gemini {
                    s.trim_start_matches("models/").to_string()
                } else {
                    s.to_string()
                }
            })
        })
        .filter(|s| !s.is_empty())
        .collect();
    out.sort();
    out.dedup();
    Ok(out)
}

pub fn parse_models_str(kind: ProviderKind, body: &str) -> Result<Vec<String>, String> {
    let value: Value = serde_json::from_str(body).map_err(|e| format!("响应不是合法 JSON：{e}"))?;
    parse_models(kind, &value)
}

fn err_message(err: &Value) -> String {
    match err {
        Value::String(s) => s.clone(),
        Value::Object(o) => o
            .get("message")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
            .unwrap_or_else(|| err.to_string()),
        other => other.to_string(),
    }
}

/// 从 JSON 错误响应提取可读消息。
pub fn extract_error(body: &Value) -> Option<String> {
    body.get("error").map(err_message).or_else(|| {
        body.get("message")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
    })
}

// ── 非流式响应 ──────────────────────────────────────────────────

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CompletionResult {
    pub text: String,
    pub reasoning: String,
    pub tool_calls: Vec<ToolCall>,
}

/// 解析一次完整的非流式响应。
pub fn parse_completion(kind: ProviderKind, body: &Value) -> Result<CompletionResult, String> {
    if let Some(err) = body.get("error") {
        return Err(err_message(err));
    }
    match kind {
        ProviderKind::OpenAi => parse_openai_completion(body),
        ProviderKind::Anthropic => parse_anthropic_completion(body),
        ProviderKind::Gemini => parse_gemini_completion(body),
    }
}

fn parse_openai_completion(body: &Value) -> Result<CompletionResult, String> {
    let choice = body
        .get("choices")
        .and_then(|c| c.get(0))
        .ok_or_else(|| "响应缺少 choices".to_string())?;
    let message = choice.get("message").cloned().unwrap_or_else(|| json!({}));
    let text = message
        .get("content")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let reasoning = message
        .get("reasoning_content")
        .or_else(|| message.get("reasoning"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let tool_calls = message
        .get("tool_calls")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .enumerate()
                .map(|(i, call)| {
                    let f = call.get("function").cloned().unwrap_or_else(|| json!({}));
                    ToolCall {
                        id: call
                            .get("id")
                            .and_then(|v| v.as_str())
                            .map(|s| s.to_string())
                            .unwrap_or_else(|| format!("call-{i}")),
                        name: f
                            .get("name")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string(),
                        arguments: f
                            .get("arguments")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string(),
                    }
                })
                .collect()
        })
        .unwrap_or_default();
    Ok(CompletionResult {
        text,
        reasoning,
        tool_calls,
    })
}

fn parse_anthropic_completion(body: &Value) -> Result<CompletionResult, String> {
    let mut result = CompletionResult::default();
    if let Some(blocks) = body.get("content").and_then(|v| v.as_array()) {
        for (i, block) in blocks.iter().enumerate() {
            match block.get("type").and_then(|v| v.as_str()).unwrap_or("") {
                "text" => {
                    if let Some(t) = block.get("text").and_then(|v| v.as_str()) {
                        result.text.push_str(t);
                    }
                }
                "thinking" => {
                    if let Some(t) = block.get("thinking").and_then(|v| v.as_str()) {
                        result.reasoning.push_str(t);
                    }
                }
                "tool_use" => {
                    let input = block.get("input").cloned().unwrap_or_else(|| json!({}));
                    result.tool_calls.push(ToolCall {
                        id: block
                            .get("id")
                            .and_then(|v| v.as_str())
                            .map(|s| s.to_string())
                            .unwrap_or_else(|| format!("toolu-{i}")),
                        name: block
                            .get("name")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string(),
                        arguments: input.to_string(),
                    });
                }
                _ => {}
            }
        }
    }
    Ok(result)
}

fn parse_gemini_completion(body: &Value) -> Result<CompletionResult, String> {
    let mut result = CompletionResult::default();
    let candidate = body
        .get("candidates")
        .and_then(|c| c.get(0))
        .ok_or_else(|| "响应缺少 candidates".to_string())?;
    let parts = candidate
        .get("content")
        .and_then(|c| c.get("parts"))
        .and_then(|p| p.as_array())
        .cloned()
        .unwrap_or_default();
    for (i, part) in parts.iter().enumerate() {
        if let Some(text) = part.get("text").and_then(|v| v.as_str()) {
            if part.get("thought").and_then(|v| v.as_bool()).unwrap_or(false) {
                result.reasoning.push_str(text);
            } else {
                result.text.push_str(text);
            }
        }
        if let Some(call) = part.get("functionCall") {
            let name = call
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let args = call.get("args").cloned().unwrap_or_else(|| json!({}));
            result.tool_calls.push(ToolCall {
                id: format!("gemini-{i}-{name}"),
                name,
                arguments: args.to_string(),
            });
        }
    }
    Ok(result)
}

// ── SSE 流式解析 ────────────────────────────────────────────────

/// 增量 SSE 行切分器：喂入解码后的文本，产出每个 `data:` 事件的负载。
#[derive(Default, Debug)]
pub struct SseParser {
    buf: String,
}

impl SseParser {
    pub fn feed(&mut self, chunk: &str) -> Vec<String> {
        self.buf.push_str(chunk);
        let mut out = Vec::new();
        while let Some(pos) = self.buf.find('\n') {
            let line: String = self.buf[..pos].trim_end_matches('\r').to_string();
            self.buf.drain(..=pos);
            Self::take_data_line(&line, &mut out);
        }
        out
    }

    pub fn finish(&mut self) -> Vec<String> {
        let mut out = Vec::new();
        if !self.buf.is_empty() {
            let rest = std::mem::take(&mut self.buf);
            for line in rest.split('\n') {
                Self::take_data_line(line.trim_end_matches('\r'), &mut out);
            }
        }
        out
    }

    fn take_data_line(line: &str, out: &mut Vec<String>) {
        if let Some(rest) = line.strip_prefix("data:") {
            let data = rest.trim();
            if !data.is_empty() {
                out.push(data.to_string());
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ToolDelta {
    pub index: usize,
    pub id: Option<String>,
    pub name: Option<String>,
    pub arguments: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct StreamDelta {
    pub text: Option<String>,
    pub reasoning: Option<String>,
    pub tool_deltas: Vec<ToolDelta>,
    pub done: bool,
    pub error: Option<String>,
}

/// 解析一个 SSE data 负载（三种协议统一输出 [StreamDelta]）。
pub fn parse_stream_data(kind: ProviderKind, data: &str) -> StreamDelta {
    let data = data.trim();
    if data.is_empty() {
        return StreamDelta::default();
    }
    if data == "[DONE]" {
        return StreamDelta {
            done: true,
            ..Default::default()
        };
    }
    let value: Value = match serde_json::from_str(data) {
        Ok(v) => v,
        Err(e) => {
            return StreamDelta {
                error: Some(format!("无法解析流事件：{e}")),
                ..Default::default()
            };
        }
    };
    if let Some(err) = value.get("error") {
        return StreamDelta {
            error: Some(err_message(err)),
            ..Default::default()
        };
    }
    let mut delta = match kind {
        ProviderKind::OpenAi => parse_openai_stream(&value),
        ProviderKind::Anthropic => parse_anthropic_stream(&value),
        ProviderKind::Gemini => parse_gemini_stream(&value),
    };
    if !delta.done && value.get("type").and_then(|v| v.as_str()) == Some("error") {
        delta.error = Some(
            value
                .get("error")
                .map(err_message)
                .unwrap_or_else(|| value.to_string()),
        );
    }
    delta
}

fn parse_openai_stream(value: &Value) -> StreamDelta {
    let mut out = StreamDelta::default();
    let Some(choice) = value.get("choices").and_then(|c| c.get(0)) else {
        return out;
    };
    let delta = choice.get("delta").cloned().unwrap_or_else(|| json!({}));
    if let Some(text) = delta.get("content").and_then(|v| v.as_str()) {
        if !text.is_empty() {
            out.text = Some(text.to_string());
        }
    }
    if let Some(reasoning) = delta
        .get("reasoning_content")
        .or_else(|| delta.get("reasoning"))
        .and_then(|v| v.as_str())
    {
        if !reasoning.is_empty() {
            out.reasoning = Some(reasoning.to_string());
        }
    }
    if let Some(calls) = delta.get("tool_calls").and_then(|v| v.as_array()) {
        for (pos, call) in calls.iter().enumerate() {
            let index = call
                .get("index")
                .and_then(|v| v.as_u64())
                .map(|v| v as usize)
                .unwrap_or(pos);
            let function = call.get("function").cloned().unwrap_or_else(|| json!({}));
            out.tool_deltas.push(ToolDelta {
                index,
                id: call
                    .get("id")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string()),
                name: function
                    .get("name")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string()),
                arguments: function
                    .get("arguments")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string()),
            });
        }
    }
    if choice
        .get("finish_reason")
        .map(|v| !v.is_null())
        .unwrap_or(false)
    {
        out.done = true;
    }
    out
}

fn parse_anthropic_stream(value: &Value) -> StreamDelta {
    let mut out = StreamDelta::default();
    let event_type = value.get("type").and_then(|v| v.as_str()).unwrap_or("");
    let index = value
        .get("index")
        .and_then(|v| v.as_u64())
        .map(|v| v as usize)
        .unwrap_or(0);
    match event_type {
        "content_block_start" => {
            let block = value.get("content_block").cloned().unwrap_or_else(|| json!({}));
            match block.get("type").and_then(|v| v.as_str()).unwrap_or("") {
                "tool_use" => out.tool_deltas.push(ToolDelta {
                    index,
                    id: block
                        .get("id")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string()),
                    name: block
                        .get("name")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string()),
                    arguments: None,
                }),
                "text" => {
                    if let Some(t) = block.get("text").and_then(|v| v.as_str()) {
                        if !t.is_empty() {
                            out.text = Some(t.to_string());
                        }
                    }
                }
                _ => {}
            }
        }
        "content_block_delta" => {
            let delta = value.get("delta").cloned().unwrap_or_else(|| json!({}));
            match delta.get("type").and_then(|v| v.as_str()).unwrap_or("") {
                "text_delta" => {
                    if let Some(t) = delta.get("text").and_then(|v| v.as_str()) {
                        out.text = Some(t.to_string());
                    }
                }
                "thinking_delta" => {
                    if let Some(t) = delta.get("thinking").and_then(|v| v.as_str()) {
                        out.reasoning = Some(t.to_string());
                    }
                }
                "input_json_delta" => {
                    if let Some(partial) = delta.get("partial_json").and_then(|v| v.as_str()) {
                        out.tool_deltas.push(ToolDelta {
                            index,
                            id: None,
                            name: None,
                            arguments: Some(partial.to_string()),
                        });
                    }
                }
                _ => {}
            }
        }
        "message_delta" => {
            if value
                .get("delta")
                .and_then(|d| d.get("stop_reason"))
                .map(|v| !v.is_null())
                .unwrap_or(false)
            {
                out.done = true;
            }
        }
        "message_stop" => out.done = true,
        _ => {}
    }
    out
}

fn parse_gemini_stream(value: &Value) -> StreamDelta {
    let mut out = StreamDelta::default();
    if let Some(feedback) = value.get("promptFeedback") {
        if let Some(reason) = feedback.get("blockReason").and_then(|v| v.as_str()) {
            out.error = Some(format!("请求被拦截：{reason}"));
            out.done = true;
            return out;
        }
    }
    let Some(candidate) = value.get("candidates").and_then(|c| c.get(0)) else {
        return out;
    };
    if let Some(parts) = candidate
        .get("content")
        .and_then(|c| c.get("parts"))
        .and_then(|p| p.as_array())
    {
        let mut text = String::new();
        let mut reasoning = String::new();
        for (i, part) in parts.iter().enumerate() {
            if let Some(t) = part.get("text").and_then(|v| v.as_str()) {
                if part.get("thought").and_then(|v| v.as_bool()).unwrap_or(false) {
                    reasoning.push_str(t);
                } else {
                    text.push_str(t);
                }
            }
            if let Some(call) = part.get("functionCall") {
                let name = call
                    .get("name")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let args = call.get("args").cloned().unwrap_or_else(|| json!({}));
                out.tool_deltas.push(ToolDelta {
                    index: i,
                    id: Some(format!("gemini-{i}-{name}")),
                    name: Some(name),
                    arguments: Some(args.to_string()),
                });
            }
        }
        if !text.is_empty() {
            out.text = Some(text);
        }
        if !reasoning.is_empty() {
            out.reasoning = Some(reasoning);
        }
    }
    if candidate
        .get("finishReason")
        .and_then(|v| v.as_str())
        .map(|s| !s.is_empty())
        .unwrap_or(false)
    {
        out.done = true;
    }
    out
}

/// 把流式工具增量拼装成完整 [ToolCall] 列表。
#[derive(Default, Debug)]
pub struct ToolCallAccumulator {
    entries: Vec<(usize, ToolCall)>,
}

impl ToolCallAccumulator {
    pub fn apply(&mut self, deltas: &[ToolDelta]) {
        for d in deltas {
            let slot = if let Some(pos) = self.entries.iter().position(|(i, _)| *i == d.index) {
                &mut self.entries[pos].1
            } else {
                self.entries.push((
                    d.index,
                    ToolCall {
                        id: String::new(),
                        name: String::new(),
                        arguments: String::new(),
                    },
                ));
                &mut self.entries.last_mut().unwrap().1
            };
            if let Some(id) = &d.id {
                if !id.is_empty() {
                    slot.id = id.clone();
                }
            }
            if let Some(name) = &d.name {
                if !name.is_empty() {
                    slot.name.push_str(name);
                }
            }
            if let Some(args) = &d.arguments {
                slot.arguments.push_str(args);
            }
        }
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn finish(mut self) -> Vec<ToolCall> {
        self.entries.sort_by_key(|(i, _)| *i);
        self.entries
            .into_iter()
            .enumerate()
            .map(|(n, (_, mut call))| {
                if call.id.is_empty() {
                    call.id = format!("call-{n}");
                }
                call
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_messages() -> Vec<Message> {
        vec![
            Message {
                role: Role::System,
                content: "sys".into(),
                reasoning: None,
                tool_calls: vec![],
                tool_call_id: None,
                tool_name: None,
                created_at: None,
                is_error: false,
            },
            Message::user("你好"),
            Message {
                role: Role::Assistant,
                content: String::new(),
                reasoning: None,
                tool_calls: vec![ToolCall {
                    id: "call_1".into(),
                    name: "read_file".into(),
                    arguments: r#"{"path":"a.txt"}"#.into(),
                }],
                tool_call_id: None,
                tool_name: None,
                created_at: None,
                is_error: false,
            },
            Message::tool_result(
                &ToolCall {
                    id: "call_1".into(),
                    name: "read_file".into(),
                    arguments: r#"{"path":"a.txt"}"#.into(),
                },
                "文件内容",
                false,
            ),
        ]
    }

    #[test]
    fn openai_request_has_stream_tools_and_reasoning_effort() {
        let tools = crate::tools::tool_specs();
        let req = build_chat_request(
            ProviderKind::OpenAi,
            "https://api.deepseek.com/",
            "sk-test",
            "deepseek-chat",
            &sample_messages(),
            ReasoningEffort::High,
            true,
            &tools,
            true,
        );
        assert_eq!(req.method, "POST");
        assert_eq!(req.url, "https://api.deepseek.com/v1/chat/completions");
        assert!(req.headers.iter().any(|(k, v)| k == "Authorization" && v == "Bearer sk-test"));
        let body = req.body.unwrap();
        assert_eq!(body["model"], "deepseek-chat");
        assert_eq!(body["stream"], true);
        assert_eq!(body["reasoning_effort"], "high");
        assert_eq!(body["messages"][0]["role"], "system");
        assert_eq!(body["messages"][3]["role"], "tool");
        assert_eq!(body["messages"][3]["tool_call_id"], "call_1");
        assert_eq!(body["tools"][0]["type"], "function");
        assert_eq!(body["tools"][0]["function"]["name"], "list_files");
    }

    #[test]
    fn openai_request_skips_reasoning_when_thinking_off() {
        let req = build_chat_request(
            ProviderKind::OpenAi,
            "https://api.deepseek.com/",
            "k",
            "deepseek-chat",
            &sample_messages(),
            ReasoningEffort::Medium,
            false,
            &[],
            true,
        );
        let body = req.body.unwrap();
        assert!(body.get("reasoning_effort").is_none());
        assert!(body.get("tools").is_none());
    }

    #[test]
    fn anthropic_request_maps_system_tools_and_tool_result() {
        let req = build_chat_request(
            ProviderKind::Anthropic,
            "https://api.anthropic.com/",
            "ak",
            "claude-sonnet-4-5",
            &sample_messages(),
            ReasoningEffort::Medium,
            false,
            &crate::tools::tool_specs(),
            true,
        );
        assert_eq!(req.url, "https://api.anthropic.com/v1/messages");
        assert!(req.headers.iter().any(|(k, v)| k == "x-api-key" && v == "ak"));
        assert!(req.headers.iter().any(|(k, _)| k == "anthropic-version"));
        let body = req.body.unwrap();
        assert_eq!(body["system"], "sys");
        assert_eq!(body["max_tokens"], 8192);
        let messages = body["messages"].as_array().unwrap();
        // user → assistant(tool_use) → user(tool_result)
        assert_eq!(messages.len(), 3);
        assert_eq!(messages[0]["role"], "user");
        assert_eq!(messages[1]["content"][0]["type"], "tool_use");
        assert_eq!(messages[2]["role"], "user");
        assert_eq!(messages[2]["content"][0]["type"], "tool_result");
        assert_eq!(messages[2]["content"][0]["tool_use_id"], "call_1");
        assert_eq!(body["tools"][0]["input_schema"]["type"], "object");
    }

    #[test]
    fn gemini_request_maps_system_and_tools() {
        let req = build_chat_request(
            ProviderKind::Gemini,
            "https://generativelanguage.googleapis.com/",
            "gk",
            "gemini-2.5-pro",
            &sample_messages(),
            ReasoningEffort::Low,
            true,
            &[],
            true,
        );
        assert_eq!(
            req.url,
            "https://generativelanguage.googleapis.com/v1beta/models/gemini-2.5-pro:streamGenerateContent?alt=sse"
        );
        assert!(req.headers.iter().any(|(k, v)| k == "x-goog-api-key" && v == "gk"));
        let body = req.body.unwrap();
        assert_eq!(body["systemInstruction"]["parts"][0]["text"], "sys");
        assert_eq!(body["generationConfig"]["thinkingConfig"]["thinkingBudget"], 1024);
        let contents = body["contents"].as_array().unwrap();
        assert_eq!(contents[0]["role"], "user");
        assert_eq!(contents[1]["role"], "model");
        assert_eq!(contents[1]["parts"][0]["functionCall"]["name"], "read_file");
        assert_eq!(contents[2]["role"], "user");
        assert_eq!(contents[2]["parts"][0]["functionResponse"]["name"], "read_file");
    }

    #[test]
    fn non_stream_parse_three_kinds() {
        let openai = json!({
            "choices": [{ "message": {
                "content": "答案",
                "reasoning_content": "思路",
                "tool_calls": [{ "id": "c1", "function": { "name": "read_file", "arguments": "{\"path\":\"a\"}" } }]
            }}]
        });
        let r = parse_completion(ProviderKind::OpenAi, &openai).unwrap();
        assert_eq!(r.text, "答案");
        assert_eq!(r.reasoning, "思路");
        assert_eq!(r.tool_calls[0].name, "read_file");

        let anthropic = json!({ "content": [
            { "type": "thinking", "thinking": "思考" },
            { "type": "text", "text": "正文" },
            { "type": "tool_use", "id": "tu1", "name": "list_files", "input": { "path": "" } }
        ]});
        let r = parse_completion(ProviderKind::Anthropic, &anthropic).unwrap();
        assert_eq!(r.text, "正文");
        assert_eq!(r.reasoning, "思考");
        assert_eq!(r.tool_calls[0].id, "tu1");

        let gemini = json!({ "candidates": [{ "content": { "parts": [
            { "text": "内心", "thought": true },
            { "text": "答复" },
            { "functionCall": { "name": "read_file", "args": { "path": "a" } } }
        ]}}]});
        let r = parse_completion(ProviderKind::Gemini, &gemini).unwrap();
        assert_eq!(r.text, "答复");
        assert_eq!(r.reasoning, "内心");
        assert_eq!(r.tool_calls[0].name, "read_file");
    }

    #[test]
    fn error_responses_surface_message() {
        let err = json!({ "error": { "message": "invalid api key" } });
        assert_eq!(
            parse_completion(ProviderKind::OpenAi, &err).unwrap_err(),
            "invalid api key"
        );
        let delta = parse_stream_data(ProviderKind::OpenAi, &err.to_string());
        assert_eq!(delta.error.as_deref(), Some("invalid api key"));
        assert!(parse_models(ProviderKind::OpenAi, &err).is_err());
    }

    #[test]
    fn sse_parser_splits_across_chunks() {
        let mut p = SseParser::default();
        assert!(p.feed("data: {\"a\":").is_empty());
        let events = p.feed("1}\r\n\r\nevent: ping\ndata: [DONE]\n\n");
        assert_eq!(events, vec!["{\"a\":1}", "[DONE]"]);
        let events = p.feed("data: tail");
        assert!(events.is_empty());
        assert_eq!(p.finish(), vec!["tail"]);
    }

    #[test]
    fn openai_stream_deltas_text_reasoning_and_tools() {
        let d = parse_stream_data(
            ProviderKind::OpenAi,
            r#"{"choices":[{"delta":{"content":"你","reasoning_content":"想"}}]}"#,
        );
        assert_eq!(d.text.as_deref(), Some("你"));
        assert_eq!(d.reasoning.as_deref(), Some("想"));
        assert!(!d.done);

        let d = parse_stream_data(
            ProviderKind::OpenAi,
            r#"{"choices":[{"delta":{"tool_calls":[{"index":0,"id":"call_1","function":{"name":"read_file","arguments":"{\"pa"}}]},"finish_reason":null}]}"#,
        );
        assert_eq!(d.tool_deltas.len(), 1);
        assert_eq!(d.tool_deltas[0].index, 0);
        assert!(!d.done);

        let d = parse_stream_data(ProviderKind::OpenAi, r#"[DONE]"#);
        assert!(d.done);
    }

    #[test]
    fn anthropic_stream_with_tool_accumulator() {
        let mut acc = ToolCallAccumulator::default();
        let events = [
            r#"{"type":"content_block_start","index":1,"content_block":{"type":"tool_use","id":"tu1","name":"read_file"}}"#,
            r#"{"type":"content_block_delta","index":1,"delta":{"type":"input_json_delta","partial_json":"{\"path\":"}}"#,
            r#"{"type":"content_block_delta","index":1,"delta":{"type":"input_json_delta","partial_json":"\"a.txt\"}"}}"#,
            r#"{"type":"message_delta","delta":{"stop_reason":"tool_use"}}"#,
        ];
        for e in events {
            let d = parse_stream_data(ProviderKind::Anthropic, e);
            acc.apply(&d.tool_deltas);
            if e.contains("message_delta") {
                assert!(d.done);
            }
        }
        let calls = acc.finish();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].id, "tu1");
        assert_eq!(calls[0].name, "read_file");
        assert_eq!(calls[0].arguments, r#"{"path":"a.txt"}"#);
    }

    #[test]
    fn gemini_stream_text_thought_and_function_call() {
        let d = parse_stream_data(
            ProviderKind::Gemini,
            r#"{"candidates":[{"content":{"parts":[{"text":"想","thought":true},{"text":"答"}]}}]}"#,
        );
        assert_eq!(d.reasoning.as_deref(), Some("想"));
        assert_eq!(d.text.as_deref(), Some("答"));
        let d = parse_stream_data(
            ProviderKind::Gemini,
            r#"{"candidates":[{"content":{"parts":[{"functionCall":{"name":"list_files","args":{}}}]},"finishReason":"STOP"}]}"#,
        );
        assert!(d.done);
        assert_eq!(d.tool_deltas[0].name.as_deref(), Some("list_files"));
        let blocked = parse_stream_data(
            ProviderKind::Gemini,
            r#"{"promptFeedback":{"blockReason":"SAFETY"}}"#,
        );
        assert!(blocked.error.is_some());
    }

    #[test]
    fn tool_accumulator_merges_split_arguments() {
        let mut acc = ToolCallAccumulator::default();
        acc.apply(&[ToolDelta {
            index: 0,
            id: Some("c1".into()),
            name: Some("write_file".into()),
            arguments: Some("{\"path\":".into()),
        }]);
        acc.apply(&[ToolDelta {
            index: 0,
            id: None,
            name: None,
            arguments: Some("\"a.txt\"}".into()),
        }]);
        acc.apply(&[ToolDelta {
            index: 1,
            id: None,
            name: Some("list_files".into()),
            arguments: Some("{}".into()),
        }]);
        let calls = acc.finish();
        assert_eq!(calls.len(), 2);
        assert_eq!(calls[0].arguments, "{\"path\":\"a.txt\"}");
        assert_eq!(calls[1].id, "call-1");
    }

    #[test]
    fn models_request_and_parsing() {
        let req = build_models_request(ProviderKind::Gemini, "https://g.test/", "k");
        assert_eq!(req.method, "GET");
        assert_eq!(req.url, "https://g.test/v1beta/models");
        let list = parse_models_str(
            ProviderKind::Gemini,
            r#"{"models":[{"name":"models/gemini-2.5-pro"},{"name":"models/gemini-2.5-flash"}]}"#,
        )
        .unwrap();
        assert_eq!(list, vec!["gemini-2.5-flash", "gemini-2.5-pro"]);
        let list = parse_models_str(
            ProviderKind::OpenAi,
            r#"{"data":[{"id":"deepseek-chat"},{"id":"deepseek-reasoner"},{"id":"deepseek-chat"}]}"#,
        )
        .unwrap();
        assert_eq!(list, vec!["deepseek-chat", "deepseek-reasoner"]);
        assert!(parse_models_str(ProviderKind::OpenAi, "{}").is_err());
    }
}
