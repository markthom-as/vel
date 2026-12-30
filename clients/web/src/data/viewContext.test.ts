import { describe, expect, it } from 'vitest';
import { buildViewContext, contextualDraft, viewContextAttachment } from './viewContext';

describe('bounded view context', () => {
  it('emits only selected typed refs and observed version, never unrelated content or raw filters', () => {
    const record = { id: 'conv_fictional', updated_at: 1798620000, title: 'PRIVATE_TITLE', token: 'SECRET' };
    const input = {
      view: 'threads' as const, selection: { type: 'conversation' as const, value: record },
      filter: 'needs_review' as const, searchActive: true, rawSearch: 'PRIVATE_QUERY',
    };
    const context = buildViewContext(input);
    expect(context.selected).toEqual({ type: 'conversation', id: record.id, revision: '1798620000',
      revision_kind: 'updated_at', project_id: null });
    expect(context.filters).toEqual({ mode: 'needs_review', search_active: true });
    expect(context.unavailable).toContain('live_freshness');
    expect(JSON.stringify(viewContextAttachment(context))).not.toMatch(/PRIVATE|SECRET/);
    expect(context.authority).toBe(false);
  });

  it('reports explicit unavailable, and only same-object declared actions without granting permission', () => {
    const value = { id: 'act_42', permission_mode: 'user_confirm' as const, project_id: 'project_1' };
    const mismatched = buildViewContext({ view: 'now', selection: { type: 'action_item', value,
      inbox: { id: 'act_other', available_actions: ['resolve'] } } });
    expect(mismatched.actions.available).toBeNull();
    expect(mismatched.unavailable).toContain('selection_revision');
    const exact = buildViewContext({ view: 'now', selection: { type: 'action_item', value,
      inbox: { id: 'act_42', available_actions: ['acknowledge', 'acknowledge', 'resolve'] } } });
    expect(exact.actions).toEqual({ available: ['acknowledge', 'resolve'], permission_mode: 'user_confirm' });
    expect(exact.execution).toBe(false);
    const none = buildViewContext({ view: 'system', subview: 'private-path-or-key' });
    expect(none.subview).toBeNull();
    expect(none.selected).toBeNull();
    expect(none.unavailable).toContain('permissions');
    expect(none.unavailable).toContain('filters');
  });

  it('inserts a visible, nonduplicated draft; normal text is not automatically submitted', () => {
    const context = buildViewContext({ view: 'system', subview: 'projects' });
    const draft = contextualDraft('Explain this', context);
    expect(draft).toMatch(/^Explain this/);
    expect(draft).toContain('not permission or live evidence');
    expect(contextualDraft(draft, context)).toBe(draft);
  });
});
