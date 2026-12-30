import type { InboxItemData } from '../../types';
export type InboxQueueFilter = 'all' | 'new' | 'opened' | 'archived';
export type InboxFacets = { kind: string; project: string };

export function inboxProjectKey(item: InboxItemData): string { return item.project_id ?? '__unassigned__'; }
export function inboxQueueBucket(state: string): Exclude<InboxQueueFilter, 'all'> {
  const s = state.toLowerCase();
  if (s === 'active') return 'new';
  if (s === 'resolved' || s === 'dismissed') return 'archived';
  return 'opened';
}
export function formatInboxKind(kind: string): string { return kind.replaceAll('_', ' '); }
function inQueue(item: InboxItemData, queue: InboxQueueFilter) {
  return queue === 'all' || inboxQueueBucket(item.state) === queue;
}
export function compatibleProjectFilter(items: readonly InboxItemData[], kind: string, project: string): string {
  return project && items.some(item => (!kind || item.kind === kind) && inboxProjectKey(item) === project) ? project : '';
}
// Intentional bucket changes retain only compatible filters.
export function facetsForQueue(items: readonly InboxItemData[], queue: InboxQueueFilter, current: InboxFacets): InboxFacets {
  const candidates = items.filter(item => inQueue(item, queue));
  const kind = current.kind && candidates.some(item => item.kind === current.kind) ? current.kind : '';
  return { kind, project: compatibleProjectFilter(candidates, kind, current.project) };
}
export function filterInboxItems(items: readonly InboxItemData[], queue: InboxQueueFilter, facets: InboxFacets, query: string): InboxItemData[] {
  const keywords = query.trim().toLowerCase().split(/\s+/).filter(Boolean);
  return items.filter(item => {
    if (!inQueue(item, queue) || (facets.kind && item.kind !== facets.kind) ||
        (facets.project && inboxProjectKey(item) !== facets.project)) return false;
    if (!keywords.length) return true;
    // Search displayed fields of already-authorized local items, not hidden IDs or evidence.
    const searchable = [item.title, item.summary, item.project_label, formatInboxKind(item.kind)]
      .filter((value): value is string => typeof value === 'string').join(' ').toLowerCase();
    return keywords.every(word => searchable.includes(word));
  });
}
