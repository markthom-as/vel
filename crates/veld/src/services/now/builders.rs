use super::*;

pub(in crate::services::now) fn build_reasons_typed(
    context: &CurrentContextV1,
    attention_reasons: &[String],
) -> Vec<String> {
    let mut reasons = Vec::new();
    if !context.mode.is_empty() {
        reasons.push(format!("Mode: {}", label_for_mode(&context.mode).label));
    }
    if context.prep_window_active {
        reasons.push("Prep window active".to_string());
    }
    if context.commute_window_active {
        reasons.push("Commute window active".to_string());
    }
    if context.meds_status == "pending" {
        reasons.push("Medication task is still pending".to_string());
    }
    reasons.extend(attention_reasons.iter().cloned());
    reasons.truncate(8);
    reasons
}

pub(in crate::services::now) fn merge_attention_reasons(
    context_attention_reasons: &[String],
    recent_watch_signals: &[crate::services::apple_behavior::RecentWatchSignalSummary],
) -> Vec<String> {
    let mut reasons = context_attention_reasons.to_vec();
    for signal in recent_watch_signals {
        let mut reason = format!("{} was reported from watch input.", signal.label);
        if let Some(note) = signal.note.as_deref() {
            reason.push_str(&format!(" Note: {note}."));
        }
        if !reasons.iter().any(|existing| existing == &reason) {
            reasons.push(reason);
        }
    }
    reasons.truncate(8);
    reasons
}

pub(in crate::services::now) fn context_source_activity_typed(
    context: &CurrentContextV1,
    key: &str,
    label: &str,
    typed_summary: Option<JsonValue>,
) -> Option<NowSourceActivityOutput> {
    let summary = typed_summary.or_else(|| context.extra.get(key).cloned())?;
    let timestamp = summary
        .get("timestamp")
        .and_then(JsonValue::as_i64)
        .unwrap_or(context.computed_at);
    Some(NowSourceActivityOutput {
        label: label.to_string(),
        timestamp,
        summary,
    })
}

pub(in crate::services::now) async fn build_trust_readiness(
    storage: &Storage,
    freshness: &NowFreshnessOutput,
    action_queue: &crate::services::operator_queue::ActionQueueSnapshot,
) -> Result<TrustReadinessOutput, AppError> {
    let backup = crate::services::backup::backup_trust_for_storage(storage).await?;
    Ok(build_trust_readiness_from_parts(
        Some(&backup),
        freshness,
        &action_queue.review_snapshot,
        action_queue.pending_writebacks.len() as u32,
        action_queue.conflicts.len() as u32,
        &action_queue.action_items,
    ))
}

pub(in crate::services::now) fn empty_now(
    now_ts: i64,
    timezone: &str,
    config: &AppConfig,
    check_in: Option<CheckInCard>,
    action_queue: &crate::services::operator_queue::ActionQueueSnapshot,
    mesh_summary: Option<NowMeshSummaryOutput>,
    planning_profile_summary: crate::services::planning_profile::PlanningProfileProposalSummary,
    commitment_scheduling_summary:
        crate::services::commitment_scheduling::CommitmentSchedulingProposalSummary,
    apple_behavior_summary: Option<&AppleBehaviorSummary>,
) -> NowOutput {
    let freshness = NowFreshnessOutput {
        overall_status: "stale".to_string(),
        sources: vec![NowFreshnessEntryOutput {
            key: "context".to_string(),
            label: "Context".to_string(),
            status: "missing".to_string(),
            last_sync_at: None,
            age_seconds: None,
            guidance: None,
        }],
    };
    let trust_readiness = build_trust_readiness_from_parts(
        None,
        &freshness,
        &action_queue.review_snapshot,
        action_queue.pending_writebacks.len() as u32,
        action_queue.conflicts.len() as u32,
        &action_queue.action_items,
    );
    NowOutput {
        computed_at: now_ts,
        timezone: timezone.to_string(),
        header: Some(build_header(
            config,
            &action_queue.action_items,
            check_in.as_ref(),
            None,
            None,
            &planning_profile_summary,
            &commitment_scheduling_summary,
        )),
        mesh_summary: mesh_summary.clone(),
        status_row: Some(empty_status_row(now_ts, timezone)),
        context_line: Some(NowContextLineOutput {
            text: "No active context yet. Sync integrations or run evaluate.".to_string(),
            thread_id: None,
            fallback_used: true,
        }),
        nudge_bars: build_nudge_bars(
            check_in.as_ref(),
            None,
            &action_queue.action_items,
            mesh_summary.as_ref(),
            None,
            &[],
            None,
            None,
            OffsetDateTime::from_unix_timestamp(now_ts)
                .expect("empty now timestamp should convert to offset datetime"),
        ),
        task_lane: Some(NowTaskLaneOutput {
            active: None,
            pending: Vec::new(),
            active_items: Vec::new(),
            next_up: Vec::new(),
            inbox: Vec::new(),
            if_time_allows: Vec::new(),
            completed: Vec::new(),
            recent_completed: Vec::new(),
            overflow_count: 0,
        }),
        next_up_items: Vec::new(),
        progress: NowProgressOutput {
            base_count: 1,
            completed_count: 0,
            backlog_count: 0,
            completed_ratio: 0.0,
            backlog_ratio: 0.0,
        },
        docked_input: Some(build_docked_input()),
        overview: empty_overview(&freshness, &trust_readiness),
        summary: NowSummaryOutput {
            mode: label("unknown", "Unknown"),
            phase: label("unknown", "Unknown"),
            meds: label("unknown", "Unknown"),
            risk: risk_summary("unknown", None),
        },
        schedule: NowScheduleOutput {
            empty_message: Some(
                "No current context yet. Sync calendar sources or run evaluate.".to_string(),
            ),
            next_event: None,
            upcoming_events: Vec::new(),
            following_day_events: Vec::new(),
        },
        tasks: NowTasksOutput {
            todoist: Vec::new(),
            other_open: Vec::new(),
            next_commitment: None,
        },
        attention: NowAttentionOutput {
            state: label("unknown", "Unknown"),
            drift: label("none", "None"),
            severity: label("none", "None"),
            confidence: None,
            reasons: Vec::new(),
        },
        sources: NowSourcesOutput {
            git_activity: None,
            health: apple_behavior_summary.map(|summary| NowSourceActivityOutput {
                label: "Apple behavior".to_string(),
                timestamp: summary.generated_at,
                summary: crate::services::apple_behavior::summary_to_source_activity(summary),
            }),
            mood: None,
            pain: None,
            note_document: None,
            assistant_message: None,
        },
        freshness: freshness.clone(),
        trust_readiness,
        planning_profile_summary: (!planning_profile_summary.is_empty())
            .then_some(planning_profile_summary),
        commitment_scheduling_summary: (!commitment_scheduling_summary.is_empty())
            .then_some(commitment_scheduling_summary),
        check_in,
        day_plan: None,
        reflow: None,
        reflow_status: None,
        action_items: select_now_action_items(&action_queue.action_items, 5),
        review_snapshot: action_queue.review_snapshot.clone(),
        pending_writebacks: action_queue.pending_writebacks.clone(),
        conflicts: action_queue.conflicts.clone(),
        people: Vec::new(),
        reasons: vec![
            "No current context yet. Sync integrations or run evaluate.".to_string(),
            "Operator follow-through still surfaces pending review, writeback, and recovery work."
                .to_string(),
        ],
        debug: NowDebugOutput {
            raw_context: json!({}),
            signals_used: Vec::new(),
            commitments_used: Vec::new(),
            risk_used: Vec::new(),
        },
    }
}

pub(in crate::services::now) fn build_header(
    config: &AppConfig,
    action_items: &[ActionItem],
    check_in: Option<&CheckInCard>,
    reflow: Option<&ReflowCard>,
    reflow_status: Option<&CurrentContextReflowStatus>,
    planning_profile_summary: &crate::services::planning_profile::PlanningProfileProposalSummary,
    commitment_scheduling_summary: &crate::services::commitment_scheduling::CommitmentSchedulingProposalSummary,
) -> NowHeaderOutput {
    let now_items = action_items
        .iter()
        .filter(|item| item.surface == vel_core::ActionSurface::Now)
        .count() as u32;
    let snoozed_count = action_items
        .iter()
        .filter(|item| item.snoozed_until.is_some())
        .count() as u32;
    let review_apply_count = planning_profile_summary.pending_count
        + commitment_scheduling_summary.pending_count
        + action_items
            .iter()
            .filter(|item| matches!(item.kind, ActionKind::Review | ActionKind::Conflict))
            .count() as u32;
    let reflow_count = u32::from(reflow.is_some() || reflow_status.is_some());
    let follow_up_count = action_items
        .iter()
        .filter(|item| item.thread_route.is_some())
        .count() as u32;

    NowHeaderOutput {
        title: resolve_now_title(config),
        buckets: vec![
            header_bucket(config, "threads_by_type", now_items, now_items > 0, None),
            header_bucket(
                config,
                "needs_input",
                u32::from(check_in.map(|card| card.blocking).unwrap_or(false)),
                check_in.map(|card| card.blocking).unwrap_or(false),
                check_in
                    .and_then(|card| card.escalation.as_ref())
                    .and_then(|escalation| escalation.thread_id.clone()),
            ),
            header_bucket(config, "new_nudges", now_items, now_items > 0, None),
            header_bucket(config, "search_filter", 0, false, None),
            header_bucket(config, "snoozed", snoozed_count, false, None),
            header_bucket(
                config,
                "review_apply",
                review_apply_count,
                review_apply_count > 0,
                planning_profile_summary
                    .latest_pending
                    .as_ref()
                    .map(|item| item.thread_id.clone())
                    .or_else(|| {
                        commitment_scheduling_summary
                            .latest_pending
                            .as_ref()
                            .map(|item| item.thread_id.clone())
                    }),
            ),
            header_bucket(
                config,
                "reflow",
                reflow_count,
                reflow_count > 0,
                reflow_status.and_then(|status| status.thread_id.clone()),
            ),
            header_bucket(
                config,
                "follow_up",
                follow_up_count,
                follow_up_count > 0,
                None,
            ),
        ],
    }
}

pub(in crate::services::now) fn header_bucket(
    config: &AppConfig,
    kind: &str,
    count: u32,
    urgent: bool,
    route_thread_id: Option<String>,
) -> NowHeaderBucketOutput {
    NowHeaderBucketOutput {
        kind: kind.to_string(),
        count,
        count_display: now_count_display_mode(config),
        urgent,
        route_thread_id,
    }
}

pub(in crate::services::now) fn resolve_now_title(config: &AppConfig) -> String {
    match config.now.title_mode {
        NowTitleMode::OperatorNamePossessive => config
            .node_display_name
            .as_ref()
            .filter(|value| !value.trim().is_empty())
            .map(|value| format!("{value}'s Now"))
            .unwrap_or_else(|| "Now".to_string()),
        NowTitleMode::Literal => config
            .now
            .title_literal
            .as_ref()
            .filter(|value| !value.trim().is_empty())
            .cloned()
            .unwrap_or_else(|| "Now".to_string()),
    }
}

pub(in crate::services::now) fn now_count_display_mode(config: &AppConfig) -> String {
    match config.now.bucket_count_display {
        NowCountDisplayMode::AlwaysShow => "always_show",
        NowCountDisplayMode::ShowNonzero => "show_nonzero",
        NowCountDisplayMode::HiddenUntilActive => "hidden_until_active",
    }
    .to_string()
}

pub(in crate::services::now) fn build_status_row(
    now: OffsetDateTime,
    timezone: &crate::services::timezone::ResolvedTimeZone,
    task_buckets: &NowTaskBuckets,
    next_event: Option<&NowEventOutput>,
) -> NowStatusRowOutput {
    let (hour, minute) = crate::services::timezone::local_hour_minute(timezone, now);
    let context_label = if let Some(task) = task_buckets.next_commitment.as_ref() {
        task.text.clone()
    } else if let Some(event) = next_event {
        event.title.clone()
    } else {
        "No active context".to_string()
    };
    let elapsed_label = next_event
        .filter(|event| event.start_ts <= now.unix_timestamp())
        .map(|event| format_elapsed_minutes(now.unix_timestamp() - event.start_ts))
        .unwrap_or_else(|| "No active task".to_string());

    NowStatusRowOutput {
        date_label: crate::services::timezone::local_date_string(timezone, now),
        time_label: format!("{hour:02}:{minute:02}"),
        context_label,
        elapsed_label,
    }
}

pub(in crate::services::now) fn empty_status_row(
    now_ts: i64,
    timezone: &str,
) -> NowStatusRowOutput {
    let now = OffsetDateTime::from_unix_timestamp(now_ts).expect("timestamp should convert");
    let timezone = crate::services::timezone::ResolvedTimeZone::parse(timezone)
        .unwrap_or_else(|_| crate::services::timezone::ResolvedTimeZone::utc());
    build_status_row(
        now,
        &timezone,
        &NowTaskBuckets {
            next_commitment: None,
            in_play: Vec::new(),
            pullable: Vec::new(),
        },
        None,
    )
}

pub(in crate::services::now) fn build_context_line(
    overview: &NowOverviewOutput,
    task_buckets: &NowTaskBuckets,
    next_event: Option<&NowEventOutput>,
    trust_readiness: &TrustReadinessOutput,
) -> NowContextLineOutput {
    let text = if let Some(action) = overview.dominant_action.as_ref() {
        action.summary.clone()
    } else if let Some(task) = task_buckets.next_commitment.as_ref() {
        format!("{} is the next ranked task for the current day.", task.text)
    } else if let Some(event) = next_event {
        format!("{} is the next calendar anchor for the day.", event.title)
    } else {
        trust_readiness.summary.clone()
    };

    NowContextLineOutput {
        text,
        thread_id: None,
        fallback_used: true,
    }
}

pub(in crate::services::now) async fn build_mesh_summary(
    state: &AppState,
    queued_write_count: u32,
) -> Result<NowMeshSummaryOutput, AppError> {
    let bootstrap = crate::services::client_sync::effective_cluster_bootstrap_data(state).await?;
    let workers = crate::services::client_sync::cluster_workers_data(state).await?;

    let authority_label = if bootstrap.active_authority_node_id == bootstrap.node_id {
        bootstrap.node_display_name.clone()
    } else {
        bootstrap
            .linked_nodes
            .iter()
            .find(|node| node.node_id == bootstrap.active_authority_node_id)
            .map(|node| node.node_display_name.clone())
            .unwrap_or_else(|| bootstrap.active_authority_node_id.clone())
    };

    let linked_node_count = bootstrap.linked_nodes.len() as u32;
    let any_ready = workers
        .workers
        .iter()
        .any(|worker| worker.status == "ready" || worker.sync_status == "ready");
    let any_offline = workers
        .workers
        .iter()
        .any(|worker| worker.status == "offline" || worker.sync_status == "offline");
    let any_stale = workers.workers.iter().any(|worker| {
        matches!(
            worker.sync_status.as_str(),
            "degraded" | "discovered_via_tailscale" | "discovered_via_lan" | "unknown"
        ) || worker.last_sync_error.is_some()
    });

    let sync_state = if linked_node_count == 0 && workers.workers.is_empty() {
        "local_only"
    } else if any_ready {
        "synced"
    } else if any_offline {
        "offline"
    } else {
        "stale"
    };

    let last_sync_at = workers
        .workers
        .iter()
        .filter_map(|worker| {
            worker
                .last_upstream_sync_at
                .max(worker.last_downstream_sync_at)
        })
        .max()
        .or_else(|| {
            bootstrap
                .linked_nodes
                .iter()
                .filter_map(|node| node.last_seen_at.map(|value| value.unix_timestamp()))
                .max()
        });

    let linking_needs_review = bootstrap
        .linked_nodes
        .iter()
        .any(|node| !matches!(node.status, vel_core::LinkStatus::Linked))
        || workers
            .workers
            .iter()
            .any(|worker| worker.incoming_linking_prompt.is_some());

    let repair_route = if linking_needs_review {
        Some(NowRepairRouteOutput {
            target: "settings_linking".to_string(),
            summary: "Linking or paired-node trust needs review before relying on cross-client continuity."
                .to_string(),
        })
    } else if sync_state == "offline" {
        Some(NowRepairRouteOutput {
            target: "settings_sync".to_string(),
            summary: "This client is offline or disconnected from the shared authority runtime."
                .to_string(),
        })
    } else if sync_state == "stale" || any_stale || queued_write_count > 0 {
        Some(NowRepairRouteOutput {
            target: "settings_recovery".to_string(),
            summary:
                "Sync or queued-write posture needs review before trusting all cross-client state."
                    .to_string(),
        })
    } else {
        None
    };

    let urgent = repair_route.is_some() && (sync_state != "local_only" || queued_write_count > 0);

    Ok(NowMeshSummaryOutput {
        authority_node_id: bootstrap.active_authority_node_id,
        authority_label,
        sync_state: sync_state.to_string(),
        linked_node_count,
        queued_write_count,
        last_sync_at,
        urgent,
        repair_route,
    })
}

pub(in crate::services::now) fn build_nudge_bars(
    check_in: Option<&CheckInCard>,
    reflow: Option<&ReflowCard>,
    action_items: &[ActionItem],
    mesh_summary: Option<&NowMeshSummaryOutput>,
    task_lane: Option<&NowTaskLaneOutput>,
    all_open_tasks: &[NowTaskOutput],
    context_line: Option<&NowContextLineOutput>,
    docked_input: Option<&NowDockedInputOutput>,
    now: OffsetDateTime,
) -> Vec<NowNudgeBarOutput> {
    let mut bars = Vec::new();

    if let Some(card) = check_in {
        bars.push(NowNudgeBarOutput {
            id: card.id.to_string(),
            kind: "needs_input".to_string(),
            title: card.title.clone(),
            summary: card.summary.clone(),
            urgent: card.blocking,
            primary_thread_id: card
                .escalation
                .as_ref()
                .and_then(|escalation| escalation.thread_id.clone()),
            actions: card
                .transitions
                .iter()
                .map(|transition| NowNudgeActionOutput {
                    kind: transition.kind.to_string(),
                    label: transition.label.clone(),
                })
                .collect(),
        });
    }

    if let Some(card) = reflow {
        bars.push(NowNudgeBarOutput {
            id: card.id.to_string(),
            kind: "reflow_proposal".to_string(),
            title: card.title.clone(),
            summary: card.summary.clone(),
            urgent: matches!(
                card.severity,
                ReflowSeverity::Critical | ReflowSeverity::High
            ),
            primary_thread_id: None,
            actions: card
                .transitions
                .iter()
                .map(|transition| NowNudgeActionOutput {
                    kind: transition.kind.to_string(),
                    label: transition.label.clone(),
                })
                .collect(),
        });
    }

    if let Some(mesh_summary) = mesh_summary.filter(|summary| summary.urgent) {
        bars.push(NowNudgeBarOutput {
            id: "mesh_summary_warning".to_string(),
            kind: "trust_warning".to_string(),
            title: format!("{} needs attention", mesh_summary.authority_label),
            summary: mesh_summary
                .repair_route
                .as_ref()
                .map(|route| route.summary.clone())
                .unwrap_or_else(|| {
                    "Cross-client trust posture needs review before relying on current state."
                        .to_string()
                }),
            urgent: true,
            primary_thread_id: None,
            actions: vec![NowNudgeActionOutput {
                kind: "open_settings".to_string(),
                label: "Open settings".to_string(),
            }],
        });
    }

    if let Some(overdue_bar) =
        build_overdue_nudge_bar(task_lane, all_open_tasks, context_line, docked_input, now)
    {
        bars.push(overdue_bar);
    }

    for item in action_items
        .iter()
        .filter(|item| item.surface == vel_core::ActionSurface::Now)
        .filter(|item| !suppress_action_item_nudge(item))
        .take(3)
    {
        bars.push(NowNudgeBarOutput {
            id: item.id.to_string(),
            kind: map_action_item_to_bar_kind(item.kind),
            title: item.title.clone(),
            summary: item.summary.clone(),
            urgent: item.rank >= 80,
            primary_thread_id: item
                .thread_route
                .as_ref()
                .and_then(|route| route.thread_id.clone()),
            actions: vec![NowNudgeActionOutput {
                kind: "accept".to_string(),
                label: item
                    .thread_route
                    .as_ref()
                    .map(|route| route.label.clone())
                    .unwrap_or_else(|| "Accept".to_string()),
            }],
        });
    }

    bars
}

pub(in crate::services::now) fn build_overdue_nudge_bar(
    task_lane: Option<&NowTaskLaneOutput>,
    all_open_tasks: &[NowTaskOutput],
    context_line: Option<&NowContextLineOutput>,
    docked_input: Option<&NowDockedInputOutput>,
    now: OffsetDateTime,
) -> Option<NowNudgeBarOutput> {
    let overdue_ids = all_open_tasks
        .iter()
        .filter_map(|task| {
            task.due_at
                .filter(|due_at| due_at.unix_timestamp() < now.unix_timestamp())
                .map(|_| task.id.clone())
        })
        .collect::<Vec<_>>();
    if overdue_ids.is_empty() {
        return None;
    }

    let primary_thread_id = context_line
        .and_then(|line| line.thread_id.clone())
        .or_else(|| docked_input.and_then(|input| input.day_thread_id.clone()))
        .or_else(|| {
            task_lane
                .into_iter()
                .flat_map(|lane| {
                    lane.active_items
                        .iter()
                        .chain(lane.next_up.iter())
                        .chain(lane.inbox.iter())
                        .chain(lane.if_time_allows.iter())
                        .chain(lane.completed.iter())
                })
                .find_map(|item| item.primary_thread_id.clone())
        });
    let overdue_count = overdue_ids.len();

    let mut actions = vec![
        NowNudgeActionOutput {
            kind: format!("reschedule_today:{}", overdue_ids.join(",")),
            label: "Reschedule all to today".to_string(),
        },
        NowNudgeActionOutput {
            kind: "jump_backlog:now-backlog".to_string(),
            label: "Review backlog".to_string(),
        },
    ];
    if primary_thread_id.is_some() {
        actions.push(NowNudgeActionOutput {
            kind: "open_thread".to_string(),
            label: "Open thread".to_string(),
        });
    }

    Some(NowNudgeBarOutput {
        id: "todoist_overdue_backlog".to_string(),
        kind: "nudge".to_string(),
        title: format!(
            "{} overdue {} still unresolved",
            overdue_count,
            if overdue_count == 1 { "item is" } else { "items are" }
        ),
        summary: "Overdue work stays visible until you commit it into the day, keep it in backlog, or reschedule it to today without committing it.".to_string(),
        urgent: true,
        primary_thread_id,
        actions,
    })
}

pub(in crate::services::now) fn suppress_action_item_nudge(item: &ActionItem) -> bool {
    item.kind == ActionKind::NextStep
        && item.summary == "This commitment is overdue and should be handled or rescheduled."
        && item
            .evidence
            .iter()
            .any(|evidence| evidence.source_kind == "commitment")
}

pub(in crate::services::now) fn map_action_item_to_bar_kind(kind: ActionKind) -> String {
    match kind {
        ActionKind::Review => "review_request",
        ActionKind::Freshness => "freshness_warning",
        ActionKind::Recovery | ActionKind::Conflict | ActionKind::Linking => "trust_warning",
        _ => "nudge",
    }
    .to_string()
}

pub(in crate::services::now) fn build_docked_input() -> NowDockedInputOutput {
    NowDockedInputOutput {
        supported_intents: vec![
            "task".to_string(),
            "url".to_string(),
            "question".to_string(),
            "note".to_string(),
            "command".to_string(),
            "continuation".to_string(),
            "reflection".to_string(),
            "scheduling".to_string(),
        ],
        day_thread_id: None,
        raw_capture_thread_id: None,
    }
}

pub(in crate::services::now) fn format_elapsed_minutes(seconds: i64) -> String {
    let minutes = (seconds.max(0) / 60).max(1);
    format!("{minutes}m")
}

pub(in crate::services::now) fn build_overview(
    context: &CurrentContextV1,
    now_ts: i64,
    schedule_empty_message: &Option<String>,
    next_event: Option<&NowEventOutput>,
    task_buckets: &NowTaskBuckets,
    check_in: Option<&CheckInCard>,
    reflow: Option<&ReflowCard>,
    action_items: &[ActionItem],
    freshness: &NowFreshnessOutput,
    trust_readiness: &TrustReadinessOutput,
) -> NowOverviewOutput {
    let dominant_action =
        build_dominant_action(check_in, reflow, action_items, task_buckets, next_event);
    let visible_nudge = build_visible_nudge(context, action_items, dominant_action.as_ref());
    let suggestions = if dominant_action.is_none() {
        build_suggestions(
            schedule_empty_message,
            next_event,
            task_buckets,
            action_items,
        )
    } else {
        Vec::new()
    };

    NowOverviewOutput {
        dominant_action,
        today_timeline: build_today_timeline(now_ts, next_event, task_buckets),
        visible_nudge,
        why_state: build_why_state(context, freshness, trust_readiness),
        suggestions,
        decision_options: vec![
            "accept".to_string(),
            "choose".to_string(),
            "thread".to_string(),
            "close".to_string(),
        ],
    }
}

pub(in crate::services::now) fn empty_overview(
    freshness: &NowFreshnessOutput,
    trust_readiness: &TrustReadinessOutput,
) -> NowOverviewOutput {
    NowOverviewOutput {
        dominant_action: None,
        today_timeline: Vec::new(),
        visible_nudge: None,
        why_state: vec![
            NowOverviewWhyStateOutput {
                label: "Freshness".to_string(),
                detail: match freshness.overall_status.as_str() {
                    "stale" => {
                        "Current context is stale; sync integrations or run evaluate.".to_string()
                    }
                    "missing" => {
                        "Current context is missing; sync integrations or run evaluate.".to_string()
                    }
                    status => format!("Current context status is {status}."),
                },
            },
            NowOverviewWhyStateOutput {
                label: "Trust".to_string(),
                detail: trust_readiness.summary.clone(),
            },
        ],
        suggestions: vec![NowOverviewSuggestionOutput {
            id: "sync_context".to_string(),
            kind: "recovery".to_string(),
            title: "Recover current context".to_string(),
            summary:
                "Sync integrations or run evaluate so Now can assemble the current-day overview."
                    .to_string(),
        }],
        decision_options: vec![
            "accept".to_string(),
            "choose".to_string(),
            "thread".to_string(),
            "close".to_string(),
        ],
    }
}

pub(in crate::services::now) fn build_dominant_action(
    check_in: Option<&CheckInCard>,
    reflow: Option<&ReflowCard>,
    action_items: &[ActionItem],
    task_buckets: &NowTaskBuckets,
    next_event: Option<&NowEventOutput>,
) -> Option<NowOverviewActionOutput> {
    if let Some(check_in) = check_in.filter(|item| item.blocking) {
        return Some(NowOverviewActionOutput {
            kind: "check_in".to_string(),
            title: check_in.title.clone(),
            summary: check_in.summary.clone(),
            reference_id: Some(check_in.id.to_string()),
        });
    }

    if let Some(reflow) = reflow.filter(|item| {
        item.severity == ReflowSeverity::Critical || item.severity == ReflowSeverity::High
    }) {
        return Some(NowOverviewActionOutput {
            kind: "reflow".to_string(),
            title: reflow.title.clone(),
            summary: reflow.summary.clone(),
            reference_id: Some(reflow.id.to_string()),
        });
    }

    if let Some(item) = action_items.first() {
        return Some(NowOverviewActionOutput {
            kind: item.kind.to_string(),
            title: item.title.clone(),
            summary: item.summary.clone(),
            reference_id: Some(item.id.to_string()),
        });
    }

    if let Some(task) = task_buckets.next_commitment.as_ref() {
        return Some(NowOverviewActionOutput {
            kind: "commitment".to_string(),
            title: task.text.clone(),
            summary: task
                .project
                .as_ref()
                .map(|project| format!("Next open commitment in {project}."))
                .unwrap_or_else(|| "Next open commitment is ready for review.".to_string()),
            reference_id: Some(task.id.clone()),
        });
    }

    next_event.map(|event| NowOverviewActionOutput {
        kind: "calendar_event".to_string(),
        title: event.title.clone(),
        summary: "Upcoming calendar event anchors the next part of the day.".to_string(),
        reference_id: None,
    })
}

pub(in crate::services::now) fn build_visible_nudge(
    context: &CurrentContextV1,
    action_items: &[ActionItem],
    dominant_action: Option<&NowOverviewActionOutput>,
) -> Option<NowOverviewNudgeOutput> {
    if let Some(item) = action_items.iter().find(|item| {
        item.surface == vel_core::ActionSurface::Now
            && dominant_action.and_then(|current| current.reference_id.as_ref())
                != Some(&item.id.to_string())
    }) {
        return Some(NowOverviewNudgeOutput {
            kind: item.kind.to_string(),
            title: item.title.clone(),
            summary: item.summary.clone(),
        });
    }

    if context.prep_window_active {
        return Some(NowOverviewNudgeOutput {
            kind: "prep_window".to_string(),
            title: "Prep window is active".to_string(),
            summary: "The current-day context says it is time to prepare for the next commitment."
                .to_string(),
        });
    }

    if context.commute_window_active {
        return Some(NowOverviewNudgeOutput {
            kind: "commute_window".to_string(),
            title: "Commute window is active".to_string(),
            summary: "Travel pressure is active and may change what is safe to start next."
                .to_string(),
        });
    }

    if context.meds_status == "pending" {
        return Some(NowOverviewNudgeOutput {
            kind: "meds".to_string(),
            title: "Medication is still pending".to_string(),
            summary: "The current context still marks medication follow-through as incomplete."
                .to_string(),
        });
    }

    None
}

pub(in crate::services::now) fn build_suggestions(
    schedule_empty_message: &Option<String>,
    next_event: Option<&NowEventOutput>,
    task_buckets: &NowTaskBuckets,
    action_items: &[ActionItem],
) -> Vec<NowOverviewSuggestionOutput> {
    let mut suggestions = Vec::new();

    if let Some(task) = task_buckets.next_commitment.as_ref() {
        suggestions.push(NowOverviewSuggestionOutput {
            id: task.id.clone(),
            kind: "commitment".to_string(),
            title: task.text.clone(),
            summary: task
                .project
                .as_ref()
                .map(|project| format!("Continue the next open commitment in {project}."))
                .unwrap_or_else(|| "Continue the next open commitment.".to_string()),
        });
    }

    if let Some(event) = next_event {
        suggestions.push(NowOverviewSuggestionOutput {
            id: format!("event:{}", event.start_ts),
            kind: "calendar_event".to_string(),
            title: event.title.clone(),
            summary: "Review the next calendar anchor before committing new work.".to_string(),
        });
    }

    if let Some(item) = action_items.first() {
        suggestions.push(NowOverviewSuggestionOutput {
            id: item.id.to_string(),
            kind: item.kind.to_string(),
            title: item.title.clone(),
            summary: item.summary.clone(),
        });
    }

    if suggestions.is_empty() {
        suggestions.push(NowOverviewSuggestionOutput {
            id: "overview_wait".to_string(),
            kind: "review".to_string(),
            title: "Review current-day state".to_string(),
            summary: schedule_empty_message.clone().unwrap_or_else(|| {
                "No dominant action is available yet; inspect current-day state before choosing."
                    .to_string()
            }),
        });
    }

    suggestions.truncate(3);
    suggestions
}

pub(in crate::services::now) fn build_today_timeline(
    now_ts: i64,
    next_event: Option<&NowEventOutput>,
    task_buckets: &NowTaskBuckets,
) -> Vec<NowOverviewTimelineEntryOutput> {
    let mut timeline = vec![NowOverviewTimelineEntryOutput {
        kind: "now".to_string(),
        title: "Current time".to_string(),
        timestamp: now_ts,
        detail: None,
    }];

    if let Some(event) = next_event {
        timeline.push(NowOverviewTimelineEntryOutput {
            kind: "calendar_event".to_string(),
            title: event.title.clone(),
            timestamp: event.start_ts,
            detail: event.location.clone(),
        });
    }

    if let Some(task) = task_buckets.next_commitment.as_ref() {
        if let Some(due_at) = task.due_at {
            timeline.push(NowOverviewTimelineEntryOutput {
                kind: "commitment_due".to_string(),
                title: "Next commitment due".to_string(),
                timestamp: due_at.unix_timestamp(),
                detail: Some(task.text.clone()),
            });
        }
    }

    timeline.truncate(3);
    timeline
}

pub(in crate::services::now) fn build_why_state(
    context: &CurrentContextV1,
    freshness: &NowFreshnessOutput,
    trust_readiness: &TrustReadinessOutput,
) -> Vec<NowOverviewWhyStateOutput> {
    let mut why_state = vec![
        NowOverviewWhyStateOutput {
            label: "Mode".to_string(),
            detail: label_for_mode(context.mode.as_str()).label,
        },
        NowOverviewWhyStateOutput {
            label: "Phase".to_string(),
            detail: label_for_phase(context.morning_state.as_str()).label,
        },
        NowOverviewWhyStateOutput {
            label: "Attention".to_string(),
            detail: label_for_attention(context.attention_state.as_str()).label,
        },
        NowOverviewWhyStateOutput {
            label: "Freshness".to_string(),
            detail: freshness.overall_status.clone(),
        },
        NowOverviewWhyStateOutput {
            label: "Trust".to_string(),
            detail: trust_readiness.headline.clone(),
        },
    ];

    if context.prep_window_active {
        why_state.push(NowOverviewWhyStateOutput {
            label: "Prep".to_string(),
            detail: "Prep window is active.".to_string(),
        });
    }

    if context.commute_window_active {
        why_state.push(NowOverviewWhyStateOutput {
            label: "Commute".to_string(),
            detail: "Commute window is active.".to_string(),
        });
    }

    why_state.truncate(6);
    why_state
}
