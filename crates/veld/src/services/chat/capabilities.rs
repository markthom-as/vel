use serde::{Deserialize, Serialize};

use crate::{errors::AppError, state::AppState};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub(crate) struct AssistantCapabilitySummaryData {
    pub status: String,
    pub summary: String,
    #[serde(default)]
    pub groups: Vec<AssistantCapabilityGroupData>,
    #[serde(default)]
    pub unsupported_actions: Vec<AssistantUnsupportedActionData>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub(crate) struct AssistantCapabilityGroupData {
    pub key: String,
    pub label: String,
    pub mode: String,
    pub available: bool,
    pub summary: String,
    #[serde(default)]
    pub tools: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blocked_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub(crate) struct AssistantUnsupportedActionData {
    pub key: String,
    pub label: String,
    pub message: String,
}

pub(crate) async fn assistant_capability_summary(
    state: &AppState,
) -> Result<AssistantCapabilitySummaryData, AppError> {
    let writeback_enabled = crate::services::operator_settings::runtime_writeback_enabled(
        &state.storage,
        &state.config,
    )
    .await?;

    let mut groups = vec![
        AssistantCapabilityGroupData {
            key: "now_context".to_string(),
            label: "Now and daily orientation".to_string(),
            mode: "read".to_string(),
            available: true,
            summary: "Can read the current Now summary, daily-loop state, surfaced tasks, and compact context briefs.".to_string(),
            tools: vec![
                "vel_get_now".to_string(),
                "vel_get_daily_loop_status".to_string(),
                "vel_get_context_brief".to_string(),
            ],
            blocked_reason: None,
        },
        AssistantCapabilityGroupData {
            key: "local_recall".to_string(),
            label: "Local recall".to_string(),
            mode: "read".to_string(),
            available: true,
            summary: "Can search Vel semantic memory and build bounded recall packs with provenance.".to_string(),
            tools: vec![
                "vel_search_memory".to_string(),
                "vel_get_recall_context".to_string(),
            ],
            blocked_reason: None,
        },
        AssistantCapabilityGroupData {
            key: "calendar".to_string(),
            label: "Calendar".to_string(),
            mode: "read".to_string(),
            available: true,
            summary: "Can inspect calendar events surfaced in Now; calendar mutation is not available through chat.".to_string(),
            tools: vec![
                "vel_list_calendar_events".to_string(),
                "vel_get_calendar_event".to_string(),
            ],
            blocked_reason: None,
        },
        AssistantCapabilityGroupData {
            key: "threads_projects_people".to_string(),
            label: "Threads, projects, and people".to_string(),
            mode: "read".to_string(),
            available: true,
            summary: "Can list local threads, projects, people, and open commitments for continuity.".to_string(),
            tools: vec![
                "vel_list_threads".to_string(),
                "vel_list_projects".to_string(),
                "vel_list_people".to_string(),
                "vel_list_open_commitments".to_string(),
            ],
            blocked_reason: None,
        },
    ];

    groups.push(AssistantCapabilityGroupData {
        key: "todoist_writeback".to_string(),
        label: "Todoist writeback".to_string(),
        mode: "writeback".to_string(),
        available: writeback_enabled,
        summary: if writeback_enabled {
            "Can request bounded Todoist create, update, complete, and reopen operations through Vel writeback checks.".to_string()
        } else {
            "Todoist mutation requests are blocked while SAFE MODE/writeback is disabled.".to_string()
        },
        tools: vec![
            "vel_create_todoist_task".to_string(),
            "vel_update_todoist_task".to_string(),
            "vel_complete_todoist_task".to_string(),
            "vel_reopen_todoist_task".to_string(),
        ],
        blocked_reason: if writeback_enabled {
            None
        } else {
            Some(crate::services::writeback::SAFE_MODE_MESSAGE.to_string())
        },
    });

    let unsupported_actions = vec![
        AssistantUnsupportedActionData {
            key: "calendar_mutation".to_string(),
            label: "Calendar mutation".to_string(),
            message: "Calendar writes are not available through chat; the assistant must not pretend a calendar event was created or changed.".to_string(),
        },
        AssistantUnsupportedActionData {
            key: "repo_mutation_without_handoff".to_string(),
            label: "Repo/code mutation without handoff".to_string(),
            message: "Repo or code edits require an approved supervised execution handoff; chat alone has no direct write authority.".to_string(),
        },
        AssistantUnsupportedActionData {
            key: "unknown_tools".to_string(),
            label: "Unknown tools".to_string(),
            message: "Unknown or unsupported chat tools fail closed.".to_string(),
        },
    ];

    Ok(AssistantCapabilitySummaryData {
        status: if writeback_enabled {
            "writes_available".to_string()
        } else {
            "read_mostly".to_string()
        },
        summary: if writeback_enabled {
            "Assistant can read local context and request bounded writeback through configured gates."
                .to_string()
        } else {
            "Assistant can read local context and propose actions; mutation tools are blocked by SAFE MODE."
                .to_string()
        },
        groups,
        unsupported_actions,
    })
}

pub(crate) fn render_capability_prompt(summary: &AssistantCapabilitySummaryData) -> String {
    let mut lines = vec![format!("Assistant capability status: {}", summary.summary)];
    for group in &summary.groups {
        let availability = if group.available {
            "available"
        } else {
            "blocked"
        };
        lines.push(format!(
            "- {} [{}; {}]: {}",
            group.label, group.mode, availability, group.summary
        ));
        if let Some(reason) = group.blocked_reason.as_deref() {
            lines.push(format!("  Blocked reason: {reason}"));
        }
    }
    if !summary.unsupported_actions.is_empty() {
        lines.push("Unsupported actions:".to_string());
        for action in &summary.unsupported_actions {
            lines.push(format!("- {}: {}", action.label, action.message));
        }
    }
    lines.join("\n")
}
