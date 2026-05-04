use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const CURRENT_PROTOCOL_VERSION: &str = "vel_protocol/v1";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProtocolTraceContext {
    pub run_id: String,
    pub trace_id: String,
    #[serde(default)]
    pub parent_run_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProtocolSender {
    pub node_id: String,
    pub actor_id: String,
    pub actor_kind: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CapabilityRequest {
    pub name: String,
    pub scope: String,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProtocolCapabilityGrant {
    pub scope: String,
    #[serde(default)]
    pub resource: Option<String>,
    pub action: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProtocolManifestReference {
    pub manifest_id: String,
    pub runtime_kind: String,
    pub working_directory: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ProtocolPayload {
    Handshake {
        protocol_version: String,
        sdk_name: String,
        sdk_version: String,
        requested_capabilities: Vec<CapabilityRequest>,
    },
    Heartbeat {
        lease_id: String,
        status: String,
    },
    CapabilityRequest {
        requests: Vec<CapabilityRequest>,
    },
    LaunchRequest {
        manifest: ProtocolManifestReference,
        command: Vec<String>,
        #[serde(default)]
        capability_allowlist: Vec<ProtocolCapabilityGrant>,
    },
    ActionBatchSubmit {
        batch_id: String,
        actions: Vec<Value>,
    },
    CapabilityDenied {
        request_name: String,
        scope: String,
        reason: String,
    },
    TerminalState {
        lease_id: String,
        status: String,
        reason: String,
    },
    ProtocolError {
        code: String,
        message: String,
        #[serde(default)]
        retryable: bool,
    },
    ActionResult {
        batch_id: String,
        outcome: String,
        #[serde(default)]
        details: Value,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProtocolEnvelope {
    pub protocol_version: String,
    pub message_id: String,
    pub sent_at: String,
    pub sender: ProtocolSender,
    pub trace: ProtocolTraceContext,
    pub payload: ProtocolPayload,
}

#[derive(thiserror::Error, Debug, PartialEq, Eq)]
pub enum ProtocolValidationError {
    #[error("unsupported protocol version: {0}")]
    UnsupportedVersion(String),
    #[error("handshake payload version does not match envelope version")]
    HandshakeVersionMismatch,
    #[error("protocol field must not be empty: {0}")]
    EmptyField(&'static str),
    #[error("sent_at must be RFC3339: {0}")]
    InvalidSentAt(String),
}

impl ProtocolEnvelope {
    pub fn validate(&self) -> Result<(), ProtocolValidationError> {
        if !is_supported_protocol_version(&self.protocol_version) {
            return Err(ProtocolValidationError::UnsupportedVersion(
                self.protocol_version.clone(),
            ));
        }
        validate_non_empty("message_id", &self.message_id)?;
        validate_non_empty("sender.node_id", &self.sender.node_id)?;
        validate_non_empty("sender.actor_id", &self.sender.actor_id)?;
        validate_non_empty("sender.actor_kind", &self.sender.actor_kind)?;
        validate_non_empty("trace.run_id", &self.trace.run_id)?;
        validate_non_empty("trace.trace_id", &self.trace.trace_id)?;
        time::OffsetDateTime::parse(
            &self.sent_at,
            &time::format_description::well_known::Rfc3339,
        )
        .map_err(|error| ProtocolValidationError::InvalidSentAt(error.to_string()))?;

        if let ProtocolPayload::Handshake {
            protocol_version, ..
        } = &self.payload
        {
            if protocol_version != &self.protocol_version {
                return Err(ProtocolValidationError::HandshakeVersionMismatch);
            }
        }
        validate_payload(&self.payload)?;

        Ok(())
    }
}

fn is_supported_protocol_version(version: &str) -> bool {
    version == CURRENT_PROTOCOL_VERSION
        || version
            .strip_prefix("vel_protocol/v1.")
            .is_some_and(|minor| !minor.is_empty() && minor.chars().all(|c| c.is_ascii_digit()))
}

fn validate_payload(payload: &ProtocolPayload) -> Result<(), ProtocolValidationError> {
    match payload {
        ProtocolPayload::Handshake {
            protocol_version,
            sdk_name,
            sdk_version,
            requested_capabilities,
        } => {
            validate_non_empty("payload.protocol_version", protocol_version)?;
            validate_non_empty("payload.sdk_name", sdk_name)?;
            validate_non_empty("payload.sdk_version", sdk_version)?;
            for request in requested_capabilities {
                validate_capability_request(request)?;
            }
        }
        ProtocolPayload::Heartbeat { lease_id, status } => {
            validate_non_empty("payload.lease_id", lease_id)?;
            validate_non_empty("payload.status", status)?;
        }
        ProtocolPayload::CapabilityRequest { requests } => {
            for request in requests {
                validate_capability_request(request)?;
            }
        }
        ProtocolPayload::LaunchRequest {
            manifest,
            command,
            capability_allowlist,
        } => {
            validate_non_empty("payload.manifest.manifest_id", &manifest.manifest_id)?;
            validate_non_empty("payload.manifest.runtime_kind", &manifest.runtime_kind)?;
            validate_non_empty(
                "payload.manifest.working_directory",
                &manifest.working_directory,
            )?;
            if command.is_empty() {
                return Err(ProtocolValidationError::EmptyField("payload.command"));
            }
            for part in command {
                validate_non_empty("payload.command[]", part)?;
            }
            for grant in capability_allowlist {
                validate_non_empty("payload.capability_allowlist[].scope", &grant.scope)?;
                validate_non_empty("payload.capability_allowlist[].action", &grant.action)?;
            }
        }
        ProtocolPayload::ActionBatchSubmit { batch_id, actions } => {
            validate_non_empty("payload.batch_id", batch_id)?;
            if actions.is_empty() {
                return Err(ProtocolValidationError::EmptyField("payload.actions"));
            }
        }
        ProtocolPayload::CapabilityDenied {
            request_name,
            scope,
            reason,
        } => {
            validate_non_empty("payload.request_name", request_name)?;
            validate_non_empty("payload.scope", scope)?;
            validate_non_empty("payload.reason", reason)?;
        }
        ProtocolPayload::TerminalState {
            lease_id,
            status,
            reason,
        } => {
            validate_non_empty("payload.lease_id", lease_id)?;
            validate_non_empty("payload.status", status)?;
            validate_non_empty("payload.reason", reason)?;
        }
        ProtocolPayload::ProtocolError {
            code,
            message,
            retryable: _,
        } => {
            validate_non_empty("payload.code", code)?;
            validate_non_empty("payload.message", message)?;
        }
        ProtocolPayload::ActionResult {
            batch_id,
            outcome,
            details: _,
        } => {
            validate_non_empty("payload.batch_id", batch_id)?;
            validate_non_empty("payload.outcome", outcome)?;
        }
    }
    Ok(())
}

fn validate_capability_request(request: &CapabilityRequest) -> Result<(), ProtocolValidationError> {
    validate_non_empty("payload.capability.name", &request.name)?;
    validate_non_empty("payload.capability.scope", &request.scope)?;
    validate_non_empty("payload.capability.reason", &request.reason)
}

fn validate_non_empty(field: &'static str, value: &str) -> Result<(), ProtocolValidationError> {
    if value.trim().is_empty() {
        return Err(ProtocolValidationError::EmptyField(field));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value as JsonValue;
    use std::{collections::BTreeSet, fs, path::Path};

    fn repo_file(relative: &str) -> String {
        fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../..")
                .join(relative),
        )
        .expect("repo file should be readable")
    }

    fn render_template_placeholders(raw: &str) -> String {
        raw.replace("{{message_id}}", "msg_template_01")
            .replace("{{sent_at}}", "2026-03-18T21:10:00Z")
            .replace("{{node_id}}", "node_template")
            .replace("{{actor_id}}", "sdk_template")
            .replace("{{run_id}}", "run_template")
            .replace("{{trace_id}}", "trace_template")
            .replace("{{parent_run_id}}", "run_parent_template")
            .replace("{{lease_id}}", "lease_template")
    }

    #[test]
    fn example_parses_and_validates() {
        let raw = repo_file("config/examples/swarm-protocol-envelope.example.json");
        let envelope: ProtocolEnvelope =
            serde_json::from_str(&raw).expect("protocol envelope should parse");
        envelope.validate().expect("example should validate");
    }

    #[test]
    fn template_renders_and_validates() {
        let raw = repo_file("config/templates/swarm-protocol-envelope.template.json");
        let rendered = render_template_placeholders(&raw);
        let envelope: ProtocolEnvelope =
            serde_json::from_str(&rendered).expect("rendered template should parse");
        envelope
            .validate()
            .expect("rendered template should validate");
    }

    #[test]
    fn external_sdk_protocol_fixtures_validate_and_fail_closed() {
        let raw = repo_file("config/examples/external-sdk-protocol-fixtures.example.json");
        let lower = raw.to_ascii_lowercase();
        for forbidden in ["api_key", "credential", "password", "secret", "token"] {
            assert!(
                !lower.contains(forbidden),
                "fixture bundle must not contain raw credential words: {forbidden}"
            );
        }

        let fixtures: JsonValue =
            serde_json::from_str(&raw).expect("fixture bundle should parse as JSON");
        let valid = fixtures["valid_envelopes"]
            .as_array()
            .expect("valid fixtures should be an array");
        let mut valid_ids = BTreeSet::new();
        for case in valid {
            let id = case["id"].as_str().expect("fixture id");
            valid_ids.insert(id.to_string());
            let envelope: ProtocolEnvelope = serde_json::from_value(case["envelope"].clone())
                .unwrap_or_else(|error| panic!("{id} should deserialize: {error}"));
            envelope
                .validate()
                .unwrap_or_else(|error| panic!("{id} should validate: {error}"));
        }
        for required in [
            "valid_launch_request",
            "valid_heartbeat_minor_version",
            "valid_capability_request",
            "valid_action_request",
            "valid_denied_capability",
            "valid_expired_lease_terminal",
            "valid_protocol_error",
        ] {
            assert!(
                valid_ids.contains(required),
                "missing required fixture id {required}"
            );
        }

        let invalid = fixtures["invalid_envelopes"]
            .as_array()
            .expect("invalid fixtures should be an array");
        for case in invalid {
            let id = case["id"].as_str().expect("fixture id");
            let expected_error = case["expected_error"].as_str().expect("expected error");
            match expected_error {
                "unsupported_version" => {
                    let envelope: ProtocolEnvelope =
                        serde_json::from_value(case["envelope"].clone())
                            .expect("unsupported-version fixture should deserialize");
                    assert_eq!(
                        envelope.validate().expect_err("version should fail"),
                        ProtocolValidationError::UnsupportedVersion("vel_protocol/v2".to_string())
                    );
                }
                "unknown_message_type" | "missing_required_field" => {
                    assert!(
                        serde_json::from_value::<ProtocolEnvelope>(case["envelope"].clone())
                            .is_err(),
                        "{id} should fail before validation"
                    );
                }
                other => panic!("unexpected expected_error {other}"),
            }
        }

        let schema: JsonValue = serde_json::from_str(&repo_file(
            "config/schemas/external-sdk-protocol-fixtures.schema.json",
        ))
        .expect("fixture schema should parse");
        assert_eq!(schema["title"], "ExternalSdkProtocolFixtures");

        let manifest: JsonValue =
            serde_json::from_str(&repo_file("config/contracts-manifest.json"))
                .expect("contracts manifest should parse");
        let examples = manifest["contract_examples"]
            .as_array()
            .expect("contract examples should be an array");
        assert!(examples.iter().any(|entry| {
            entry["path"] == "config/examples/external-sdk-protocol-fixtures.example.json"
                && entry["schema"] == "config/schemas/external-sdk-protocol-fixtures.schema.json"
        }));
    }

    #[test]
    fn handshake_version_mismatch_is_rejected() {
        let envelope = ProtocolEnvelope {
            protocol_version: CURRENT_PROTOCOL_VERSION.to_string(),
            message_id: "msg_bad".to_string(),
            sent_at: "2026-03-18T21:00:00Z".to_string(),
            sender: ProtocolSender {
                node_id: "node_local".to_string(),
                actor_id: "sdk_worker".to_string(),
                actor_kind: "external_limb".to_string(),
            },
            trace: ProtocolTraceContext {
                run_id: "run_bad".to_string(),
                trace_id: "trace_bad".to_string(),
                parent_run_id: None,
            },
            payload: ProtocolPayload::Handshake {
                protocol_version: "vel_protocol/v2".to_string(),
                sdk_name: "vel-agent-sdk-rust".to_string(),
                sdk_version: "0.1.0".to_string(),
                requested_capabilities: Vec::new(),
            },
        };

        let error = envelope.validate().expect_err("mismatch should fail");
        assert_eq!(error, ProtocolValidationError::HandshakeVersionMismatch);
    }

    #[test]
    fn manifest_reference_round_trips() {
        let reference = ProtocolManifestReference {
            manifest_id: "manifest_local_cli".to_string(),
            runtime_kind: "local_cli".to_string(),
            working_directory: "/home/jove/code/vel".to_string(),
        };

        let value = serde_json::to_value(&reference).expect("manifest ref should serialize");
        assert_eq!(value["manifest_id"], "manifest_local_cli");
        let decoded: ProtocolManifestReference =
            serde_json::from_value(value).expect("manifest ref should deserialize");
        assert_eq!(decoded.runtime_kind, "local_cli");
    }
}
