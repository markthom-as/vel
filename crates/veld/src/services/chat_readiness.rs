use vel_api_types::{ChatReadinessCheckData, ChatReadinessData, ChatReadinessRepairActionData};

use crate::{errors::AppError, services::llm_settings, state::AppState};

fn check(
    code: &str,
    label: &str,
    status: &str,
    message: &str,
    profile_id: Option<&str>,
) -> ChatReadinessCheckData {
    ChatReadinessCheckData {
        code: code.to_string(),
        label: label.to_string(),
        status: status.to_string(),
        message: message.to_string(),
        profile_id: profile_id.map(ToString::to_string),
    }
}

fn action(
    kind: &str,
    label: &str,
    profile_id: Option<&str>,
    target: Option<&str>,
    command: Option<&str>,
) -> ChatReadinessRepairActionData {
    ChatReadinessRepairActionData {
        kind: kind.to_string(),
        label: label.to_string(),
        profile_id: profile_id.map(ToString::to_string),
        target: target.map(ToString::to_string),
        command: command.map(ToString::to_string),
    }
}

fn push_action(
    actions: &mut Vec<ChatReadinessRepairActionData>,
    kind: &str,
    label: &str,
    profile_id: Option<&str>,
    target: Option<&str>,
    command: Option<&str>,
) {
    if !actions
        .iter()
        .any(|action| action.kind == kind && action.profile_id.as_deref() == profile_id)
    {
        actions.push(action(kind, label, profile_id, target, command));
    }
}

fn is_local_provider(provider: &str) -> bool {
    matches!(provider, "llama_cpp" | "openai_oauth")
}

fn status_rank(status: &str) -> u8 {
    match status {
        "blocked" => 3,
        "degraded" => 2,
        "warn" => 1,
        _ => 0,
    }
}

fn summary_for(status: &str) -> String {
    match status {
        "ready" => "Chat is ready to answer with the selected provider.".to_string(),
        "degraded" => "Chat has a selected provider, but its handshake is failing.".to_string(),
        "blocked" => "Chat needs model setup before assistant replies are reliable.".to_string(),
        _ => "Chat has setup warnings to review.".to_string(),
    }
}

pub(crate) async fn chat_readiness_summary(
    state: &AppState,
) -> Result<ChatReadinessData, AppError> {
    let settings = llm_settings::load_llm_settings(&state.storage).await?;
    let mut checks = Vec::new();
    let mut repair_actions = Vec::new();

    let default_profile_id = settings.default_chat_profile_id.as_deref();
    let fallback_profile_id = settings.fallback_chat_profile_id.as_deref();
    let selected_profile_id = default_profile_id.or(fallback_profile_id);
    let selected_profile = selected_profile_id.and_then(|id| {
        settings
            .profiles
            .iter()
            .find(|profile| profile.id.as_str() == id)
    });

    match default_profile_id {
        Some(profile_id) if selected_profile.is_some() => checks.push(check(
            "default_profile_selected",
            "Default chat profile",
            "ok",
            &format!("Chat routes to `{profile_id}`."),
            Some(profile_id),
        )),
        Some(profile_id) => {
            checks.push(check(
                "default_profile_missing",
                "Default chat profile",
                "blocked",
                &format!("Routing selects `{profile_id}`, but that profile is not available."),
                Some(profile_id),
            ));
            push_action(
                &mut repair_actions,
                "open_model_settings",
                "Open model settings",
                None,
                Some("system:providers:llm_routing"),
                None,
            );
        }
        None => {
            checks.push(check(
                "default_profile_not_selected",
                "Default chat profile",
                "blocked",
                "No default chat profile is selected.",
                None,
            ));
            push_action(
                &mut repair_actions,
                "open_model_settings",
                "Open model settings",
                None,
                Some("system:providers:llm_routing"),
                None,
            );
        }
    }

    if let Some(profile_id) = fallback_profile_id {
        checks.push(check(
            "fallback_profile_selected",
            "Fallback chat profile",
            "ok",
            &format!("Fallback routes to `{profile_id}`."),
            Some(profile_id),
        ));
    } else {
        checks.push(check(
            "fallback_profile_not_selected",
            "Fallback chat profile",
            "info",
            "No fallback chat profile is selected.",
            None,
        ));
    }

    if settings.openai_api_env_token_available {
        if selected_profile_id == Some(llm_settings::OPENAI_API_ENV_PROFILE_ID) {
            checks.push(check(
                "host_openai_key_selected",
                "Host OpenAI key",
                "ok",
                "A host OpenAI key is detected and the env-backed profile is explicitly selected.",
                Some(llm_settings::OPENAI_API_ENV_PROFILE_ID),
            ));
        } else {
            checks.push(check(
                "host_openai_key_detected_unselected",
                "Host OpenAI key",
                "warn",
                "A host OpenAI key is detected, but Vel will not use it until selected.",
                Some(llm_settings::OPENAI_API_ENV_PROFILE_ID),
            ));
            push_action(
                &mut repair_actions,
                "select_openai_api_env",
                "Select detected env-backed OpenAI profile",
                Some(llm_settings::OPENAI_API_ENV_PROFILE_ID),
                None,
                None,
            );
        }
    }

    match selected_profile {
        Some(profile) if !profile.enabled => {
            checks.push(check(
                "selected_profile_disabled",
                "Selected provider handshake",
                "blocked",
                &format!("`{}` is disabled.", profile.id),
                Some(&profile.id),
            ));
            push_action(
                &mut repair_actions,
                "open_model_settings",
                "Open model settings",
                None,
                Some("system:providers:llm_routing"),
                None,
            );
        }
        Some(profile) => match crate::llm::profile_health(&state.storage, &profile.id).await {
            Ok(health) if health.healthy => checks.push(check(
                "selected_provider_handshake_ok",
                "Selected provider handshake",
                "ok",
                &format!("`{}` completed a provider metadata handshake.", profile.id),
                Some(&profile.id),
            )),
            Ok(_) => {
                checks.push(check(
                    "selected_provider_handshake_unhealthy",
                    "Selected provider handshake",
                    "degraded",
                    &format!("`{}` reported an unhealthy provider handshake.", profile.id),
                    Some(&profile.id),
                ));
                if profile.provider == "openai_oauth" {
                    push_action(
                        &mut repair_actions,
                        "start_openai_oauth_proxy",
                        "Start or repair the localhost OpenAI OAuth proxy",
                        Some(&profile.id),
                        None,
                        Some("make dev-openai-oauth"),
                    );
                }
                if is_local_provider(&profile.provider) {
                    push_action(
                        &mut repair_actions,
                        "run_llm_setup_check",
                        "Run the LLM setup check",
                        Some(&profile.id),
                        None,
                        Some("make check-llm-setup"),
                    );
                }
            }
            Err(_) => {
                let (code, message) = if profile.provider == "openai_oauth" {
                    (
                        "localhost_openai_oauth_proxy_unavailable",
                        "The localhost OpenAI OAuth proxy appears unavailable.",
                    )
                } else if is_local_provider(&profile.provider) {
                    (
                        "local_provider_unreachable",
                        "The local OpenAI-compatible provider is missing or unreachable.",
                    )
                } else {
                    (
                        "selected_provider_handshake_failed",
                        "The selected chat provider could not complete a handshake.",
                    )
                };
                checks.push(check(
                    code,
                    "Selected provider handshake",
                    "degraded",
                    message,
                    Some(&profile.id),
                ));
                if profile.provider == "openai_oauth" {
                    push_action(
                        &mut repair_actions,
                        "start_openai_oauth_proxy",
                        "Start or repair the localhost OpenAI OAuth proxy",
                        Some(&profile.id),
                        None,
                        Some("make dev-openai-oauth"),
                    );
                }
                if is_local_provider(&profile.provider) {
                    push_action(
                        &mut repair_actions,
                        "run_llm_setup_check",
                        "Run the LLM setup check",
                        Some(&profile.id),
                        None,
                        Some("make check-llm-setup"),
                    );
                }
            }
        },
        None => {}
    }

    let status = checks
        .iter()
        .map(|check| check.status.as_str())
        .max_by_key(|status| status_rank(status))
        .unwrap_or("blocked");
    let status = if status == "ok" { "ready" } else { status };
    Ok(ChatReadinessData {
        status: status.to_string(),
        summary: summary_for(status),
        checks,
        repair_actions,
    })
}

#[cfg(test)]
mod tests {
    use super::chat_readiness_summary;
    use crate::{policy_config::PolicyConfig, state::AppState};
    use std::{
        fs,
        path::{Path, PathBuf},
        time::{Duration, SystemTime, UNIX_EPOCH},
    };
    use tokio::{
        io::{AsyncReadExt, AsyncWriteExt},
        net::TcpListener,
        process::Command,
    };

    const CHILD_CASE: &str = "VEL_CHAT_READINESS_ISOLATED_CASE";

    fn is_isolated(case: &str) -> bool {
        std::env::var(CHILD_CASE).as_deref() == Ok(case)
    }

    // The settings and handshake paths both consult process environment.
    // Other veld tests also change these keys; a mutex local to this module
    // would not isolate them. Give each exact test its own environment and
    // run only that test in a child, without copying host API keys or URLs.
    async fn run_isolated(case: &str, dir: &Path, variables: &[(&str, &str)]) {
        let test_module = module_path!().split_once("::").unwrap().1;
        let filter = format!("{test_module}::{case}");
        let mut command = Command::new(std::env::current_exe().unwrap());
        command
            .args(["--exact", &filter, "--nocapture", "--test-threads=1"])
            .env_clear()
            .env(CHILD_CASE, case)
            .env("VEL_MODELS_DIR", dir)
            .envs(variables.iter().copied())
            .kill_on_drop(true);
        let result = tokio::time::timeout(Duration::from_secs(60), command.output()).await;
        fs::remove_dir_all(dir).expect("isolated models fixture should be removed");
        let output = result.expect("isolated readiness test timed out").unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(
            output.status.success() && stdout.contains("1 passed; 0 failed"),
            "isolated readiness case {case} failed or did not run: {stdout}\n{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    fn temp_models_dir(label: &str) -> PathBuf {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("time should be monotonic")
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("vel_chat_readiness_{label}_{unique}"));
        fs::create_dir_all(&dir).expect("temp dir should be created");
        dir
    }

    async fn test_state() -> AppState {
        let storage = vel_storage::Storage::connect(":memory:").await.unwrap();
        storage.migrate().await.unwrap();
        let (broadcast_tx, _) = tokio::sync::broadcast::channel(8);
        AppState::new(
            storage,
            vel_config::AppConfig::default(),
            PolicyConfig::default(),
            broadcast_tx,
            None,
            None,
        )
    }

    async fn openai_models_server() -> String {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            let mut buffer = [0_u8; 1024];
            let _ = stream.read(&mut buffer).await.unwrap();
            let body = r#"{"data":[{"id":"gpt-test"}]}"#;
            let response = format!(
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\n\r\n{}",
                body.len(),
                body
            );
            stream.write_all(response.as_bytes()).await.unwrap();
        });
        format!("http://{address}/v1")
    }

    #[tokio::test]
    async fn readiness_reports_missing_default_and_detected_env_profile_without_selecting_it() {
        let case =
            "readiness_reports_missing_default_and_detected_env_profile_without_selecting_it";
        if !is_isolated(case) {
            let dir = temp_models_dir("env_unselected");
            fs::write(dir.join("routing.toml"), "[default]\n").unwrap();
            run_isolated(
                case,
                &dir,
                &[
                    ("OPENAI_API_KEY", "sk-env-secret"),
                    ("VEL_OPENAI_BASE_URL", "http://127.0.0.1:9/v1"),
                ],
            )
            .await;
            return;
        }
        let state = test_state().await;
        let readiness = chat_readiness_summary(&state).await.unwrap();

        assert_eq!(readiness.status, "blocked");
        assert!(readiness
            .checks
            .iter()
            .any(|check| check.code == "default_profile_not_selected"));
        assert!(readiness
            .checks
            .iter()
            .any(|check| check.code == "host_openai_key_detected_unselected"));
        assert!(readiness
            .repair_actions
            .iter()
            .any(|action| action.kind == "select_openai_api_env"));
        let serialized = serde_json::to_string(&readiness).unwrap();
        assert!(!serialized.contains("sk-env-secret"));
    }

    #[tokio::test]
    async fn readiness_passes_for_explicit_env_profile_when_handshake_succeeds() {
        let case = "readiness_passes_for_explicit_env_profile_when_handshake_succeeds";
        if !is_isolated(case) {
            let dir = temp_models_dir("env_selected");
            let base_url = openai_models_server().await;
            fs::write(
                dir.join("routing.toml"),
                "[default]\nchat = \"openai-api-env\"\n",
            )
            .unwrap();
            run_isolated(
                case,
                &dir,
                &[
                    ("OPENAI_API_KEY", "sk-env-secret"),
                    ("VEL_OPENAI_BASE_URL", &base_url),
                ],
            )
            .await;
            return;
        }
        let state = test_state().await;
        let readiness = chat_readiness_summary(&state).await.unwrap();

        assert_eq!(readiness.status, "ready");
        assert!(readiness
            .checks
            .iter()
            .any(|check| check.code == "selected_provider_handshake_ok"));
        assert!(readiness
            .checks
            .iter()
            .any(|check| check.code == "host_openai_key_selected"));
        let serialized = serde_json::to_string(&readiness).unwrap();
        assert!(!serialized.contains("sk-env-secret"));
    }

    #[tokio::test]
    async fn readiness_reports_oauth_proxy_unavailable() {
        let case = "readiness_reports_oauth_proxy_unavailable";
        if !is_isolated(case) {
            let dir = temp_models_dir("oauth_unavailable");
            fs::write(
                dir.join("routing.toml"),
                "[default]\nchat = \"oauth-openai\"\n",
            )
            .unwrap();
            fs::write(
                dir.join("oauth-openai.toml"),
                "id = \"oauth-openai\"\nprovider = \"openai_oauth\"\nbase_url = \"http://127.0.0.1:9/v1\"\nmodel = \"gpt-5.4\"\nenabled = true\nsupports_tools = true\nsupports_json = true\n",
            )
            .unwrap();
            run_isolated(case, &dir, &[]).await;
            return;
        }
        let state = test_state().await;
        let readiness = chat_readiness_summary(&state).await.unwrap();

        assert_eq!(readiness.status, "degraded");
        assert!(readiness
            .checks
            .iter()
            .any(|check| check.code == "localhost_openai_oauth_proxy_unavailable"));
        assert!(readiness
            .repair_actions
            .iter()
            .any(|action| action.kind == "start_openai_oauth_proxy"));
    }

    #[tokio::test]
    async fn readiness_reports_local_provider_unreachable() {
        let case = "readiness_reports_local_provider_unreachable";
        if !is_isolated(case) {
            let dir = temp_models_dir("local_unreachable");
            fs::write(
                dir.join("routing.toml"),
                "[default]\nchat = \"local-test\"\n",
            )
            .unwrap();
            fs::write(
                dir.join("local-test.toml"),
                "id = \"local-test\"\nprovider = \"llama_cpp\"\nbase_url = \"http://127.0.0.1:9/v1\"\nmodel = \"local\"\nenabled = true\nsupports_tools = true\nsupports_json = true\n",
            )
            .unwrap();
            run_isolated(case, &dir, &[]).await;
            return;
        }
        let state = test_state().await;
        let readiness = chat_readiness_summary(&state).await.unwrap();

        assert_eq!(readiness.status, "degraded");
        assert!(readiness
            .checks
            .iter()
            .any(|check| check.code == "local_provider_unreachable"));
        assert!(readiness
            .repair_actions
            .iter()
            .any(|action| action.kind == "run_llm_setup_check"));
    }
}
