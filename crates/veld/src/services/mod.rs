//! Application service layer. Routes call these; services contain logic and use storage/config.
//!
//! **Read vs evaluate boundary:** Explain and read routes use only storage (read-only). The only
//! entry point for recompute-and-persist is [evaluate::run]. See docs/tickets/repo-feedback/001.

use vel_config::AppConfig;

use crate::state::AppState;

pub mod action_registry;
pub mod adaptive_policies;
pub mod agent_grounding;
pub mod agent_protocol;
pub mod apple_behavior;
pub mod apple_voice;
pub mod audit_emitter;
pub mod availability_projection;
pub mod backup;
pub mod broker;
pub mod calendar_explain;
pub mod capability_resolver;
pub mod chat;
pub mod chat_readiness;
pub mod check_in;
pub mod client_sync;
pub mod command_lang;
pub mod commitment_scheduling;
pub mod commitment_write_bridge;
pub mod components;
pub mod conflict_classifier;
pub mod connect_runtime;
pub mod context_generation;
pub mod context_runs;
pub mod core_module_bootstrap;
pub mod daily_loop;
pub mod daily_loop_inputs;
pub mod daily_loop_overdue;
pub mod day_plan;
pub mod doctor;
pub mod evaluate;
pub mod execution_context;
pub mod execution_launch;
pub mod execution_routing;
pub mod explain;
pub mod gcal_write_bridge;
pub mod grant_resolver;
pub mod harness_llm;
pub mod inference;
pub(crate) mod integration_runtime;
pub mod integrations;
pub(crate) mod integrations_email;
pub(crate) mod integrations_github;
pub(crate) mod integrations_google;
pub(crate) mod integrations_host;
pub(crate) mod integrations_todoist;
pub mod journal;
pub(crate) mod lan_discovery;
pub mod linking;
pub mod llm_settings;
pub(crate) mod local_network;
pub mod module_activation;
pub mod module_policy_bridge;
pub mod mutation_guard;
pub mod now;
pub mod nudge_engine;
pub mod nudges;
pub mod object_actions;
pub mod operator_queue;
pub(crate) mod operator_settings;
pub mod ownership_resolver;
pub mod people;
pub mod planning_profile;
pub mod policy_evaluator;
pub mod projects;
pub mod provider_module_registration;
pub mod recurrence_materialization;
pub mod redaction;
pub mod reflow;
pub mod registry_loader;
pub mod retrieval;
pub mod risk;
pub mod sandbox;
pub mod skill_invocation;
pub mod sleep_boundary;
pub mod speech_engine;
pub mod suggestions;
pub mod synthesis;
pub(crate) mod tailscale;
pub(crate) mod time_format;
pub mod timezone;
pub mod todoist_write_bridge;
pub mod tool_runner;
pub mod uncertainty;
pub mod wasm_guest_runtime;
pub mod workflow_context_binding;
pub mod workflow_runner;
pub mod write_intent_dispatch;
pub mod writeback;

// HTTP tests with synthetic cluster members must not discover the executor's
// actual interfaces or peers. Scope this to the request future, never global env.
#[cfg(test)]
tokio::task_local! {
    pub(crate) static ISOLATED_NETWORK_FIXTURE: ();
}

#[cfg(test)]
pub(crate) fn isolated_network_fixture() -> bool {
    ISOLATED_NETWORK_FIXTURE.try_with(|_| ()).is_ok()
}

pub async fn run_lan_discovery_responder(state: AppState) {
    lan_discovery::run_responder(state).await;
}

pub fn discover_lan_base_url(config: &AppConfig) -> Option<String> {
    local_network::discover_lan_base_url(config)
}

pub async fn discover_tailscale_base_url(config: &AppConfig) -> Option<String> {
    tailscale::discover_base_url(config).await
}
