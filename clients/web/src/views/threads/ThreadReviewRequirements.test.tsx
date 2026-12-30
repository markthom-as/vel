import { render, screen, within } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import type { ThreadContinuationData } from '../../types';
import { ThreadReviewRequirements } from './ThreadReviewRequirements';

const continuation = (overrides: Partial<ThreadContinuationData> = {}): ThreadContinuationData => ({
  escalation_reason: 'This proposal remains in Threads for follow-through.',
  continuation_context: {},
  review_requirements: [],
  bounded_capability_state: 'proposal_review_gated',
  continuation_category: 'review_apply',
  open_target: 'thread_detail',
  ...overrides,
});

describe('ThreadReviewRequirements', () => {
  it('shows the exact reported remaining review gate in order without granting an action', () => {
    const first = 'Operator confirmation is required before the proposal can be applied.';
    const second = 'Schedule changes remain review-gated until the bounded proposal is explicitly applied.';
    render(<ThreadReviewRequirements continuation={continuation({review_requirements:[first, ' ', second, first]})}/>);
    const region = screen.getByRole('region', { name:'Reported review requirements' });
    expect(within(region).getByRole('heading',{name:'Review required'})).toBeInTheDocument();
    expect(within(region).getAllByRole('listitem').map(row=>row.textContent)).toEqual([first,second]);
    expect(within(region).queryByRole('button')).toBeNull();
  });
  it('uses a truthful fallback when needs-input is reported without a specific requirement', () => {
    render(<ThreadReviewRequirements continuation={continuation({continuation_category:'needs_input'})}/>);
    expect(screen.getByRole('heading',{name:'Needs your input'})).toBeInTheDocument();
    expect(screen.getByText(/no specific requirement was reported/i)).toBeInTheDocument();
    expect(screen.queryByRole('list')).toBeNull();
  });
  it('removes the prior thread requirements on change to an ordinary or unbound conversation', () => {
    const {rerender} = render(<ThreadReviewRequirements continuation={continuation({review_requirements:['Confirm owner']})}/>);
    expect(screen.getByText('Confirm owner')).toBeInTheDocument();
    rerender(<ThreadReviewRequirements continuation={continuation()}/>);
    expect(screen.queryByRole('region',{name:'Reported review requirements'})).toBeNull();
    rerender(<ThreadReviewRequirements continuation={null}/>);
    expect(screen.queryByText('Confirm owner')).toBeNull();
  });
});
