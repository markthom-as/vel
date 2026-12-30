use std::{
    collections::{HashMap, HashSet},
    fs,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};
use vel_api_types::{ChatReadinessCheckData, ChatReadinessData, ChatReadinessRepairActionData};
use vel_config::{load_routing, ModelProfile};

use crate::errors::AppError;

const DEFAULT_MODELS_DIR: &str = "configs/models";
pub(crate) const OPENAI_API_SECRET_SETTINGS_PREFIX: &str = "llm_openai_api_secret_";
pub(crate) const OPENAI_API_ENV_PROFILE_ID: &str = "openai-api-env";
const OPENAI_API_ENV_KEYS: &[&str] = &["VEL_OPENAI_API_KEY", "OPENAI_API_KEY"];
const OPENAI_API_MODEL_ENV_KEYS: &[&str] =
    &["VEL_LLM_OPENAI_MODEL", "VEL_OPENAI_MODEL", "OPENAI_MODEL"];
const OPENAI_API_BASE_URL_ENV_KEYS: &[&str] = &["VEL_OPENAI_BASE_URL", "OPENAI_BASE_URL"];
const DEFAULT_OPENAI_API_MODEL: &str = "gpt-5.4";
const DEFAULT_OPENAI_API_BASE_URL: &str = "https://api.openai.com/v1";
const DEFAULT_OPENAI_API_CONTEXT_WINDOW: u32 = 32768;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LlmProfileSettingsData {
    pub id: String,
    pub provider: String,
    pub base_url: String,
    pub model: String,
    pub context_window: Option<u32>,
    pub enabled: bool,
    pub editable: bool,
    #[serde(default)]
    pub has_api_key: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub api_key_source: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LlmSettingsData {
    pub models_dir: String,
    pub default_chat_profile_id: Option<String>,
    pub fallback_chat_profile_id: Option<String>,
    #[serde(default)]
    pub openai_api_env_token_available: bool,
    pub chat_readiness: ChatReadinessData,
    pub profiles: Vec<LlmProfileSettingsData>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct OpenAiCompatProfileUpdateRequest {
    pub id: String,
    pub base_url: String,
    pub model: String,
    pub context_window: Option<u32>,
    pub enabled: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct OpenAiApiProfileUpdateRequest {
    pub id: String,
    pub base_url: String,
    pub model: String,
    pub context_window: Option<u32>,
    pub enabled: bool,
    pub api_key: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LlmSettingsUpdateRequest {
    pub default_chat_profile_id: Option<String>,
    pub fallback_chat_profile_id: Option<String>,
    pub openai_compat_profiles: Option<Vec<OpenAiCompatProfileUpdateRequest>>,
    pub openai_api_profiles: Option<Vec<OpenAiApiProfileUpdateRequest>>,
}

#[derive(Debug, Clone)]
struct ProfileSource {
    path: PathBuf,
    profile: ModelProfile,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct OpenAiApiSecrets {
    pub api_key: Option<String>,
}

fn models_dir() -> PathBuf {
    PathBuf::from(
        std::env::var("VEL_MODELS_DIR").unwrap_or_else(|_| DEFAULT_MODELS_DIR.to_string()),
    )
}

fn routing_path(models_dir: &Path) -> PathBuf {
    models_dir.join("routing.toml")
}

fn load_profile_sources(models_dir: &Path) -> Result<Vec<ProfileSource>, AppError> {
    if !models_dir.is_dir() {
        return Ok(Vec::new());
    }

    let mut sources = Vec::new();
    for entry in fs::read_dir(models_dir).map_err(|error| {
        AppError::internal(format!("read models dir {}: {error}", models_dir.display()))
    })? {
        let entry =
            entry.map_err(|error| AppError::internal(format!("read models dir entry: {error}")))?;
        let path = entry.path();
        if path.extension().and_then(|value| value.to_str()) != Some("toml") {
            continue;
        }
        if path.file_name().and_then(|value| value.to_str()) == Some("routing.toml") {
            continue;
        }

        let content = fs::read_to_string(&path).map_err(|error| {
            AppError::internal(format!("read model profile {}: {error}", path.display()))
        })?;
        let profile = ModelProfile::parse_toml(&content).map_err(|error| {
            AppError::internal(format!("parse model profile {}: {error}", path.display()))
        })?;
        sources.push(ProfileSource { path, profile });
    }

    sources.sort_by(|left, right| left.profile.id.cmp(&right.profile.id));
    Ok(sources)
}

fn sanitize_profile_id(value: &str) -> Result<String, AppError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(AppError::bad_request("LLM profile id must not be empty"));
    }
    if !trimmed
        .chars()
        .all(|character| character.is_ascii_alphanumeric() || matches!(character, '-' | '_'))
    {
        return Err(AppError::bad_request(
            "LLM profile id must use only ASCII letters, digits, '-' or '_'",
        ));
    }
    Ok(trimmed.to_string())
}

fn validate_local_base_url(base_url: &str) -> Result<String, AppError> {
    let trimmed = base_url.trim();
    let host = reqwest::Url::parse(trimmed)
        .ok()
        .and_then(|url| url.host_str().map(ToString::to_string));
    if matches!(host.as_deref(), Some("localhost") | Some("127.0.0.1")) {
        return Ok(trimmed.to_string());
    }
    Err(AppError::bad_request(
        "OpenAI-compatible base_url must point to localhost or 127.0.0.1",
    ))
}

fn validate_remote_base_url(base_url: &str) -> Result<String, AppError> {
    let trimmed = base_url.trim();
    let url = reqwest::Url::parse(trimmed)
        .map_err(|error| AppError::bad_request(format!("Invalid LLM base_url: {error}")))?;
    if matches!(url.scheme(), "http" | "https") {
        return Ok(trimmed.to_string());
    }
    Err(AppError::bad_request("LLM base_url must use http or https"))
}

fn profile_file_path(models_dir: &Path, profile_id: &str) -> PathBuf {
    models_dir.join(format!("{profile_id}.toml"))
}

fn openai_api_secret_settings_key(profile_id: &str) -> String {
    format!("{OPENAI_API_SECRET_SETTINGS_PREFIX}{profile_id}")
}

fn openai_api_profile_env_suffix(profile_id: &str) -> String {
    profile_id
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() {
                character.to_ascii_uppercase()
            } else {
                '_'
            }
        })
        .collect::<String>()
        .trim_matches('_')
        .to_string()
}

pub(crate) fn openai_api_env_keys_for_profile(profile_id: &str) -> Vec<String> {
    let mut keys = Vec::new();
    let suffix = openai_api_profile_env_suffix(profile_id);
    if !suffix.is_empty() {
        keys.push(format!("VEL_LLM_OPENAI_API_KEY_{suffix}"));
    }
    keys.extend(OPENAI_API_ENV_KEYS.iter().map(|key| (*key).to_string()));
    keys
}

fn env_value(key: &str) -> Option<String> {
    std::env::var(key)
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

pub(crate) fn openai_api_key_from_env(profile_id: &str) -> Option<String> {
    openai_api_env_keys_for_profile(profile_id)
        .into_iter()
        .find_map(|key| env_value(&key))
}

fn openai_api_env_token_available() -> bool {
    OPENAI_API_ENV_KEYS
        .iter()
        .any(|key| env_value(key).is_some())
}

pub(crate) fn openai_api_env_model() -> String {
    OPENAI_API_MODEL_ENV_KEYS
        .iter()
        .find_map(|key| env_value(key))
        .unwrap_or_else(|| DEFAULT_OPENAI_API_MODEL.to_string())
}

pub(crate) fn openai_api_env_base_url() -> String {
    OPENAI_API_BASE_URL_ENV_KEYS
        .iter()
        .find_map(|key| env_value(key))
        .unwrap_or_else(|| DEFAULT_OPENAI_API_BASE_URL.to_string())
}

pub(crate) fn openai_api_env_profile() -> Option<ModelProfile> {
    openai_api_key_from_env(OPENAI_API_ENV_PROFILE_ID)?;
    Some(ModelProfile {
        id: OPENAI_API_ENV_PROFILE_ID.to_string(),
        provider: "openai_api".to_string(),
        base_url: openai_api_env_base_url(),
        model: openai_api_env_model(),
        context_window: Some(DEFAULT_OPENAI_API_CONTEXT_WINDOW),
        max_output_tokens: None,
        temperature: None,
        supports_tools: true,
        supports_json: true,
        enabled: true,
    })
}

fn openai_api_key_source(
    settings: Option<&HashMap<String, serde_json::Value>>,
    profile_id: &str,
) -> Result<Option<String>, AppError> {
    let saved = settings
        .map(|value| load_openai_api_secrets_from_map(value, profile_id))
        .transpose()?
        .and_then(|secrets| secrets.api_key)
        .is_some();
    if saved {
        return Ok(Some("saved".to_string()));
    }
    if openai_api_key_from_env(profile_id).is_some() {
        return Ok(Some("env".to_string()));
    }
    Ok(None)
}

fn load_openai_api_secrets_from_map(
    settings: &HashMap<String, serde_json::Value>,
    profile_id: &str,
) -> Result<OpenAiApiSecrets, AppError> {
    match settings.get(&openai_api_secret_settings_key(profile_id)) {
        Some(value) => serde_json::from_value::<OpenAiApiSecrets>(value.clone())
            .map_err(|error| AppError::internal(format!("parse openai api secrets: {error}"))),
        None => Ok(OpenAiApiSecrets::default()),
    }
}

async fn save_openai_api_secrets(
    storage: &vel_storage::Storage,
    profile_id: &str,
    api_key: Option<String>,
) -> Result<(), AppError> {
    let normalized = api_key.and_then(|value| {
        let trimmed = value.trim();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.to_string())
        }
    });
    let serialized = serde_json::to_value(OpenAiApiSecrets {
        api_key: normalized,
    })
    .map_err(|error| AppError::internal(format!("serialize openai api secrets: {error}")))?;
    storage
        .set_secret_setting(&openai_api_secret_settings_key(profile_id), &serialized)
        .await?;
    Ok(())
}

fn write_openai_compat_profile_file(
    path: &Path,
    profile: &OpenAiCompatProfileUpdateRequest,
) -> Result<(), AppError> {
    let profile_id = sanitize_profile_id(&profile.id)?;
    let base_url = validate_local_base_url(&profile.base_url)?;
    let model = profile.model.trim();
    if model.is_empty() {
        return Err(AppError::bad_request("LLM model must not be empty"));
    }

    let mut document = String::new();
    document.push_str(&format!("id = \"{}\"\n", profile_id));
    document.push_str("provider = \"openai_oauth\"\n");
    document.push_str(&format!("base_url = \"{}\"\n", base_url));
    document.push_str(&format!("model = \"{}\"\n", model));
    if let Some(context_window) = profile.context_window {
        document.push_str(&format!("context_window = {}\n", context_window));
    }
    document.push_str("supports_tools = true\n");
    document.push_str("supports_json = true\n");
    document.push_str(&format!(
        "enabled = {}\n",
        if profile.enabled { "true" } else { "false" }
    ));

    fs::write(path, document).map_err(|error| {
        AppError::internal(format!("write model profile {}: {error}", path.display()))
    })
}

fn write_openai_api_profile_file(
    path: &Path,
    profile: &OpenAiApiProfileUpdateRequest,
) -> Result<(), AppError> {
    let profile_id = sanitize_profile_id(&profile.id)?;
    let base_url = validate_remote_base_url(&profile.base_url)?;
    let model = profile.model.trim();
    if model.is_empty() {
        return Err(AppError::bad_request("LLM model must not be empty"));
    }

    let mut document = String::new();
    document.push_str(&format!("id = \"{}\"\n", profile_id));
    document.push_str("provider = \"openai_api\"\n");
    document.push_str(&format!("base_url = \"{}\"\n", base_url));
    document.push_str(&format!("model = \"{}\"\n", model));
    if let Some(context_window) = profile.context_window {
        document.push_str(&format!("context_window = {}\n", context_window));
    }
    document.push_str("supports_tools = true\n");
    document.push_str("supports_json = true\n");
    document.push_str(&format!(
        "enabled = {}\n",
        if profile.enabled { "true" } else { "false" }
    ));

    fs::write(path, document).map_err(|error| {
        AppError::internal(format!("write model profile {}: {error}", path.display()))
    })
}

fn write_routing_file(
    path: &Path,
    default_chat_profile_id: Option<&str>,
    fallback_chat_profile_id: Option<&str>,
) -> Result<(), AppError> {
    let mut document = if path.exists() {
        fs::read_to_string(path)
            .map_err(|error| {
                AppError::internal(format!("read routing config {}: {error}", path.display()))
            })?
            .parse::<toml::Table>()
            .map_err(|error| {
                AppError::internal(format!("parse routing config {}: {error}", path.display()))
            })?
    } else {
        toml::Table::new()
    };

    let default_table = document
        .entry("default")
        .or_insert_with(|| toml::Value::Table(toml::Table::new()))
        .as_table_mut()
        .ok_or_else(|| AppError::internal("routing.toml [default] should be a table"))?;

    match default_chat_profile_id
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        Some(value) => {
            default_table.insert("chat".to_string(), toml::Value::String(value.to_string()));
        }
        None => {
            default_table.remove("chat");
        }
    }

    match fallback_chat_profile_id
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .filter(|value| default_chat_profile_id != Some(*value))
    {
        Some(value) => {
            default_table.insert(
                "fallback_remote".to_string(),
                toml::Value::String(value.to_string()),
            );
        }
        None => {
            default_table.remove("fallback_remote");
        }
    }

    let serialized = toml::to_string_pretty(&document).map_err(|error| {
        AppError::internal(format!(
            "serialize routing config {}: {error}",
            path.display()
        ))
    })?;
    fs::write(path, serialized).map_err(|error| {
        AppError::internal(format!("write routing config {}: {error}", path.display()))
    })
}

fn known_profile_ids(
    existing_sources: &[ProfileSource],
    submitted_openai_compat_profiles: Option<&[OpenAiCompatProfileUpdateRequest]>,
    submitted_openai_api_profiles: Option<&[OpenAiApiProfileUpdateRequest]>,
) -> Result<HashSet<String>, AppError> {
    let mut ids = existing_sources
        .iter()
        .filter(|source| {
            source.profile.provider != "openai_oauth" && source.profile.provider != "openai_api"
        })
        .map(|source| source.profile.id.clone())
        .collect::<HashSet<_>>();

    if let Some(profiles) = submitted_openai_compat_profiles {
        for profile in profiles {
            ids.insert(sanitize_profile_id(&profile.id)?);
        }
    } else {
        for source in existing_sources
            .iter()
            .filter(|source| source.profile.provider == "openai_oauth")
        {
            ids.insert(source.profile.id.clone());
        }
    }

    if let Some(profiles) = submitted_openai_api_profiles {
        for profile in profiles {
            ids.insert(sanitize_profile_id(&profile.id)?);
        }
    } else {
        for source in existing_sources
            .iter()
            .filter(|source| source.profile.provider == "openai_api")
        {
            ids.insert(source.profile.id.clone());
        }
    }
    if openai_api_env_profile().is_some() {
        ids.insert(OPENAI_API_ENV_PROFILE_ID.to_string());
    }

    Ok(ids)
}

fn load_llm_settings_from_map(
    settings: Option<&HashMap<String, serde_json::Value>>,
) -> Result<LlmSettingsData, AppError> {
    let models_dir = models_dir();
    let mut profile_sources = load_profile_sources(&models_dir)?;
    if let Some(profile) = openai_api_env_profile() {
        if !profile_sources
            .iter()
            .any(|source| source.profile.id == profile.id)
        {
            profile_sources.push(ProfileSource {
                path: models_dir.join(format!("{}.toml", profile.id)),
                profile,
            });
        }
    }
    let routing = load_routing(routing_path(&models_dir)).unwrap_or_default();

    let mut profiles = profile_sources
        .into_iter()
        .map(|source| {
            let api_key_source = if source.profile.provider == "openai_api" {
                openai_api_key_source(settings, &source.profile.id)?
            } else {
                None
            };
            Ok(LlmProfileSettingsData {
                id: source.profile.id,
                provider: source.profile.provider.clone(),
                base_url: source.profile.base_url,
                model: source.profile.model,
                context_window: source.profile.context_window,
                enabled: source.profile.enabled,
                editable: source.profile.provider == "openai_oauth"
                    || source.profile.provider == "openai_api",
                has_api_key: api_key_source.is_some(),
                api_key_source,
            })
        })
        .collect::<Result<Vec<_>, AppError>>()?;
    profiles.sort_by(|left, right| left.id.cmp(&right.id));

    let default_chat_profile_id = routing.profile_for_task("chat").map(ToString::to_string);
    let fallback_chat_profile_id = routing.fallback_remote_profile().map(ToString::to_string);
    let data = LlmSettingsData {
        models_dir: models_dir.to_string_lossy().to_string(),
        default_chat_profile_id,
        fallback_chat_profile_id,
        openai_api_env_token_available: openai_api_env_token_available(),
        profiles,
        chat_readiness: ChatReadinessData {
            status: "blocked".to_string(),
            summary: String::new(),
            checks: Vec::new(),
            repair_actions: Vec::new(),
        },
    };
    Ok(LlmSettingsData {
        chat_readiness: build_chat_readiness(&data),
        ..data
    })
}

fn build_chat_readiness(settings: &LlmSettingsData) -> ChatReadinessData {
    let mut checks = Vec::new();
    let mut repair_actions = Vec::new();

    let default_profile = settings
        .default_chat_profile_id
        .as_deref()
        .and_then(|id| settings.profiles.iter().find(|profile| profile.id == id));
    let env_profile = settings
        .profiles
        .iter()
        .find(|profile| profile.id == OPENAI_API_ENV_PROFILE_ID);

    match settings.default_chat_profile_id.as_deref() {
        Some(profile_id) if default_profile.is_some() => checks.push(ChatReadinessCheckData {
            code: "default_profile_selected".to_string(),
            label: "Default chat profile".to_string(),
            status: "ok".to_string(),
            message: format!("Chat routes to `{profile_id}`."),
            profile_id: Some(profile_id.to_string()),
        }),
        Some(profile_id) => {
            checks.push(ChatReadinessCheckData {
                code: "default_profile_missing".to_string(),
                label: "Default chat profile".to_string(),
                status: "blocked".to_string(),
                message: format!(
                    "Routing selects `{profile_id}`, but that profile is not available."
                ),
                profile_id: Some(profile_id.to_string()),
            });
            repair_actions.push(ChatReadinessRepairActionData {
                kind: "open_model_settings".to_string(),
                label: "Open model settings".to_string(),
                profile_id: None,
                target: Some("system:providers:llm_routing".to_string()),
                command: None,
            });
        }
        None => {
            checks.push(ChatReadinessCheckData {
                code: "default_profile_not_selected".to_string(),
                label: "Default chat profile".to_string(),
                status: "blocked".to_string(),
                message: "No default chat profile is selected.".to_string(),
                profile_id: None,
            });
            repair_actions.push(ChatReadinessRepairActionData {
                kind: "open_model_settings".to_string(),
                label: "Open model settings".to_string(),
                profile_id: None,
                target: Some("system:providers:llm_routing".to_string()),
                command: None,
            });
        }
    }

    if let Some(profile) = default_profile {
        if !profile.enabled {
            checks.push(ChatReadinessCheckData {
                code: "default_profile_disabled".to_string(),
                label: "Provider availability".to_string(),
                status: "blocked".to_string(),
                message: format!("`{}` is disabled.", profile.id),
                profile_id: Some(profile.id.clone()),
            });
        } else if profile.provider == "openai_api" && !profile.has_api_key {
            checks.push(ChatReadinessCheckData {
                code: "openai_api_key_missing".to_string(),
                label: "Provider credentials".to_string(),
                status: "blocked".to_string(),
                message: format!("`{}` needs a daemon-held OpenAI API key.", profile.id),
                profile_id: Some(profile.id.clone()),
            });
        } else {
            checks.push(ChatReadinessCheckData {
                code: "provider_ready_for_handshake".to_string(),
                label: "Provider readiness".to_string(),
                status: "ok".to_string(),
                message: format!(
                    "`{}` has the local configuration needed for a handshake.",
                    profile.id
                ),
                profile_id: Some(profile.id.clone()),
            });
        }

        if profile.provider == "openai_oauth" {
            repair_actions.push(ChatReadinessRepairActionData {
                kind: "start_openai_oauth_proxy".to_string(),
                label: "Start OpenAI OAuth proxy".to_string(),
                profile_id: Some(profile.id.clone()),
                target: None,
                command: Some("make dev-openai-oauth".to_string()),
            });
        }
    }

    if settings.openai_api_env_token_available {
        if settings.default_chat_profile_id.as_deref() == Some(OPENAI_API_ENV_PROFILE_ID) {
            checks.push(ChatReadinessCheckData {
                code: "host_openai_key_selected".to_string(),
                label: "Host OpenAI key".to_string(),
                status: "ok".to_string(),
                message: "The daemon detected a host OpenAI key and the env-backed profile is explicitly selected.".to_string(),
                profile_id: Some(OPENAI_API_ENV_PROFILE_ID.to_string()),
            });
        } else if env_profile.is_some() {
            checks.push(ChatReadinessCheckData {
                code: "host_openai_key_detected_unselected".to_string(),
                label: "Host OpenAI key".to_string(),
                status: "warn".to_string(),
                message: "A host OpenAI key is available, but Vel will not use it until selected."
                    .to_string(),
                profile_id: Some(OPENAI_API_ENV_PROFILE_ID.to_string()),
            });
            repair_actions.push(ChatReadinessRepairActionData {
                kind: "select_openai_api_env".to_string(),
                label: "Use env-backed OpenAI profile".to_string(),
                profile_id: Some(OPENAI_API_ENV_PROFILE_ID.to_string()),
                target: None,
                command: None,
            });
        }
    }

    if settings.fallback_chat_profile_id.is_some() {
        checks.push(ChatReadinessCheckData {
            code: "fallback_profile_selected".to_string(),
            label: "Fallback chat profile".to_string(),
            status: "ok".to_string(),
            message: format!(
                "Fallback profile `{}` is configured.",
                settings
                    .fallback_chat_profile_id
                    .as_deref()
                    .unwrap_or_default()
            ),
            profile_id: settings.fallback_chat_profile_id.clone(),
        });
    }

    repair_actions.push(ChatReadinessRepairActionData {
        kind: "run_llm_setup_check".to_string(),
        label: "Run LLM setup check".to_string(),
        profile_id: None,
        target: None,
        command: Some("make check-llm-setup".to_string()),
    });

    let blocked = checks.iter().any(|check| check.status == "blocked");
    let warned = checks.iter().any(|check| check.status == "warn");
    let status = if blocked {
        "blocked"
    } else if warned {
        "degraded"
    } else {
        "ready"
    };
    let summary = match status {
        "ready" => "Chat is configured for assistant replies.".to_string(),
        "degraded" => "Chat can run, but setup has optional repair actions.".to_string(),
        _ => "Chat needs model setup before assistant replies are reliable.".to_string(),
    };

    ChatReadinessData {
        status: status.to_string(),
        summary,
        checks,
        repair_actions,
    }
}

pub async fn load_llm_settings(
    storage: &vel_storage::Storage,
) -> Result<LlmSettingsData, AppError> {
    let secret_settings = storage
        .get_secret_settings_by_prefix(OPENAI_API_SECRET_SETTINGS_PREFIX)
        .await?;
    load_llm_settings_from_map(Some(&secret_settings))
}

pub fn load_llm_settings_from_disk() -> Result<LlmSettingsData, AppError> {
    load_llm_settings_from_map(None)
}

pub async fn apply_llm_settings_update(
    storage: &vel_storage::Storage,
    request: &LlmSettingsUpdateRequest,
) -> Result<LlmSettingsData, AppError> {
    let models_dir = models_dir();
    fs::create_dir_all(&models_dir).map_err(|error| {
        AppError::internal(format!(
            "create models dir {}: {error}",
            models_dir.display()
        ))
    })?;

    let existing_sources = load_profile_sources(&models_dir)?;
    let existing_by_id = existing_sources
        .iter()
        .map(|source| (source.profile.id.clone(), source.path.clone()))
        .collect::<HashMap<_, _>>();

    if let Some(openai_profiles) = request.openai_compat_profiles.as_ref() {
        let mut seen_ids = HashSet::new();
        for profile in openai_profiles {
            let profile_id = sanitize_profile_id(&profile.id)?;
            if !seen_ids.insert(profile_id.clone()) {
                return Err(AppError::bad_request(format!(
                    "Duplicate LLM profile id: {profile_id}"
                )));
            }

            let target_path = profile_file_path(&models_dir, &profile_id);
            write_openai_compat_profile_file(&target_path, profile)?;
            if let Some(previous_path) = existing_by_id.get(&profile_id) {
                if previous_path != &target_path && previous_path.exists() {
                    fs::remove_file(previous_path).map_err(|error| {
                        AppError::internal(format!(
                            "remove replaced model profile {}: {error}",
                            previous_path.display()
                        ))
                    })?;
                }
            }
        }

        for source in existing_sources
            .iter()
            .filter(|source| source.profile.provider == "openai_oauth")
        {
            if !seen_ids.contains(&source.profile.id) && source.path.exists() {
                fs::remove_file(&source.path).map_err(|error| {
                    AppError::internal(format!(
                        "remove model profile {}: {error}",
                        source.path.display()
                    ))
                })?;
            }
        }
    }

    if let Some(openai_api_profiles) = request.openai_api_profiles.as_ref() {
        let mut seen_ids = HashSet::new();
        for profile in openai_api_profiles {
            let profile_id = sanitize_profile_id(&profile.id)?;
            if !seen_ids.insert(profile_id.clone()) {
                return Err(AppError::bad_request(format!(
                    "Duplicate LLM profile id: {profile_id}"
                )));
            }

            let target_path = profile_file_path(&models_dir, &profile_id);
            write_openai_api_profile_file(&target_path, profile)?;
            if profile.api_key.is_some() {
                save_openai_api_secrets(storage, &profile_id, profile.api_key.clone()).await?;
            }
            if let Some(previous_path) = existing_by_id.get(&profile_id) {
                if previous_path != &target_path && previous_path.exists() {
                    fs::remove_file(previous_path).map_err(|error| {
                        AppError::internal(format!(
                            "remove replaced model profile {}: {error}",
                            previous_path.display()
                        ))
                    })?;
                }
            }
        }

        for source in existing_sources
            .iter()
            .filter(|source| source.profile.provider == "openai_api")
        {
            if !seen_ids.contains(&source.profile.id) {
                if source.path.exists() {
                    fs::remove_file(&source.path).map_err(|error| {
                        AppError::internal(format!(
                            "remove model profile {}: {error}",
                            source.path.display()
                        ))
                    })?;
                }
                save_openai_api_secrets(storage, &source.profile.id, None).await?;
            }
        }
    }

    let known_ids = known_profile_ids(
        &existing_sources,
        request.openai_compat_profiles.as_deref(),
        request.openai_api_profiles.as_deref(),
    )?;
    let default_chat_profile_id = request
        .default_chat_profile_id
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToString::to_string);
    let fallback_chat_profile_id = request
        .fallback_chat_profile_id
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToString::to_string)
        .filter(|value| default_chat_profile_id.as_ref() != Some(value));

    if let Some(profile_id) = default_chat_profile_id.as_ref() {
        if !known_ids.contains(profile_id) {
            return Err(AppError::bad_request(format!(
                "Unknown default chat profile: {profile_id}"
            )));
        }
    }
    if let Some(profile_id) = fallback_chat_profile_id.as_ref() {
        if !known_ids.contains(profile_id) {
            return Err(AppError::bad_request(format!(
                "Unknown fallback chat profile: {profile_id}"
            )));
        }
    }

    write_routing_file(
        &routing_path(&models_dir),
        default_chat_profile_id.as_deref(),
        fallback_chat_profile_id.as_deref(),
    )?;

    load_llm_settings(storage).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::llm::test_env;

    #[tokio::test]
    async fn load_llm_settings_reads_profiles_and_routing() {
        let Some(dir) = test_env::models_dir(
            module_path!(),
            "load_llm_settings_reads_profiles_and_routing",
            &[],
        )
        .await
        else {
            return;
        };
        fs::write(
            dir.join("routing.toml"),
            "[default]\nchat = \"oauth-openai\"\nfallback_remote = \"local-qwen3-coder\"\n",
        )
        .unwrap();
        fs::write(
            dir.join("local-qwen3-coder.toml"),
            "id = \"local-qwen3-coder\"\nprovider = \"llama_cpp\"\nbase_url = \"http://127.0.0.1:8012/v1\"\nmodel = \"qwen3\"\nenabled = true\nsupports_tools = true\nsupports_json = true\n",
        )
        .unwrap();
        fs::write(
            dir.join("oauth-openai.toml"),
            "id = \"oauth-openai\"\nprovider = \"openai_oauth\"\nbase_url = \"http://127.0.0.1:8014/v1\"\nmodel = \"gpt-5.4\"\nenabled = true\nsupports_tools = true\nsupports_json = true\n",
        )
        .unwrap();

        let settings = load_llm_settings_from_disk().unwrap();

        assert_eq!(
            settings.default_chat_profile_id.as_deref(),
            Some("oauth-openai")
        );
        assert_eq!(
            settings.fallback_chat_profile_id.as_deref(),
            Some("local-qwen3-coder")
        );
        assert_eq!(settings.profiles.len(), 2);
        assert!(settings.profiles.iter().any(|profile| profile.editable));
    }

    #[tokio::test]
    async fn apply_llm_settings_update_writes_profiles_and_routing() {
        let Some(dir) = test_env::models_dir(
            module_path!(),
            "apply_llm_settings_update_writes_profiles_and_routing",
            &[],
        )
        .await
        else {
            return;
        };
        fs::write(
            dir.join("routing.toml"),
            "[default]\nchat = \"local-qwen3-coder\"\n",
        )
        .unwrap();
        fs::write(
            dir.join("local-qwen3-coder.toml"),
            "id = \"local-qwen3-coder\"\nprovider = \"llama_cpp\"\nbase_url = \"http://127.0.0.1:8012/v1\"\nmodel = \"qwen3\"\nenabled = true\nsupports_tools = true\nsupports_json = true\n",
        )
        .unwrap();

        let storage = vel_storage::Storage::connect(":memory:").await.unwrap();
        storage.migrate().await.unwrap();

        let settings = apply_llm_settings_update(
            &storage,
            &LlmSettingsUpdateRequest {
                default_chat_profile_id: Some("oauth-openai".to_string()),
                fallback_chat_profile_id: Some("local-qwen3-coder".to_string()),
                openai_compat_profiles: Some(vec![OpenAiCompatProfileUpdateRequest {
                    id: "oauth-openai".to_string(),
                    base_url: "http://127.0.0.1:8014/v1".to_string(),
                    model: "gpt-5.4".to_string(),
                    context_window: Some(32768),
                    enabled: true,
                }]),
                openai_api_profiles: None,
            },
        )
        .await
        .unwrap();

        assert_eq!(
            settings.default_chat_profile_id.as_deref(),
            Some("oauth-openai")
        );
        assert_eq!(
            settings.fallback_chat_profile_id.as_deref(),
            Some("local-qwen3-coder")
        );
        let profile_body = fs::read_to_string(dir.join("oauth-openai.toml")).unwrap();
        assert!(profile_body.contains("provider = \"openai_oauth\""));
        assert!(profile_body.contains("model = \"gpt-5.4\""));
        let routing_body = fs::read_to_string(dir.join("routing.toml")).unwrap();
        assert!(routing_body.contains("chat = \"oauth-openai\""));
        assert!(routing_body.contains("fallback_remote = \"local-qwen3-coder\""));
    }

    #[tokio::test]
    async fn apply_llm_settings_update_persists_openai_api_secrets_without_exposing_them() {
        let Some(dir) = test_env::models_dir(
            module_path!(),
            "apply_llm_settings_update_persists_openai_api_secrets_without_exposing_them",
            &[],
        )
        .await
        else {
            return;
        };
        let storage = vel_storage::Storage::connect(":memory:").await.unwrap();
        storage.migrate().await.unwrap();

        let settings = apply_llm_settings_update(
            &storage,
            &LlmSettingsUpdateRequest {
                default_chat_profile_id: Some("openai-api".to_string()),
                fallback_chat_profile_id: None,
                openai_compat_profiles: None,
                openai_api_profiles: Some(vec![OpenAiApiProfileUpdateRequest {
                    id: "openai-api".to_string(),
                    base_url: "https://api.openai.com/v1".to_string(),
                    model: "gpt-5.4".to_string(),
                    context_window: Some(32768),
                    enabled: true,
                    api_key: Some("sk-test-secret".to_string()),
                }]),
            },
        )
        .await
        .unwrap();

        let saved = storage
            .get_secret_settings_by_prefix(OPENAI_API_SECRET_SETTINGS_PREFIX)
            .await
            .unwrap();
        assert_eq!(
            saved[&openai_api_secret_settings_key("openai-api")]["api_key"],
            "sk-test-secret"
        );
        let public_settings = storage.get_all_settings().await.unwrap();
        assert!(
            !public_settings.contains_key(&openai_api_secret_settings_key("openai-api")),
            "generic settings must not include openai api secret settings"
        );
        let profile = settings
            .profiles
            .iter()
            .find(|profile| profile.id == "openai-api")
            .expect("openai api profile");
        assert!(profile.has_api_key);
        assert_eq!(profile.api_key_source.as_deref(), Some("saved"));
        let profile_body = fs::read_to_string(dir.join("openai-api.toml")).unwrap();
        assert!(profile_body.contains("provider = \"openai_api\""));
        assert!(!profile_body.contains("sk-test-secret"));
    }

    #[tokio::test]
    async fn load_llm_settings_marks_openai_api_env_token_without_exposing_it() {
        let Some(dir) = test_env::models_dir(
            module_path!(),
            "load_llm_settings_marks_openai_api_env_token_without_exposing_it",
            &[
                ("OPENAI_API_KEY", "sk-env-secret"),
                ("VEL_OPENAI_BASE_URL", "http://127.0.0.1:9/v1"),
            ],
        )
        .await
        else {
            return;
        };
        fs::write(
            dir.join("routing.toml"),
            "[default]\nchat = \"openai-api\"\n",
        )
        .unwrap();
        fs::write(
            dir.join("openai-api.toml"),
            "id = \"openai-api\"\nprovider = \"openai_api\"\nbase_url = \"https://api.openai.com/v1\"\nmodel = \"gpt-5.4\"\nenabled = true\nsupports_tools = true\nsupports_json = true\n",
        )
        .unwrap();

        let settings = load_llm_settings_from_disk().unwrap();

        assert!(settings.openai_api_env_token_available);
        let profile = settings
            .profiles
            .iter()
            .find(|profile| profile.id == "openai-api")
            .expect("openai api profile");
        assert!(profile.has_api_key);
        assert_eq!(profile.api_key_source.as_deref(), Some("env"));
        let serialized = serde_json::to_string(&settings).unwrap();
        assert!(!serialized.contains("sk-env-secret"));
    }

    #[tokio::test]
    async fn load_llm_settings_synthesizes_env_openai_profile_without_toml_but_not_default() {
        let Some(dir) = test_env::models_dir(
            module_path!(),
            "load_llm_settings_synthesizes_env_openai_profile_without_toml_but_not_default",
            &[
                ("OPENAI_API_KEY", "sk-env-secret"),
                ("VEL_OPENAI_BASE_URL", "http://127.0.0.1:9/v1"),
            ],
        )
        .await
        else {
            return;
        };
        fs::write(dir.join("routing.toml"), "[default]\n").unwrap();

        let settings = load_llm_settings_from_disk().unwrap();

        assert_eq!(settings.default_chat_profile_id, None);
        let profile = settings
            .profiles
            .iter()
            .find(|profile| profile.id == OPENAI_API_ENV_PROFILE_ID)
            .expect("env openai profile");
        assert_eq!(profile.provider, "openai_api");
        assert_eq!(profile.api_key_source.as_deref(), Some("env"));
        assert!(profile.has_api_key);
    }

    #[tokio::test]
    async fn apply_llm_settings_update_can_explicitly_select_env_openai_profile() {
        let Some(dir) = test_env::models_dir(
            module_path!(),
            "apply_llm_settings_update_can_explicitly_select_env_openai_profile",
            &[
                ("OPENAI_API_KEY", "sk-env-secret"),
                ("VEL_OPENAI_BASE_URL", "http://127.0.0.1:9/v1"),
            ],
        )
        .await
        else {
            return;
        };
        fs::write(dir.join("routing.toml"), "[default]\n").unwrap();
        let storage = vel_storage::Storage::connect(":memory:").await.unwrap();
        storage.migrate().await.unwrap();

        let settings = apply_llm_settings_update(
            &storage,
            &LlmSettingsUpdateRequest {
                default_chat_profile_id: Some(OPENAI_API_ENV_PROFILE_ID.to_string()),
                fallback_chat_profile_id: None,
                openai_compat_profiles: None,
                openai_api_profiles: None,
            },
        )
        .await
        .unwrap();

        assert_eq!(
            settings.default_chat_profile_id.as_deref(),
            Some(OPENAI_API_ENV_PROFILE_ID)
        );
        let routing = std::fs::read_to_string(dir.join("routing.toml")).unwrap();
        assert!(routing.contains("chat = \"openai-api-env\""));
    }
}
