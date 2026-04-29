use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use serde_json::json;
use tokio::sync::broadcast;
use tower::util::ServiceExt;
use vel_api_types::{ApiResponse, AppleDuplexVoiceEventsResponseData, SpeechTurnStateData};
use vel_config::AppConfig;
use vel_storage::Storage;
use veld::{app::build_app_with_auth, policy_config::PolicyConfig, state::AppState};

const OPERATOR_AUTH_HEADER: &str = "x-vel-operator-token";

async fn test_state() -> AppState {
    let storage = Storage::connect(":memory:").await.expect("storage");
    storage.migrate().await.expect("migrations");
    let (broadcast_tx, _) = broadcast::channel(16);
    AppState::new(
        storage,
        AppConfig::default(),
        PolicyConfig::default(),
        broadcast_tx,
        None,
        None,
    )
}

fn duplex_request(token: Option<&str>) -> Request<Body> {
    let body = json!({
        "events": [
            {
                "type": "start_listening",
                "surface": "watch_proxy",
                "conversation_id": "conv_watch_route"
            },
            {
                "type": "final_transcript",
                "text": "brief me from watch"
            },
            {
                "type": "assistant_playback_started"
            },
            {
                "type": "barge_in"
            }
        ]
    });
    let mut builder = Request::builder()
        .method("POST")
        .uri("/v1/apple/voice/duplex/events")
        .header("content-type", "application/json");
    if let Some(token) = token {
        builder = builder.header(OPERATOR_AUTH_HEADER, token);
    }
    builder.body(Body::from(body.to_string())).unwrap()
}

#[tokio::test]
async fn apple_duplex_voice_events_route_requires_operator_auth_and_returns_state() {
    let app = build_app_with_auth(
        test_state().await,
        Some("operator-secret".to_string()),
        None,
        false,
    );

    let denied = app.clone().oneshot(duplex_request(None)).await.unwrap();
    assert_eq!(denied.status(), StatusCode::UNAUTHORIZED);

    let response = app
        .oneshot(duplex_request(Some("operator-secret")))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let payload: ApiResponse<AppleDuplexVoiceEventsResponseData> =
        serde_json::from_slice(&body).unwrap();
    let data = payload.data.expect("duplex response data");

    assert_eq!(data.state.turn_state, SpeechTurnStateData::Interrupted);
    assert_eq!(
        data.state.conversation_id.as_deref(),
        Some("conv_watch_route")
    );
    assert_eq!(data.state.interrupted_generation, 1);
    assert!(data.requires_output_flush);
    assert!(data
        .transitions
        .iter()
        .any(|transition| transition.requires_output_flush));
}
