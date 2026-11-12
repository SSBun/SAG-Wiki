use anyhow::{ensure, Result};
use sag_core::{
    models::{self, ChatDelta},
    types::ModelConfig,
};
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;

#[tokio::main]
async fn main() -> Result<()> {
    let port = std::env::var("SAG_PROBE_PORT")?;
    let client = reqwest::Client::new();
    let runtime = sag_protocol::runtime::RuntimeSettings {
        retry_count: 0,
        ..Default::default()
    };
    let mut replay = Vec::new();
    for case in [
        "call",
        "continue",
        "fragmented",
        "summary",
        "json",
        "early",
        "incomplete",
        "badargs",
        "refusal",
        "error",
        "cancel",
        "legacy",
    ] {
        let config = ModelConfig {
            url: format!(
                "http://127.0.0.1:{port}/{case}{}",
                if case == "legacy" { "" } else { "/responses" }
            ),
            model: "probe-model".into(),
            ..Default::default()
        };
        let mut plan = models::prepare_answer(&config, "合成验证", &[], &[], 65536, 0)?;
        plan.payload["reasoning_effort"] = json!("high");
        if case == "call" {
            plan.payload["tools"] = json!([{"type":"function","function":{"name":"echo","parameters":{"type":"object","properties":{"text":{"type":"string"}}}}}]);
        }
        if case == "continue" {
            plan.payload["messages"] = json!(replay);
        }
        if case == "json" {
            plan.payload["stream"] = json!(false);
            plan.payload["response_format"] = json!({"type":"json_object"});
            plan.payload["max_completion_tokens"] = json!(1024);
        }
        let cancel = CancellationToken::new();
        let cancellation = if case == "cancel" {
            let token = cancel.clone();
            Some(tokio::spawn(async move {
                tokio::time::sleep(std::time::Duration::from_millis(100)).await;
                token.cancel();
            }))
        } else {
            None
        };
        let mut text = String::new();
        let mut summary = String::new();
        let turn = models::chat_turn_with_runtime(
            &client,
            &config,
            "probe-secret",
            &plan.payload,
            5,
            &runtime,
            &cancel,
            |delta| match delta {
                ChatDelta::Content(s) => text.push_str(s),
                ChatDelta::Reasoning(s) => summary.push_str(s),
            },
        )
        .await;
        if let Some(handle) = cancellation {
            handle.await?;
        }
        match case {
            "early" | "incomplete" | "badargs" | "refusal" | "error" | "cancel" => {
                let error = turn
                    .err()
                    .ok_or_else(|| anyhow::anyhow!("{case} must fail"))?
                    .to_string();
                ensure!(!error.contains("probe-secret"), "key leaked");
                if case == "cancel" {
                    ensure!(error.contains("已停止"));
                }
                if case == "early" || case == "incomplete" {
                    ensure!(text == "中文");
                }
                println!(
                    "case={case} rejected=true partial_chars={} error={error}",
                    text.chars().count()
                );
            }
            "call" => {
                let turn = turn?;
                ensure!(turn.tool_calls[0]["id"] == "call_probe");
                replay.push(json!({"role":"assistant","content":Value::Null,"tool_calls":turn.tool_calls,"response_items":turn.response_items}));
                replay
                    .push(json!({"role":"tool","tool_call_id":"call_probe","content":"合成结果"}));
                println!("case=call complete_arguments=true");
            }
            _ => {
                let turn = turn?;
                ensure!(
                    turn.text == "中文完成"
                        && text == turn.text
                        && turn.input_tokens == Some(31)
                        && turn.output_tokens == Some(7),
                    "{case} output mismatch"
                );
                if case == "summary" {
                    ensure!(summary == "合成摘要");
                }
                println!("case={case} text_and_usage=true");
            }
        }
    }
    Ok(())
}
