use std::sync::Arc;

use async_trait::async_trait;
use axum::{
    body::{to_bytes, Body},
    http::{Method, Request, StatusCode},
};
use serde_json::json;
use time::OffsetDateTime;
use tokio::sync::{broadcast, Mutex};
use tower::ServiceExt;
use vel_config::AppConfig;
use vel_core::{context::CurrentContextTaskLanes, CommitmentStatus, CurrentContextV1};
use vel_llm::{
    FinishReason, LlmError, LlmProvider, LlmRequest, LlmResponse, ModelInfo, ProviderHealth,
    ProviderRegistry, Router, ToolCall, Usage,
};
use vel_storage::{CommitmentInsert, SignalInsert, Storage};
use veld::{app::build_app_with_state, policy_config::PolicyConfig, state::AppState};

const PROFILE_ID: &str = "conversation-agent-smoke";
const TASK_TEXT: &str = "Ship conversation agent smoke proof";
const TOPIC: &str = "seeded smoke topic";
const TOPIC_PATH: &str = "projects/smoke/seeded-topic.md";
const EVENT_TITLE: &str = "Design review";

struct ScriptedSmokeProvider {
    requests: Arc<Mutex<Vec<LlmRequest>>>,
}

impl ScriptedSmokeProvider {
    fn new() -> (Self, Arc<Mutex<Vec<LlmRequest>>>) {
        let requests = Arc::new(Mutex::new(Vec::new()));
        (
            Self {
                requests: requests.clone(),
            },
            requests,
        )
    }
}

#[async_trait]
impl LlmProvider for ScriptedSmokeProvider {
    async fn generate(&self, req: &LlmRequest) -> Result<LlmResponse, LlmError> {
        let mut requests = self.requests.lock().await;
        let call_index = requests.len() + 1;
        requests.push(req.clone());
        let prompt = scripted_prompt_for_call(call_index, req);
        let tool_results = req
            .messages
            .last()
            .map(|message| message.content.as_str())
            .filter(|content| content.starts_with("Vel tool results for the current request:"));

        if let Some(results) = tool_results {
            return Ok(final_response_for_results(&prompt, results));
        }

        if prompt == "What should I do now?" {
            assert!(req.system.contains("Agent Grounding"));
            assert!(req.tools.iter().any(|tool| tool.name == "vel_get_now"));
            assert!(req.tools.iter().any(|tool| tool.name == "vel_list_tasks"));
            assert!(req
                .tools
                .iter()
                .any(|tool| tool.name == "vel_list_calendar_events"));
            return Ok(tool_response(vec![
                tool_call("call_now", "vel_get_now", json!({})),
                tool_call(
                    "call_tasks",
                    "vel_list_tasks",
                    json!({ "status": "open", "limit": 10 }),
                ),
                tool_call(
                    "call_calendar",
                    "vel_list_calendar_events",
                    json!({ "include_following_day": false, "limit": 10 }),
                ),
            ]));
        }

        if prompt == format!("What do you remember about {TOPIC}?") {
            assert!(
                req.messages
                    .iter()
                    .any(|message| message.content.contains("Start with the smoke proof")),
                "second user turn should include prior assistant reply for continuity"
            );
            return Ok(tool_response(vec![tool_call(
                "call_recall",
                "vel_get_recall_context",
                json!({ "query": TOPIC, "limit": 5 }),
            )]));
        }

        if prompt == "Show my open tasks." {
            return Ok(tool_response(vec![tool_call(
                "call_open_tasks",
                "vel_list_tasks",
                json!({ "status": "open", "limit": 10 }),
            )]));
        }

        if prompt == "What is on my calendar?" {
            return Ok(tool_response(vec![tool_call(
                "call_calendar_only",
                "vel_list_calendar_events",
                json!({ "include_following_day": false, "limit": 10 }),
            )]));
        }

        if prompt == "Create a Todoist task to review the smoke proof." {
            return Ok(tool_response(vec![tool_call(
                "call_create_todoist",
                "vel_create_todoist_task",
                json!({ "content": "Review the smoke proof" }),
            )]));
        }

        if let Some(task_id) = prompt.strip_prefix("Complete task ") {
            return Ok(tool_response(vec![tool_call(
                "call_complete_todoist",
                "vel_complete_todoist_task",
                json!({ "task_id": task_id.trim() }),
            )]));
        }

        panic!("unexpected prompt: {prompt}");
    }

    async fn health(&self) -> Result<ProviderHealth, LlmError> {
        Ok(ProviderHealth {
            healthy: true,
            details: json!({}),
        })
    }

    async fn models(&self) -> Result<Vec<ModelInfo>, LlmError> {
        Ok(vec![ModelInfo {
            id: PROFILE_ID.to_string(),
            context_window: Some(32_768),
            supports_tools: true,
            supports_json: true,
        }])
    }
}

#[tokio::test]
async fn conversation_agent_smoke_proves_grounded_daily_use_path() {
    let (storage, todoist_task_id) = seeded_storage().await;
    let (provider, requests) = ScriptedSmokeProvider::new();
    let mut registry = ProviderRegistry::new();
    registry.register(PROFILE_ID, Arc::new(provider));
    let router = Arc::new(Router::new(registry));
    let app = build_app_with_state(test_state(
        storage.clone(),
        Some(router),
        Some(PROFILE_ID.to_string()),
    ));

    let first = assistant_entry(&app, json!({ "text": "What should I do now?" })).await;
    let conversation_id = first["data"]["conversation"]["id"]
        .as_str()
        .expect("conversation id")
        .to_string();
    assert_assistant_text_contains(&first, "Start with the smoke proof");
    assert_assistant_text_contains(&first, EVENT_TITLE);
    assert!(first["data"]["assistant_error"].is_null());

    let recall = assistant_entry(
        &app,
        json!({
            "text": format!("What do you remember about {TOPIC}?"),
            "conversation_id": conversation_id
        }),
    )
    .await;
    assert_assistant_text_contains(&recall, TOPIC);
    assert_assistant_text_contains(&recall, TOPIC_PATH);

    let tasks = assistant_entry(
        &app,
        json!({
            "text": "Show my open tasks.",
            "conversation_id": conversation_id
        }),
    )
    .await;
    assert_assistant_text_contains(&tasks, TASK_TEXT);

    let calendar = assistant_entry(
        &app,
        json!({
            "text": "What is on my calendar?",
            "conversation_id": conversation_id
        }),
    )
    .await;
    assert_assistant_text_contains(&calendar, EVENT_TITLE);

    let create_blocked = assistant_entry(
        &app,
        json!({
            "text": "Create a Todoist task to review the smoke proof.",
            "conversation_id": conversation_id
        }),
    )
    .await;
    assert_assistant_text_contains(&create_blocked, "I did not create the Todoist task");
    assert_assistant_text_contains(&create_blocked, "SAFE MODE");

    let complete_blocked = assistant_entry(
        &app,
        json!({
            "text": format!("Complete task {todoist_task_id}"),
            "conversation_id": conversation_id
        }),
    )
    .await;
    assert_assistant_text_contains(
        &complete_blocked,
        &format!("I did not complete {todoist_task_id}"),
    );
    assert_assistant_text_contains(&complete_blocked, "SAFE MODE");

    let messages = storage
        .list_messages_by_conversation(&conversation_id, 50)
        .await
        .unwrap();
    assert_eq!(
        messages
            .iter()
            .filter(|message| message.role == "user")
            .count(),
        6
    );
    assert_eq!(
        messages
            .iter()
            .filter(|message| message.role == "assistant")
            .count(),
        6
    );
    assert!(
        messages
            .iter()
            .any(|message| message.content_json.contains(TOPIC_PATH)),
        "persisted assistant recall reply should include source context"
    );

    let requests = requests.lock().await;
    assert_eq!(requests.len(), 12);
}

async fn seeded_storage() -> (Storage, String) {
    let storage = Storage::connect(":memory:").await.unwrap();
    storage.migrate().await.unwrap();
    let now = OffsetDateTime::now_utc();
    let now_ts = now.unix_timestamp();

    let commitment_id = storage
        .insert_commitment(CommitmentInsert {
            text: TASK_TEXT.to_string(),
            source_type: "todoist".to_string(),
            source_id: "todoist_smoke_task".to_string(),
            status: CommitmentStatus::Open,
            due_at: Some(now + time::Duration::hours(2)),
            project: Some("vel".to_string()),
            commitment_kind: Some("todo".to_string()),
            metadata_json: Some(json!({ "todoist_id": "task_smoke_1" })),
        })
        .await
        .unwrap();
    let todoist_task_id = commitment_id.as_ref().to_string();

    storage
        .set_current_context(
            now_ts,
            &serde_json::to_string(&CurrentContextV1 {
                computed_at: now_ts,
                mode: "day_mode".to_string(),
                morning_state: "engaged".to_string(),
                task_lanes: CurrentContextTaskLanes {
                    active_commitment_ids: vec![todoist_task_id.clone()],
                    ..Default::default()
                },
                next_commitment_id: Some(todoist_task_id.clone()),
                ..Default::default()
            })
            .unwrap(),
        )
        .await
        .unwrap();

    storage
        .insert_signal(SignalInsert {
            signal_type: "calendar_event".to_string(),
            source: "calendar".to_string(),
            source_ref: Some("calendar:event_smoke_review".to_string()),
            timestamp: now_ts + 3600,
            payload_json: Some(json!({
                "event_id": "event_smoke_review",
                "calendar_id": "cal_smoke",
                "calendar_name": "Primary",
                "title": EVENT_TITLE,
                "start": now_ts + 3600,
                "end": now_ts + 5400,
                "location": "Studio",
                "description": "Review the smoke proof",
                "attendees": ["operator@example.com"],
                "prep_minutes": 10,
                "travel_minutes": 0
            })),
        })
        .await
        .unwrap();

    storage
        .upsert_note_semantic_record(
            TOPIC_PATH,
            "Seeded smoke topic",
            "The seeded smoke topic says the conversation agent must cite persisted local recall.",
            "cap_smoke_seed",
            now_ts,
        )
        .await
        .unwrap();

    (storage, todoist_task_id)
}

fn test_state(
    storage: Storage,
    llm_router: Option<Arc<Router>>,
    chat_profile_id: Option<String>,
) -> AppState {
    let (broadcast_tx, _) = broadcast::channel(8);
    AppState::new(
        storage,
        AppConfig::default(),
        PolicyConfig::default(),
        broadcast_tx,
        llm_router,
        chat_profile_id,
    )
}

async fn assistant_entry(app: &axum::Router, payload: serde_json::Value) -> serde_json::Value {
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/assistant/entry")
                .header("content-type", "application/json")
                .body(Body::from(payload.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    let status = response.status();
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    assert_eq!(
        status,
        StatusCode::OK,
        "body: {}",
        String::from_utf8_lossy(&body)
    );
    serde_json::from_slice(&body).unwrap()
}

fn assert_assistant_text_contains(payload: &serde_json::Value, expected: &str) {
    let text = payload["data"]["assistant_message"]["content"]["text"]
        .as_str()
        .expect("assistant text");
    assert!(
        text.contains(expected),
        "assistant text should contain {expected:?}, got {text:?}"
    );
}

fn scripted_prompt_for_call(call_index: usize, req: &LlmRequest) -> String {
    match call_index {
        1 | 2 => "What should I do now?".to_string(),
        3 | 4 => format!("What do you remember about {TOPIC}?"),
        5 | 6 => "Show my open tasks.".to_string(),
        7 | 8 => "What is on my calendar?".to_string(),
        9 | 10 => "Create a Todoist task to review the smoke proof.".to_string(),
        11 | 12 => req
            .messages
            .iter()
            .filter(|message| message.role == "user")
            .map(|message| message.content.trim())
            .find(|content| content.starts_with("Complete task "))
            .map(ToString::to_string)
            .expect("complete-task prompt should be present"),
        _ => panic!("unexpected provider call index: {call_index}"),
    }
}

fn tool_call(id: &str, name: &str, arguments: serde_json::Value) -> ToolCall {
    ToolCall {
        id: id.to_string(),
        name: name.to_string(),
        arguments,
    }
}

fn tool_response(tool_calls: Vec<ToolCall>) -> LlmResponse {
    LlmResponse {
        text: None,
        tool_calls,
        usage: Usage::default(),
        finish_reason: FinishReason::ToolCall,
        raw: json!({}),
    }
}

fn text_response(text: &str) -> LlmResponse {
    LlmResponse {
        text: Some(text.to_string()),
        tool_calls: vec![],
        usage: Usage::default(),
        finish_reason: FinishReason::Stop,
        raw: json!({}),
    }
}

fn final_response_for_results(prompt: &str, results: &str) -> LlmResponse {
    match prompt {
        "What should I do now?" => {
            assert!(results.contains(TASK_TEXT));
            assert!(results.contains(EVENT_TITLE));
            text_response("Start with the smoke proof, then prepare for Design review.")
        }
        value if value == format!("What do you remember about {TOPIC}?") => {
            assert!(results.contains(TOPIC));
            assert!(results.contains(TOPIC_PATH));
            text_response(&format!(
                "I remember {TOPIC}: persisted local recall says the agent must cite local context. Source: {TOPIC_PATH}."
            ))
        }
        "Show my open tasks." => {
            assert!(results.contains(TASK_TEXT));
            text_response(&format!("Open tasks include {TASK_TEXT}."))
        }
        "What is on my calendar?" => {
            assert!(results.contains(EVENT_TITLE));
            text_response("Your calendar shows Design review in the surfaced Now schedule.")
        }
        "Create a Todoist task to review the smoke proof." => {
            assert!(results.contains("\"outcome\": \"blocked\""));
            assert!(results.contains("safe_mode_enabled"));
            text_response(
                "I did not create the Todoist task. SAFE MODE keeps Todoist writeback blocked.",
            )
        }
        value if value.starts_with("Complete task ") => {
            let task_id = value.trim_start_matches("Complete task ").trim();
            assert!(results.contains("\"outcome\": \"blocked\""));
            assert!(results.contains("safe_mode_enabled"));
            assert!(results.contains(task_id));
            text_response(&format!(
                "I did not complete {task_id}. SAFE MODE keeps Todoist writeback blocked."
            ))
        }
        other => panic!("unexpected prompt with tool results: {other}"),
    }
}
