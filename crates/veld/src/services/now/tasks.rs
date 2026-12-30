use super::*;

pub(in crate::services::now) struct NowTaskBuckets {
    pub(in crate::services::now) next_commitment: Option<NowTaskOutput>,
    pub(in crate::services::now) in_play: Vec<NowTaskOutput>,
    pub(in crate::services::now) pullable: Vec<NowTaskOutput>,
}

pub(in crate::services::now) fn build_task_lane(
    context: &CurrentContextV1,
    task_buckets: &NowTaskBuckets,
    all_open_tasks: &[NowTaskOutput],
    timezone: &crate::services::timezone::ResolvedTimeZone,
    now: OffsetDateTime,
    current_day: &crate::services::timezone::CurrentDayWindow,
    completed_commitments: Vec<Commitment>,
) -> NowTaskLaneOutput {
    let mut open_by_id = HashMap::new();
    let default_active = Vec::new();
    let (default_inbox, default_next_up): (Vec<_>, Vec<_>) = task_buckets
        .next_commitment
        .iter()
        .cloned()
        .chain(task_buckets.in_play.iter().cloned())
        .partition(is_server_inbox_task);
    let (default_inbox_pullable, default_if_time_allows): (Vec<_>, Vec<_>) = task_buckets
        .pullable
        .clone()
        .into_iter()
        .partition(is_server_inbox_task);
    let default_inbox = default_inbox
        .into_iter()
        .chain(default_inbox_pullable)
        .collect::<Vec<_>>();

    for task in default_active
        .iter()
        .chain(default_next_up.iter())
        .chain(default_inbox.iter())
        .chain(default_if_time_allows.iter())
    {
        open_by_id.insert(task.id.clone(), task.clone());
    }
    for task in all_open_tasks {
        open_by_id
            .entry(task.id.clone())
            .or_insert_with(|| task.clone());
    }

    let completed_by_id = completed_commitments
        .iter()
        .map(|commitment| (commitment.id.as_ref().to_string(), now_task(commitment)))
        .collect::<HashMap<_, _>>();

    let mut consumed = HashSet::new();
    let mut assign_items = |ids: &[String], lane: &str, source: &HashMap<String, NowTaskOutput>| {
        let mut items = Vec::new();
        for (index, id) in ids.iter().enumerate() {
            if let Some(task) = source.get(id) {
                consumed.insert(id.clone());
                items.push(task_output_to_lane_item(
                    task,
                    lane,
                    Some(index as u32),
                    timezone,
                    now,
                    current_day,
                ));
            }
        }
        items
    };

    let mut active_items = assign_items(
        &context.task_lanes.active_commitment_ids,
        "active",
        &open_by_id,
    );
    let mut next_up = assign_items(
        &context.task_lanes.next_up_commitment_ids,
        "next_up",
        &open_by_id,
    );
    let mut inbox = Vec::new();
    let mut if_time_allows = assign_items(
        &context.task_lanes.if_time_allows_commitment_ids,
        "if_time_allows",
        &open_by_id,
    );
    let mut completed = Vec::new();

    for task in default_active {
        if consumed.insert(task.id.clone()) {
            active_items.push(task_output_to_lane_item(
                &task,
                "active",
                None,
                timezone,
                now,
                current_day,
            ));
        }
    }
    for task in default_next_up {
        if consumed.insert(task.id.clone()) {
            next_up.push(task_output_to_lane_item(
                &task,
                "next_up",
                None,
                timezone,
                now,
                current_day,
            ));
        }
    }
    for task in default_inbox {
        if consumed.insert(task.id.clone()) {
            inbox.push(task_output_to_lane_item(
                &task,
                "inbox",
                None,
                timezone,
                now,
                current_day,
            ));
        }
    }
    for task in default_if_time_allows {
        if consumed.insert(task.id.clone()) {
            if_time_allows.push(task_output_to_lane_item(
                &task,
                "if_time_allows",
                None,
                timezone,
                now,
                current_day,
            ));
        }
    }
    for commitment in completed_commitments {
        let id = commitment.id.as_ref().to_string();
        if consumed.insert(id.clone()) {
            completed.push(task_output_to_lane_item(
                &now_task(&commitment),
                "completed",
                Some(completed.len() as u32),
                timezone,
                now,
                current_day,
            ));
        } else if let Some(task) = completed_by_id.get(&id) {
            completed.push(task_output_to_lane_item(
                task,
                "completed",
                Some(completed.len() as u32),
                timezone,
                now,
                current_day,
            ));
        }
    }

    let active = active_items.first().cloned();
    let mut pending = next_up.clone();
    pending.extend(inbox.clone());
    pending.extend(if_time_allows.clone());

    NowTaskLaneOutput {
        active,
        pending,
        active_items,
        next_up,
        inbox,
        if_time_allows,
        completed: completed.clone(),
        recent_completed: completed,
        overflow_count: 0,
    }
}

pub(in crate::services::now) fn build_next_up_items(
    upcoming_events: &[NowEventOutput],
    task_lane: Option<&NowTaskLaneOutput>,
    timezone: &crate::services::timezone::ResolvedTimeZone,
    now_ts: i64,
) -> Vec<NowNextUpItemOutput> {
    let active_event_id = upcoming_events
        .iter()
        .find(|event| {
            let end_ts = event.end_ts.unwrap_or(event.start_ts);
            event.start_ts <= now_ts && end_ts >= now_ts
        })
        .map(now_event_item_id);
    let mut items = upcoming_events
        .iter()
        .filter(|event| Some(now_event_item_id(event)) != active_event_id)
        .map(|event| NowNextUpItemOutput {
            kind: "event".to_string(),
            id: now_event_item_id(event),
            title: event.title.clone(),
            meta: Some(format_event_window_label(event, timezone)),
            detail: Some(
                event
                    .location
                    .clone()
                    .unwrap_or_else(|| "Calendar event".to_string()),
            ),
            task: None,
        })
        .collect::<Vec<_>>();
    items.extend(
        task_lane
            .into_iter()
            .flat_map(|lane| lane.next_up.iter().cloned())
            .map(|task| NowNextUpItemOutput {
                kind: "task".to_string(),
                id: task.id.clone(),
                title: task.title.clone(),
                meta: None,
                detail: None,
                task: Some(task),
            }),
    );
    items
}

pub(in crate::services::now) fn build_progress(
    task_lane: Option<&NowTaskLaneOutput>,
) -> NowProgressOutput {
    let Some(task_lane) = task_lane else {
        return NowProgressOutput {
            base_count: 1,
            completed_count: 0,
            backlog_count: 0,
            completed_ratio: 0.0,
            backlog_ratio: 0.0,
        };
    };
    let completed_count = task_lane.completed.len() as u32;
    let active_count = task_lane.active_items.len() as u32;
    let next_up_count = task_lane.next_up.len() as u32;
    let backlog_count = task_lane.if_time_allows.len() as u32;
    let base_count = (active_count + next_up_count + completed_count).max(1);
    NowProgressOutput {
        base_count,
        completed_count,
        backlog_count,
        completed_ratio: completed_count as f64 / base_count as f64,
        backlog_ratio: if backlog_count > 0 {
            backlog_count as f64 / base_count as f64
        } else {
            0.0
        },
    }
}

pub(in crate::services::now) fn is_server_inbox_task(task: &NowTaskOutput) -> bool {
    task.source_type.eq_ignore_ascii_case("todoist") && task.is_inbox_project
}

// Explicit day window and source inputs avoid hiding cross-source attribution.
#[allow(clippy::too_many_arguments)]
pub(in crate::services::now) async fn build_completed_today_tasks(
    storage: &Storage,
    _timezone: &crate::services::timezone::ResolvedTimeZone,
    current_day: &crate::services::timezone::CurrentDayWindow,
    now: OffsetDateTime,
    open_commitments: &[Commitment],
    done_commitments: &[Commitment],
    cancelled_commitments: &[Commitment],
    pending_writebacks: &[WritebackOperationRecord],
) -> Result<Vec<Commitment>, AppError> {
    let completed_start_ts = current_day.start_ts - (24 * 60 * 60);
    let provider_completed =
        crate::services::integrations_todoist::list_completed_todoist_tasks_for_window(
            storage,
            completed_start_ts,
            current_day.end_ts,
        )
        .await?;

    Ok(merge_completed_today_commitments(
        open_commitments,
        done_commitments,
        cancelled_commitments,
        &provider_completed,
        pending_writebacks,
        completed_start_ts,
        current_day,
        now,
    ))
}

// Explicit source buckets preserve merge semantics and timestamps.
#[allow(clippy::too_many_arguments)]
pub(in crate::services::now) fn merge_completed_today_commitments(
    open_commitments: &[Commitment],
    done_commitments: &[Commitment],
    cancelled_commitments: &[Commitment],
    provider_completed: &[crate::services::integrations_todoist::TodoistCompletedTaskSnapshot],
    pending_writebacks: &[WritebackOperationRecord],
    completed_start_ts: i64,
    current_day: &crate::services::timezone::CurrentDayWindow,
    now: OffsetDateTime,
) -> Vec<Commitment> {
    let mut by_local_id = HashMap::new();
    let mut by_source_id = HashMap::new();

    for commitment in open_commitments
        .iter()
        .chain(done_commitments.iter())
        .chain(cancelled_commitments.iter())
    {
        by_local_id.insert(commitment.id.as_ref().to_string(), commitment.clone());
        if let Some(source_id) = commitment.source_id.as_ref() {
            by_source_id.insert(source_id.clone(), commitment.clone());
        }
    }

    let mut merged = Vec::new();
    let mut seen = HashSet::new();

    for commitment in done_commitments.iter().cloned() {
        if resolved_within_completed_window(&commitment, completed_start_ts, current_day.end_ts)
            && seen.insert(commitment.id.as_ref().to_string())
        {
            merged.push(commitment);
        }
    }

    for item in provider_completed {
        let source_id = format!("todoist_{}", item.id);
        let Some(base) = by_source_id.get(&source_id) else {
            continue;
        };
        let resolved_at = item
            .completed_at
            .as_deref()
            .and_then(parse_rfc3339_timestamp)
            .or_else(|| item.updated_at.as_deref().and_then(parse_rfc3339_timestamp))
            .unwrap_or(now);
        if resolved_at.unix_timestamp() < completed_start_ts
            || resolved_at.unix_timestamp() >= current_day.end_ts
        {
            continue;
        }
        let mut synthetic = base.clone();
        synthetic.text = item.content.clone();
        synthetic.status = CommitmentStatus::Done;
        synthetic.due_at = item
            .due
            .as_ref()
            .and_then(|due| due.datetime.as_deref().or(due.date.as_deref()))
            .and_then(parse_iso_timestamp);
        synthetic.resolved_at = Some(resolved_at);
        if let Some(deadline) = item.deadline.as_ref() {
            let deadline_at = deadline
                .datetime
                .as_deref()
                .or(deadline.date.as_deref())
                .map(str::to_string);
            if let Some(deadline_at) = deadline_at {
                synthetic.metadata_json["deadline_at"] = JsonValue::String(deadline_at);
            }
        }
        synthetic.metadata_json["labels"] = JsonValue::Array(
            item.labels
                .iter()
                .cloned()
                .map(JsonValue::String)
                .collect::<Vec<_>>(),
        );
        if seen.insert(synthetic.id.as_ref().to_string()) {
            merged.push(synthetic);
        }
    }

    for writeback in pending_writebacks {
        if writeback.kind != WritebackOperationKind::TodoistCompleteTask {
            continue;
        }
        if !matches!(
            writeback.status,
            WritebackStatus::Queued | WritebackStatus::InProgress | WritebackStatus::Conflicted
        ) {
            continue;
        }

        let local_id = writeback
            .requested_payload
            .get("commitment_id")
            .and_then(JsonValue::as_str)
            .map(str::to_string)
            .or_else(|| {
                writeback
                    .target
                    .external_id
                    .as_ref()
                    .and_then(|external_id| by_source_id.get(&format!("todoist_{external_id}")))
                    .map(|commitment| commitment.id.as_ref().to_string())
            });
        let Some(local_id) = local_id else {
            continue;
        };
        let Some(base) = by_local_id.get(&local_id) else {
            continue;
        };

        let mut synthetic = base.clone();
        synthetic.status = CommitmentStatus::Done;
        synthetic.resolved_at = Some(writeback.requested_at);
        if resolved_within_completed_window(&synthetic, completed_start_ts, current_day.end_ts)
            && seen.insert(synthetic.id.as_ref().to_string())
        {
            merged.push(synthetic);
        }
    }

    merged.sort_by(|left, right| {
        right
            .resolved_at
            .cmp(&left.resolved_at)
            .then_with(|| right.created_at.cmp(&left.created_at))
            .then_with(|| left.id.as_ref().cmp(right.id.as_ref()))
    });
    merged
}

fn resolved_within_completed_window(commitment: &Commitment, start_ts: i64, end_ts: i64) -> bool {
    commitment
        .resolved_at
        .map(|value| {
            let ts = value.unix_timestamp();
            ts >= start_ts && ts < end_ts
        })
        .unwrap_or(false)
}

pub(in crate::services::now) fn parse_rfc3339_timestamp(value: &str) -> Option<OffsetDateTime> {
    OffsetDateTime::parse(value, &time::format_description::well_known::Rfc3339).ok()
}

pub(in crate::services::now) fn parse_iso_timestamp(value: &str) -> Option<OffsetDateTime> {
    let trimmed = value.trim();
    parse_rfc3339_timestamp(trimmed)
        .or_else(|| {
            let normalized = if trimmed.ends_with('Z') {
                trimmed.to_string()
            } else {
                format!("{trimmed}Z")
            };
            parse_rfc3339_timestamp(&normalized)
        })
        .or_else(|| {
            (trimmed.len() == 10)
                .then(|| format!("{trimmed}T00:00:00Z"))
                .and_then(|normalized| parse_rfc3339_timestamp(&normalized))
        })
}

pub(in crate::services::now) fn task_output_to_lane_item(
    task: &NowTaskOutput,
    lane: &str,
    sort_order: Option<u32>,
    timezone: &crate::services::timezone::ResolvedTimeZone,
    now: OffsetDateTime,
    current_day: &crate::services::timezone::CurrentDayWindow,
) -> NowTaskLaneItemOutput {
    let (due_label, is_overdue) = due_label_for_lane_item(
        task.due_at,
        task.due_date.as_deref(),
        lane,
        timezone,
        now,
        current_day,
    );
    let (deadline_label, deadline_passed) =
        deadline_label_for_lane_item(task.deadline, timezone, now);
    NowTaskLaneItemOutput {
        id: task.id.clone(),
        task_kind: "commitment".to_string(),
        text: task.text.clone(),
        title: task.title.clone(),
        description: task.description.clone(),
        tags: task.tags.clone(),
        state: if lane == "completed" {
            "done".to_string()
        } else {
            lane.to_string()
        },
        lane: Some(lane.to_string()),
        sort_order,
        project: task.project.clone(),
        primary_thread_id: None,
        due_at: task.due_at,
        deadline: task.deadline,
        due_label,
        is_overdue,
        deadline_label,
        deadline_passed,
    }
}

pub(in crate::services::now) fn now_event_item_id(event: &NowEventOutput) -> String {
    format!("{}-{}", event.title, event.start_ts)
}

pub(in crate::services::now) fn format_event_window_label(
    event: &NowEventOutput,
    timezone: &crate::services::timezone::ResolvedTimeZone,
) -> String {
    let start = format_local_time_label(timezone, event.start_ts);
    let Some(end_ts) = event.end_ts else {
        return start;
    };
    format!("{start}–{}", format_local_time_label(timezone, end_ts))
}

pub(in crate::services::now) fn format_local_time_label(
    timezone: &crate::services::timezone::ResolvedTimeZone,
    unix_ts: i64,
) -> String {
    crate::services::timezone::local_time_label(timezone, unix_ts)
}

pub(in crate::services::now) fn due_label_for_lane_item(
    due_at: Option<OffsetDateTime>,
    due_date: Option<&str>,
    lane: &str,
    timezone: &crate::services::timezone::ResolvedTimeZone,
    now: OffsetDateTime,
    current_day: &crate::services::timezone::CurrentDayWindow,
) -> (Option<String>, bool) {
    let Some(due_at) = due_at else {
        return (
            match lane {
                "active" => Some("Committed".to_string()),
                "completed" => Some("Done".to_string()),
                _ => None,
            },
            false,
        );
    };

    if lane == "completed" {
        return (Some("Done".to_string()), false);
    }

    let due_session_date = due_date
        .map(str::trim)
        .filter(|value| value.len() == 10)
        .map(ToOwned::to_owned)
        .or_else(|| crate::services::timezone::current_day_date_string(timezone, due_at).ok());

    if due_date.is_some() {
        if due_session_date.as_deref() == Some(current_day.session_date.as_str()) {
            return (Some("Today".to_string()), false);
        }
        if due_session_date
            .as_deref()
            .is_some_and(|value| value < current_day.session_date.as_str())
        {
            return (Some("Overdue".to_string()), true);
        }
    } else if due_at.unix_timestamp() < now.unix_timestamp() {
        return (Some("Overdue".to_string()), true);
    }

    if due_session_date.as_deref() == Some(current_day.session_date.as_str()) {
        return (Some("Today".to_string()), false);
    }

    if matches!(lane, "if_time_allows" | "inbox" | "completed") {
        return (
            Some(format_local_calendar_label(timezone, due_at, "Due")),
            false,
        );
    }

    (None, false)
}

pub(in crate::services::now) fn deadline_label_for_lane_item(
    deadline: Option<OffsetDateTime>,
    timezone: &crate::services::timezone::ResolvedTimeZone,
    now: OffsetDateTime,
) -> (Option<String>, bool) {
    let Some(deadline) = deadline else {
        return (None, false);
    };
    (
        Some(format_local_calendar_label(timezone, deadline, "Deadline")),
        deadline.unix_timestamp() < now.unix_timestamp(),
    )
}

pub(in crate::services::now) fn format_local_calendar_label(
    timezone: &crate::services::timezone::ResolvedTimeZone,
    value: OffsetDateTime,
    prefix: &str,
) -> String {
    crate::services::timezone::local_calendar_label(timezone, value, prefix)
}

pub(in crate::services::now) fn sort_commitments(
    mut commitments: Vec<Commitment>,
    timezone: &crate::services::timezone::ResolvedTimeZone,
    now: OffsetDateTime,
) -> Vec<Commitment> {
    commitments.sort_by(|left, right| compare_commitments_in_timezone(left, right, timezone, now));
    commitments
}

pub(in crate::services::now) fn split_now_tasks(
    context: &CurrentContextV1,
    commitments: Vec<Commitment>,
    timezone: &crate::services::timezone::ResolvedTimeZone,
    now: OffsetDateTime,
    current_day: &crate::services::timezone::CurrentDayWindow,
) -> NowTaskBuckets {
    let mut in_play_commitments = Vec::new();
    let mut pullable_tasks = Vec::new();

    for commitment in commitments {
        if commitment_is_in_play(context, &commitment, timezone, now, current_day) {
            in_play_commitments.push(commitment);
        } else {
            pullable_tasks.push(commitment);
        }
    }

    let next_commitment = in_play_commitments.first().map(now_task);
    let in_play = in_play_commitments
        .into_iter()
        .skip(1)
        .map(|commitment| now_task(&commitment))
        .collect::<Vec<_>>();
    let pullable = pullable_tasks
        .into_iter()
        .map(|commitment| now_task(&commitment))
        .collect::<Vec<_>>();

    NowTaskBuckets {
        next_commitment,
        in_play,
        pullable,
    }
}

#[cfg(test)]
pub(in crate::services::now) fn compare_commitments(
    left: &Commitment,
    right: &Commitment,
    now: OffsetDateTime,
) -> std::cmp::Ordering {
    compare_commitments_in_timezone(
        left,
        right,
        &crate::services::timezone::ResolvedTimeZone::utc(),
        now,
    )
}

pub(in crate::services::now) fn compare_commitments_in_timezone(
    left: &Commitment,
    right: &Commitment,
    timezone: &crate::services::timezone::ResolvedTimeZone,
    now: OffsetDateTime,
) -> std::cmp::Ordering {
    let current_day = crate::services::timezone::current_day_window(timezone, now)
        .expect("current day window should resolve for known timezone");
    let left_priority = commitment_priority_key(left, timezone, now, &current_day);
    let right_priority = commitment_priority_key(right, timezone, now, &current_day);
    left_priority
        .cmp(&right_priority)
        .then_with(|| {
            left.due_at
                .map(|value| value.unix_timestamp())
                .unwrap_or(i64::MAX)
                .cmp(
                    &right
                        .due_at
                        .map(|value| value.unix_timestamp())
                        .unwrap_or(i64::MAX),
                )
        })
        .then_with(|| todoist_priority(right).cmp(&todoist_priority(left)))
        .then_with(|| todoist_updated_at(right).cmp(&todoist_updated_at(left)))
        .then_with(|| right.created_at.cmp(&left.created_at))
}

pub(in crate::services::now) fn commitment_is_in_play(
    context: &CurrentContextV1,
    commitment: &Commitment,
    timezone: &crate::services::timezone::ResolvedTimeZone,
    now: OffsetDateTime,
    current_day: &crate::services::timezone::CurrentDayWindow,
) -> bool {
    let matches_due_context =
        commitment_matches_next_up_due_context(commitment, timezone, now, current_day);
    if context
        .next_commitment_id
        .as_deref()
        .is_some_and(|id| id == commitment.id.as_ref())
    {
        return matches_due_context;
    }
    if context
        .commitments_used
        .iter()
        .any(|id| id == commitment.id.as_ref())
    {
        return matches_due_context;
    }

    matches_due_context
}

pub(in crate::services::now) fn commitment_matches_next_up_due_context(
    commitment: &Commitment,
    timezone: &crate::services::timezone::ResolvedTimeZone,
    now: OffsetDateTime,
    current_day: &crate::services::timezone::CurrentDayWindow,
) -> bool {
    let due_ts = commitment.due_at.map(|value| value.unix_timestamp());
    let due_session_date = commitment_due_session_date(commitment, timezone);
    due_session_date
        .as_deref()
        .is_some_and(|value| value < current_day.session_date.as_str())
        || (commitment_due_date(commitment).is_none()
            && due_ts.is_some_and(|value| value < now.unix_timestamp()))
        || due_session_date.as_deref() == Some(current_day.session_date.as_str())
}

pub(in crate::services::now) fn commitment_priority_key(
    commitment: &Commitment,
    timezone: &crate::services::timezone::ResolvedTimeZone,
    now: OffsetDateTime,
    current_day: &crate::services::timezone::CurrentDayWindow,
) -> (u8, i64) {
    let due_ts = commitment.due_at.map(|value| value.unix_timestamp());
    let due_session_date = commitment_due_session_date(commitment, timezone);
    let has_due_time = commitment
        .metadata_json
        .get("has_due_time")
        .and_then(|value| value.as_bool())
        .unwrap_or(false);
    let priority_bucket = if commitment.commitment_kind.as_deref() == Some("medication")
        && due_session_date.as_deref() == Some(current_day.session_date.as_str())
    {
        0
    } else if due_session_date
        .as_deref()
        .is_some_and(|value| value < current_day.session_date.as_str())
        || (commitment_due_date(commitment).is_none()
            && due_ts.is_some_and(|value| value < now.unix_timestamp()))
    {
        1
    } else if due_ts.is_some_and(|value| {
        has_due_time && value >= current_day.start_ts && value < current_day.end_ts
    }) {
        2
    } else if due_session_date.as_deref() == Some(current_day.session_date.as_str()) {
        3
    } else if todoist_priority(commitment) >= 3 || was_recently_updated(commitment, now) {
        4
    } else {
        5
    };
    (priority_bucket, due_ts.unwrap_or(i64::MAX))
}

pub(in crate::services::now) fn todoist_priority(commitment: &Commitment) -> i64 {
    commitment
        .metadata_json
        .get("priority")
        .and_then(|value| value.as_i64())
        .unwrap_or(1)
}

fn commitment_due_date(commitment: &Commitment) -> Option<String> {
    commitment
        .metadata_json
        .get("due")
        .and_then(|value| {
            let has_datetime = value
                .get("datetime")
                .and_then(JsonValue::as_str)
                .is_some_and(|datetime| !datetime.trim().is_empty());
            if has_datetime {
                None
            } else {
                value.get("date").and_then(JsonValue::as_str)
            }
        })
        .map(str::trim)
        .filter(|value| value.len() == 10)
        .map(ToOwned::to_owned)
}

fn commitment_due_session_date(
    commitment: &Commitment,
    timezone: &crate::services::timezone::ResolvedTimeZone,
) -> Option<String> {
    commitment_due_date(commitment).or_else(|| {
        commitment.due_at.and_then(|value| {
            crate::services::timezone::current_day_date_string(timezone, value).ok()
        })
    })
}

fn priority_tag(commitment: &Commitment) -> Option<String> {
    let priority = commitment
        .metadata_json
        .get("priority")
        .and_then(|value| value.as_i64())?;
    match priority {
        4 => Some("P1".to_string()),
        3 => Some("P2".to_string()),
        2 => Some("P3".to_string()),
        1 => Some("P4".to_string()),
        _ => None,
    }
}

fn looks_like_priority_tag(value: &str) -> bool {
    matches!(
        value.trim().to_ascii_uppercase().as_str(),
        "P1" | "P2" | "P3" | "P4"
    )
}

pub(in crate::services::now) fn todoist_updated_at(commitment: &Commitment) -> i64 {
    commitment
        .metadata_json
        .get("updated_at")
        .and_then(|value| value.as_i64())
        .unwrap_or(i64::MIN)
}

pub(in crate::services::now) fn was_recently_updated(
    commitment: &Commitment,
    now: OffsetDateTime,
) -> bool {
    todoist_updated_at(commitment) >= now.unix_timestamp() - (24 * 60 * 60)
}

pub(in crate::services::now) fn now_task(commitment: &Commitment) -> NowTaskOutput {
    let description = commitment
        .metadata_json
        .get("description")
        .and_then(|value| value.as_str())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned);
    let mut tags = priority_tag(commitment).into_iter().collect::<Vec<_>>();
    tags.extend(
        commitment
            .metadata_json
            .get("labels")
            .and_then(|value| value.as_array())
            .map(|values| {
                values
                    .iter()
                    .filter_map(|value| value.as_str())
                    .map(str::trim)
                    .filter(|value| !value.is_empty())
                    .filter(|value| !looks_like_priority_tag(value))
                    .map(ToOwned::to_owned)
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default(),
    );
    let tags = tags
        .into_iter()
        .fold(Vec::<String>::new(), |mut unique, tag| {
            if !unique
                .iter()
                .any(|existing| existing.eq_ignore_ascii_case(&tag))
            {
                unique.push(tag);
            }
            unique
        });
    let deadline = commitment
        .metadata_json
        .get("deadline_at")
        .and_then(|value| value.as_str())
        .and_then(|value| {
            OffsetDateTime::parse(value, &time::format_description::well_known::Rfc3339).ok()
        })
        .or_else(|| {
            commitment
                .metadata_json
                .get("deadline")
                .and_then(|value| value.get("date"))
                .and_then(|value| value.as_str())
                .and_then(|value| {
                    OffsetDateTime::parse(
                        &format!("{value}T00:00:00Z"),
                        &time::format_description::well_known::Rfc3339,
                    )
                    .ok()
                })
        });
    let is_inbox_project = commitment
        .metadata_json
        .get("is_inbox_project")
        .and_then(JsonValue::as_bool)
        .unwrap_or(false)
        || commitment
            .project
            .as_deref()
            .map(|value| value.trim().eq_ignore_ascii_case("inbox"))
            .unwrap_or(false);
    NowTaskOutput {
        id: commitment.id.as_ref().to_string(),
        text: commitment.text.clone(),
        title: commitment.text.clone(),
        description,
        tags,
        source_type: commitment.source_type.clone(),
        due_at: commitment.due_at,
        due_date: commitment_due_date(commitment),
        deadline,
        project: normalized_now_task_project(commitment),
        is_inbox_project,
        commitment_kind: commitment.commitment_kind.clone(),
    }
}

pub(in crate::services::now) fn normalized_now_task_project(
    commitment: &Commitment,
) -> Option<String> {
    let is_todoist = commitment.source_type.eq_ignore_ascii_case("todoist");
    let is_inbox_project = commitment
        .metadata_json
        .get("is_inbox_project")
        .and_then(JsonValue::as_bool)
        .unwrap_or(false);
    let literal_inbox = commitment
        .project
        .as_deref()
        .map(|value| value.trim().eq_ignore_ascii_case("inbox"))
        .unwrap_or(false);
    if is_todoist && (is_inbox_project || literal_inbox) {
        None
    } else {
        commitment.project.clone()
    }
}
