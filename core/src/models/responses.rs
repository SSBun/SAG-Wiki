use super::{cancelled, redact, request_with_runtime, ChatDelta, ChatTurn, RequestError};
use crate::types::ModelConfig;
use anyhow::{bail, Context, Result};
use futures_util::StreamExt;
use reqwest::Client;
use sag_protocol::runtime::RuntimeSettings;
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;

pub(super) fn enabled(config: &ModelConfig) -> bool {
    let Ok(url) = reqwest::Url::parse(config.url.trim()) else {
        return false;
    };
    url.path().trim_end_matches('/').ends_with("/responses")
        || (url.host_str() == Some("api.openai.com")
            && config.model.eq_ignore_ascii_case("gpt-6.1-sol"))
}

pub(super) fn endpoint(url: &mut reqwest::Url) {
    let path = url.path().trim_end_matches('/');
    if path.ends_with("/responses") {
        return;
    }
    let base = path.strip_suffix("/chat/completions").unwrap_or(path);
    url.set_path(&format!("{base}/responses"));
}

fn input(messages: &[Value]) -> Result<Vec<Value>> {
    let mut input = Vec::new();
    for message in messages {
        if let Some(items) = message.get("response_items") {
            input.extend(
                items
                    .as_array()
                    .context("Responses 上下文格式不正确")?
                    .iter()
                    .cloned(),
            );
            continue;
        }
        let role = message["role"].as_str().context("消息缺少角色")?;
        if role == "tool" {
            input.push(json!({"type":"function_call_output", "call_id":message["tool_call_id"], "output":message["content"]}));
            continue;
        }
        if let Some(text) = message["content"].as_str() {
            if !text.is_empty() {
                input.push(json!({"role":role,"content":text}));
            }
        } else if !message["content"].is_null() {
            bail!("Responses 当前只支持文本消息")
        }
        if let Some(calls) = message["tool_calls"].as_array() {
            for call in calls {
                input.push(json!({"type":"function_call", "call_id":call["id"], "name":call["function"]["name"], "arguments":call["function"]["arguments"]}));
            }
        }
    }
    Ok(input)
}

pub(super) fn payload(source: &Value) -> Result<Value> {
    let mut payload = source.clone();
    let object = payload.as_object_mut().context("模型请求格式不正确")?;
    let messages = object.remove("messages").context("模型请求缺少消息")?;
    object.insert(
        "input".into(),
        json!(input(messages.as_array().context("模型消息格式不正确")?)?),
    );
    object.remove("stream_options");
    object.insert("store".into(), json!(false));
    object.insert("include".into(), json!(["reasoning.encrypted_content"]));
    if let Some(effort) = object.remove("reasoning_effort") {
        object.insert("reasoning".into(), json!({"effort":effort}));
    }
    if let Some(limit) = object
        .remove("max_completion_tokens")
        .or_else(|| object.remove("max_tokens"))
    {
        object.insert("max_output_tokens".into(), limit);
    }
    if let Some(format) = object.remove("response_format") {
        let format = if format["type"] == "json_schema" {
            let mut schema = format["json_schema"].clone();
            schema["type"] = json!("json_schema");
            schema
        } else {
            format
        };
        object.insert("text".into(), json!({"format":format}));
    }
    if let Some(tools) = object.get_mut("tools") {
        for tool in tools.as_array_mut().context("工具定义格式不正确")? {
            let mut function = tool["function"].clone();
            anyhow::ensure!(
                tool["type"] == "function" && function.is_object(),
                "Responses 当前只支持函数工具"
            );
            function["type"] = json!("function");
            // Keep optional MCP parameters optional, matching Chat Completions.
            if function.get("strict").is_none() {
                function["strict"] = json!(false);
            }
            *tool = function;
        }
    }
    if let Some(choice) = object
        .get_mut("tool_choice")
        .filter(|choice| choice.is_object())
    {
        *choice = json!({"type":"function", "name":choice["function"]["name"]});
    }
    Ok(payload)
}

fn completed(response: &Value, key: &str) -> Result<ChatTurn> {
    match response["status"].as_str() {
        Some("completed") => {},
        Some("incomplete") if response["incomplete_details"]["reason"] == "max_output_tokens" =>
            bail!("模型服务因长度限制结束了输出，已保留当前内容；可重试或继续提问"),
        _ => return Err(RequestError { status: 400, detail: format!("Responses 未正常完成：{}", redact(&json!({"status":response["status"],"error":response["error"],"incomplete_details":response["incomplete_details"]}).to_string(), key)) }.into()),
    }
    let items = response["output"]
        .as_array()
        .context("Responses 缺少输出项目")?;
    let mut text = String::new();
    let mut calls = Vec::new();
    for item in items {
        match item["type"].as_str() {
            Some("function_call") => {
                let call_id = item["call_id"]
                    .as_str()
                    .filter(|id| !id.is_empty())
                    .context("工具调用缺少 call_id")?;
                let name = item["name"]
                    .as_str()
                    .filter(|name| !name.is_empty())
                    .context("工具调用缺少名称")?;
                let arguments = item["arguments"].as_str().context("工具调用缺少参数")?;
                let _: Value =
                    serde_json::from_str(arguments).context("工具调用参数不是完整的 JSON")?;
                calls.push(json!({"id":call_id,"type":"function","function":{"name":name,"arguments":arguments}}));
            }
            Some("message") => {
                for content in item["content"]
                    .as_array()
                    .context("Responses 消息内容格式不正确")?
                {
                    if content["type"] == "refusal" {
                        bail!(
                            "模型拒绝了本次请求：{}",
                            content["refusal"].as_str().unwrap_or("未提供原因")
                        )
                    }
                    if content["type"] == "output_text" {
                        text.push_str(
                            content["text"]
                                .as_str()
                                .context("Responses 回答格式不正确")?,
                        );
                    }
                }
            }
            Some("reasoning") => {}
            _ => bail!("Responses 返回了不支持的输出项目"),
        }
    }
    anyhow::ensure!(
        !text.is_empty() || !calls.is_empty(),
        "模型没有返回回答内容"
    );
    Ok(ChatTurn {
        text,
        tool_calls: calls,
        response_items: items.clone(),
        input_tokens: response["usage"]["input_tokens"]
            .as_u64()
            .map(|n| n as usize),
        output_tokens: response["usage"]["output_tokens"]
            .as_u64()
            .map(|n| n as usize),
    })
}

fn event(
    data: &str,
    key: &str,
    delivered: &mut String,
    emit: &mut impl FnMut(ChatDelta<'_>),
) -> Result<Option<ChatTurn>> {
    if data.is_empty() || data == "[DONE]" {
        return Ok(None);
    }
    let value: Value = serde_json::from_str(data).context("Responses 流式响应格式不正确")?;
    match value["type"].as_str() {
        Some("response.output_text.delta") => {
            if let Some(text) = value["delta"].as_str() {
                delivered.push_str(text);
                emit(ChatDelta::Content(text));
            }
        }
        Some("response.reasoning_summary_text.delta") => {
            if let Some(text) = value["delta"].as_str() {
                emit(ChatDelta::Reasoning(text));
            }
        }
        Some("response.completed" | "response.incomplete" | "response.failed") => {
            let turn = completed(&value["response"], key)?;
            let remaining = turn
                .text
                .strip_prefix(delivered.as_str())
                .context("Responses 最终回答与流式内容不一致")?;
            if !remaining.is_empty() {
                emit(ChatDelta::Content(remaining));
            }
            return Ok(Some(turn));
        }
        Some("error") => {
            return Err(RequestError {
                status: 400,
                detail: redact(&value.to_string(), key),
            }
            .into())
        }
        _ => {}
    }
    Ok(None)
}

pub(super) async fn chat_turn(
    client: &Client,
    config: &ModelConfig,
    key: &str,
    source: &Value,
    timeout: u64,
    runtime: &RuntimeSettings,
    cancel: &CancellationToken,
    mut emit: impl FnMut(ChatDelta<'_>),
) -> Result<ChatTurn> {
    let payload = payload(source)?;
    let response = request_with_runtime(
        client,
        &super::endpoint(config, false),
        key,
        &payload,
        timeout,
        runtime,
        cancel,
    )
    .await?;
    if payload["stream"] != true {
        let response: Value = tokio::select! {
            _ = cancel.cancelled() => return Err(cancelled()),
            result = response.json() => result?,
        };
        let turn = completed(&response, key)?;
        if !turn.text.is_empty() {
            emit(ChatDelta::Content(&turn.text));
        }
        return Ok(turn);
    }
    let mut chunks = response.bytes_stream();
    let mut pending = Vec::new();
    let mut data = String::new();
    let mut delivered = String::new();
    loop {
        let chunk = tokio::select! { _ = cancel.cancelled() => return Err(cancelled()), chunk = chunks.next() => chunk };
        let Some(chunk) = chunk else { break };
        pending.extend_from_slice(&chunk?);
        while let Some(end) = pending.iter().position(|byte| *byte == b'\n') {
            let line = String::from_utf8(pending.drain(..=end).collect())
                .context("Responses 流式响应不是有效的 UTF-8")?;
            let line = line.trim_end_matches(['\r', '\n']);
            if line.is_empty() {
                if let Some(turn) =
                    event(data.trim_end_matches('\n'), key, &mut delivered, &mut emit)?
                {
                    return Ok(turn);
                }
                data.clear();
            } else if let Some(value) = line.strip_prefix("data:") {
                data.push_str(value.strip_prefix(' ').unwrap_or(value));
                data.push('\n');
            }
        }
    }
    // Also accept a final SSE event without a trailing blank line.
    let tail = std::str::from_utf8(&pending).context("Responses 流式响应不是有效的 UTF-8")?;
    if let Some(value) = tail.trim_end_matches('\r').strip_prefix("data:") {
        data.push_str(value.strip_prefix(' ').unwrap_or(value));
    }
    if let Some(turn) = event(data.trim_end_matches('\n'), key, &mut delivered, &mut emit)? {
        return Ok(turn);
    }
    bail!("Responses 流式响应提前中断，已保留当前内容；请重试")
}
