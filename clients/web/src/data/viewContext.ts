import type { ActionItemData, ActionPermissionModeData, AssistantEntryAttachmentData, AvailableActionData, ConversationData, InboxItemData, ProjectRecordData } from '../types';
import type { MainView } from './operatorSurfaces';

type Selected =
  | { type: 'conversation'; value: Pick<ConversationData, 'id' | 'updated_at'> }
  | { type: 'project'; value: Pick<ProjectRecordData, 'id' | 'updated_at'> }
  | { type: 'action_item'; value: Pick<ActionItemData, 'id' | 'permission_mode' | 'project_id'>; inbox?: Pick<InboxItemData, 'id' | 'available_actions'> };
type ViewFilter = 'all' | 'unread' | 'needs_review' | 'active' | 'archived' | 'queue' | 'archive';
type Unavailable = 'selection' | 'selection_revision' | 'subview' | 'filters' | 'available_actions' | 'permissions' | 'live_freshness';

const filters = new Set<ViewFilter>(['all', 'unread', 'needs_review', 'active', 'archived', 'queue', 'archive']);
const permissions = new Set<ActionPermissionModeData>(['auto_allowed', 'user_confirm', 'blocked', 'unavailable']);
const actions = new Set<AvailableActionData>(['acknowledge', 'resolve', 'dismiss', 'snooze', 'open_thread', 'open_project', 'sync_now', 'link_node']);
const subviews = new Set([
  'core_settings', 'pairing', 'trust', 'horizon', 'activity', 'recovery', 'calendar', 'tasks', 'messages',
  'calls', 'media', 'storage', 'notes', 'reminders', 'transcripts', 'git', 'home', 'user_activity',
  'models', 'sources', 'providers', 'accounts', 'projects', 'capabilities', 'appearance',
  'accessibility', 'documentation',
]);

type ObjectRef = {
  type: Selected['type']; id: string; revision: string | null;
  revision_kind: 'updated_at' | null; project_id: string | null;
};

export type ViewContextEnvelope = {
  schema: 'vel.view-context.v1';
  view: MainView;
  subview: string | null;
  selected: ObjectRef | null;
  filters: { mode: ViewFilter | null; search_active: boolean | null };
  actions: { available: AvailableActionData[] | null; permission_mode: ActionPermissionModeData | null };
  unavailable: Unavailable[];
  authority: false;
  execution: false;
};

function objectId(value: unknown): string | null {
  return typeof value === 'string' && /^[A-Za-z0-9_-]{1,128}$/.test(value) ? value : null;
}

function observedRevision(value: unknown): string | null {
  if (typeof value === 'number' && Number.isSafeInteger(value) && value > 0) return String(value);
  if (typeof value === 'string' && /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(?:\.\d+)?(?:Z|[+-]\d{2}:\d{2})$/.test(value)
      && Number.isFinite(Date.parse(value))) return value;
  return null;
}

/** Explicit client-view references only. Never copy titles, raw search terms,
 * selected content, evidence, credentials, cookie state or other hidden data.
 * Object timestamps are observed versions, not native execution revisions.
 */
export function buildViewContext(input: {
  view: MainView; subview?: string | null; selection?: Selected | null;
  filter?: ViewFilter; searchActive?: boolean;
}): ViewContextEnvelope {
  const unavailable: Unavailable[] = ['live_freshness'];
  const selection = input.selection;
  const id = objectId(selection?.value.id);
  let selected: ObjectRef | null = null;
  let available: AvailableActionData[] | null = null;
  let permission: ActionPermissionModeData | null = null;
  if (selection && id) {
    const revision = selection.type === 'action_item' ? null : observedRevision(selection.value.updated_at);
    selected = {
      type: selection.type, id, revision, revision_kind: revision ? 'updated_at' : null,
      project_id: selection.type === 'action_item' ? objectId(selection.value.project_id) : null,
    };
    if (!revision) unavailable.push('selection_revision');
    if (selection.type === 'action_item') {
      permission = permissions.has(selection.value.permission_mode) ? selection.value.permission_mode : null;
      // Only an actual matching typed inbox row can report actions. A permission
      // label alone is not an authorization and must not manufacture actions.
      if (selection.inbox?.id === id && Array.isArray(selection.inbox.available_actions)
          && selection.inbox.available_actions.every((action) => actions.has(action))) {
        available = [...new Set(selection.inbox.available_actions)];
      }
    }
  } else {
    unavailable.push('selection', 'selection_revision');
  }
  const subview = input.view === 'system' && input.subview && subviews.has(input.subview) ? input.subview : null;
  if (!subview) unavailable.push('subview');
  const mode = input.filter && filters.has(input.filter) ? input.filter : null;
  const searchActive = typeof input.searchActive === 'boolean' ? input.searchActive : null;
  if (!mode && searchActive === null) unavailable.push('filters');
  if (available === null) unavailable.push('available_actions');
  if (permission === null) unavailable.push('permissions');
  return {
    schema: 'vel.view-context.v1', view: input.view, subview, selected,
    filters: { mode, search_active: searchActive }, actions: { available, permission_mode: permission },
    unavailable, authority: false, execution: false,
  };
}

export const VIEW_CONTEXT_DRAFT_MARKER = 'View context (client-reported, not permission or live evidence):';

/** The existing assistant endpoint consumes text. Insert this as visible,
 * editable draft only after the person clicks; never automatically send. */
export function contextualDraft(text: string, context: ViewContextEnvelope): string {
  if (text.includes(VIEW_CONTEXT_DRAFT_MARKER)) return text;
  const question = text.trim() || 'What should I know about this view?';
  return question + '\n\n' + VIEW_CONTEXT_DRAFT_MARKER + '\n' + JSON.stringify(context);
}

/** Existing attachment DTO for a future explicitly reviewed structured consumer.
 * Metadata is not proof that the agent currently interprets attachments.
 */
export function viewContextAttachment(context: ViewContextEnvelope): AssistantEntryAttachmentData {
  return { kind: 'markdown', label: 'Current view context', mime_type: 'application/json', metadata: context };
}
