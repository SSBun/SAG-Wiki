use anyhow::{ensure, Result};
use sag_core::{
    agent::{self, AgentOptions},
    models,
    retrieval::SearchOutput,
    types::{Candidate, Message, ModelConfig, ReasoningEffort},
};
use serde_json::json;
use tokio_util::sync::CancellationToken;

fn message(question: &str) -> Message {
    serde_json::from_value(json!({"question":question,"answer":"","evidence":[],"model":"gpt-6.1-sol","scope":[],"references":[],"status":"running","error":null,"retrieval_question":question})).unwrap()
}
fn candidate() -> Candidate {
    serde_json::from_value(json!({"previous_score":null,"id":1,"document_id":1,"path":"/synthetic/response-probe.md","title":"Responses 合成验证","heading":"","content":"合成项目的校验码是 SOL-58173。","start_line":1,"end_line":1,"source_ranges":[[1,1]],"source_spans":[],"bm25":0.,"score":1.,"order":0,"hash":"synthetic"})).unwrap()
}
#[tokio::main]
async fn main() -> Result<()> {
    let client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .build()?;
    let key = std::env::var("OPENAI_API_KEY")?;
    let mut config = ModelConfig {
        url: "https://api.openai.com/v1".into(),
        model: "gpt-6.1-sol".into(),
        ..Default::default()
    };
    let mut runtime = sag_protocol::runtime::RuntimeSettings::default();
    runtime.retry_count = 0;
    runtime.retry_total_secs = 120;
    let cancel = CancellationToken::new();
    if std::env::var_os("SAG_MCP_ONLY").is_none() {
        println!("endpoint={}", models::endpoint(&config, false));
        ensure!(models::endpoint(&config, false) == "https://api.openai.com/v1/responses");
        for effort in [
            ReasoningEffort::Low,
            ReasoningEffort::Medium,
            ReasoningEffort::High,
            ReasoningEffort::Xhigh,
        ] {
            config.reasoning_effort = Some(effort);
            let mut plan =
                models::prepare_answer(&config, "Reply exactly OK.", &[], &[], 65536, 0)?;
            plan.payload["max_completion_tokens"] = json!(2048);
            let answer = models::answer_with_runtime(
                &client,
                &config,
                &key,
                &plan,
                90,
                &runtime,
                &cancel,
                |_| {},
            )
            .await?;
            ensure!(answer.text.trim() == "OK", "unexpected reply");
            println!(
                "effort={effort:?} reply=OK input={:?} output={:?}",
                answer.input_tokens, answer.output_tokens
            );
        }
        config.reasoning_effort = None;
        println!(
            "default_connection={}",
            models::test_connection(&client, "answer", &config, &key, 90).await?
        );
        config.reasoning_effort = Some(ReasoningEffort::High);
        let mut current =
            message("请先检索合成项目文档，回答项目校验码，并引用来源。不要使用常识。");
        let mut searches = 0;
        let mut deltas = 0;
        agent::answer(
            &client,
            &config,
            &key,
            &mut current,
            &[],
            65536,
            4096,
            90,
            &cancel,
            AgentOptions {
                runtime: Some(&runtime),
                max_tool_calls: 3,
                ..Default::default()
            },
            |_| {
                searches += 1;
                async {
                    Ok(SearchOutput {
                        results: vec![candidate()],
                        trace: vec![],
                    })
                }
            },
            |_, _| async { Ok(false) },
            |_, delta, _, _| {
                if delta.is_some() {
                    deltas += 1;
                }
            },
        )
        .await?;
        ensure!(
            searches > 0
                && current.answer.contains("SOL-58173")
                && current.answer.contains("[1]")
                && deltas > 0,
            "SAG round trip failed"
        );
        println!(
            "sag_agent_round_trip=true searches={searches} deltas={deltas} usage={:?}",
            current
                .context
                .as_ref()
                .map(|c| (c.input_tokens, c.output_tokens))
        );
        let mut followup = message("不要检索。仅复述刚才回答里的校验码。");
        agent::answer(
            &client,
            &config,
            &key,
            &mut followup,
            &[current],
            65536,
            4096,
            90,
            &cancel,
            AgentOptions {
                runtime: Some(&runtime),
                sag2_enabled: false,
                ..Default::default()
            },
            |_| async { anyhow::bail!("unexpected search") },
            |_, _| async { Ok(false) },
            |_, _, _, _| {},
        )
        .await?;
        ensure!(followup.answer.contains("SOL-58173"), "history lost");
        println!("conversation_history=true");
        // Force two tool rounds through the same model transport and replay every output item.
        let mut messages = vec![
            json!({"role":"user","content":"Call echo once per round. After two tool outputs, reply with both returned markers."}),
        ];
        for round in 0..3 {
            let mut plan = models::prepare_answer(&config, "unused", &[], &[], 65536, 0)?;
            plan.payload["messages"] = json!(messages);
            plan.payload["max_completion_tokens"] = json!(4096);
            plan.payload["tools"] = json!([{"type":"function","function":{"name":"echo","description":"Return a synthetic marker","parameters":{"type":"object","properties":{"note":{"type":"string"}},"additionalProperties":false}}}]);
            plan.payload["tool_choice"] = json!(if round < 2 { "required" } else { "none" });
            plan.payload["parallel_tool_calls"] = json!(false);
            let turn = models::chat_turn_with_runtime(
                &client,
                &config,
                &key,
                &plan.payload,
                90,
                &runtime,
                &cancel,
                |_| {},
            )
            .await?;
            let reasoning_items = turn
                .response_items
                .iter()
                .filter(|i| i["type"] == "reasoning")
                .count();
            let encrypted_items = turn
                .response_items
                .iter()
                .filter(|i| {
                    i["encrypted_content"]
                        .as_str()
                        .is_some_and(|s| !s.is_empty())
                })
                .count();
            println!("round={round} calls={} reasoning_items={reasoning_items} encrypted_items={encrypted_items} usage={:?}/{:?}",turn.tool_calls.len(),turn.input_tokens,turn.output_tokens);
            if round < 2 {
                ensure!(turn.tool_calls.len() == 1, "expected one tool call");
                messages.push(json!({"role":"assistant","content":turn.text,"tool_calls":turn.tool_calls,"response_items":turn.response_items}));
                messages.push(json!({"role":"tool","tool_call_id":turn.tool_calls[0]["id"],"content":format!("MARKER-{round}")}));
            } else {
                ensure!(
                    turn.text.contains("MARKER-0") && turn.text.contains("MARKER-1"),
                    "multi-round tool outputs lost"
                );
            }
        }
        println!("two_tool_rounds=true");
    }
    config.reasoning_effort = Some(ReasoningEffort::High);
    let server = sag_core::types::McpServer {
        id: "probe".into(),
        name: "合成回声服务".into(),
        transport: "stdio".into(),
        command: "python3".into(),
        args: vec![format!(
            "{}/../tests/mock_mcp.py",
            env!("CARGO_MANIFEST_DIR")
        )],
        ..Default::default()
    };
    let session = sag_core::mcp::McpSession::open(
        vec![(server, Default::default())],
        &client,
        10,
        &cancel,
        &Default::default(),
    )
    .await?;
    let mut approvals = 0;
    let mut mcp_message =
        message("请调用合成回声服务的 echo 工具，text 填 MCP-SOL-41289，只复述工具返回的文字。");
    agent::answer(
        &client,
        &config,
        &key,
        &mut mcp_message,
        &[],
        65536,
        4096,
        90,
        &cancel,
        AgentOptions {
            runtime: Some(&runtime),
            sag2_enabled: false,
            max_tool_calls: 3,
            mcp: Some(&session),
            ..Default::default()
        },
        |_| async { anyhow::bail!("unexpected search") },
        |_, _| {
            approvals += 1;
            async { Ok(true) }
        },
        |_, _, _, _| {},
    )
    .await?;
    ensure!(
        approvals > 0
            && !mcp_message.tool_calls.is_empty()
            && mcp_message.answer.contains("MCP-SOL-41289"),
        "MCP round trip failed"
    );
    println!(
        "mcp_agent_round_trip=true approvals={approvals} calls={}",
        mcp_message.tool_calls.len()
    );
    Ok(())
}
