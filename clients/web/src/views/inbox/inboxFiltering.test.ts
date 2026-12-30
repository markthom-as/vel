import { describe, expect, it } from 'vitest';
import type { InboxItemData } from '../../types';
import { compatibleProjectFilter, facetsForQueue, filterInboxItems } from './inboxFiltering';

const item = (id: string, title: string, kind: string, state: string, project_id: string | null, project_label: string | null, summary: string): InboxItemData => ({
  id, message_id: 'hidden-' + id, title, kind, state, project_id, project_label, summary,
  surfaced_at: 1710000000, snoozed_until: null, confidence: null, conversation_id: null,
  available_actions: [], evidence: [{source_kind:'intervention', source_id:'private-evidence-token', label:'hidden', detail:null}],
});
const rows = [
  item('new-review','Approve launch copy','review_request','active','alpha','Alpha','Marketing'),
  item('opened-review','Review print proof','review_request','acknowledged','alpha','Alpha','Design feedback'),
  item('opened-reply','Ask for answer','follow_up','acknowledged','beta','Beta','Waiting for reply'),
  item('archive','Earlier item','review_request','resolved',null,null,'Closed'),
];
const all = {kind:'',project:''};
describe('inbox local filtering', () => {
  it('finds requests from displayed title, summary, kind and project, not private evidence', () => {
    expect(filterInboxItems(rows,'all',all,'  ALPHA review request  Design feedback ').map(r=>r.id)).toEqual(['opened-review']);
    expect(filterInboxItems(rows,'opened',{kind:'follow_up',project:'beta'},'answer REPLY').map(r=>r.id)).toEqual(['opened-reply']);
    expect(filterInboxItems(rows,'new',all,'alpha')).toEqual([rows[0]]);
    expect(filterInboxItems(rows,'all',all,'private-evidence-token')).toEqual([]);
    expect(filterInboxItems(rows,'all',all,'hidden-opened-review')).toEqual([]);
    expect(filterInboxItems(rows,'archived',{kind:'',project:'__unassigned__'},'')).toEqual([rows[3]]);
    expect(filterInboxItems(rows,'all',all,'  ')).toEqual(rows);
  });
  it('keeps compatible facets on a queue switch, clears an impossible kind or project', () => {
    expect(facetsForQueue(rows,'opened',{kind:'review_request',project:'alpha'})).toEqual({kind:'review_request',project:'alpha'});
    expect(facetsForQueue(rows,'new',{kind:'follow_up',project:'beta'})).toEqual(all);
    expect(facetsForQueue(rows,'archived',{kind:'review_request',project:'alpha'})).toEqual({kind:'review_request',project:''});
    expect(compatibleProjectFilter(rows,'follow_up','alpha')).toBe('');
    expect(compatibleProjectFilter(rows,'follow_up','beta')).toBe('beta');
  });
  it('a retained filter with no current matching row stays zero, not all', () => {
    expect(filterInboxItems(rows.slice(2),'all',{kind:'review_request',project:'alpha'},'')).toEqual([]);
    expect(filterInboxItems(rows,'all',all,'no such request')).toEqual([]);
  });
});
