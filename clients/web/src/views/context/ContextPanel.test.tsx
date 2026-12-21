import { fireEvent, render, screen, waitFor } from '@testing-library/react'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import * as api from '../../api/client'
import { clearQueryCache } from '../../data/query'
import { ContextPanel } from './ContextPanel'

vi.mock('../../api/client', () => ({
  apiGet: vi.fn(),
}))

describe('ContextPanel', () => {
  beforeEach(() => {
    clearQueryCache()
    vi.mocked(api.apiGet).mockImplementation(async (path: string) => {
      if (path === '/v1/explain/context') {
        return {
          ok: true,
          data: {
            computed_at: 1710000000,
            mode: 'focus',
            morning_state: 'engaged',
            context: {
              next_commitment_id: 'commit_1',
              meds_status: 'pending',
              prep_window_active: true,
              global_risk_level: 'medium',
            },
            source_summaries: {
              git_activity: {
                timestamp: 1710000000,
                summary: {
                  repo: 'vel',
                  branch: 'main',
                  operation: 'commit',
                },
              },
              health: {
                timestamp: 1710000015,
                summary: {
                  metric_type: 'resting_heart_rate',
                  value: 58,
                  unit: 'bpm',
                  source_app: 'Apple Health',
                },
              },
              note_document: {
                timestamp: 1710000030,
                summary: {
                  title: 'Today',
                  path: 'daily/today.md',
                },
              },
              assistant_message: {
                timestamp: 1710000060,
                summary: {
                  conversation_id: 'conv_context',
                  role: 'assistant',
                  source: 'chatgpt',
                },
              },
            },
            adaptive_policy_overrides: [
              {
                policy_key: 'commute_buffer',
                value_minutes: 30,
                source_suggestion_id: 'sug_commute',
                source_title: 'Increase commute buffer',
                source_accepted_at: 1710000100,
              },
            ],
            signals_used: ['sig_1'],
            signal_summaries: [
              {
                signal_id: 'sig_1',
                signal_type: 'git_activity',
                source: 'git',
                timestamp: 1710000000,
                summary: {
                  repo: 'vel',
                  branch: 'main',
                  operation: 'commit',
                },
              },
            ],
            commitments_used: ['commit_1'],
            risk_used: ['risk_1'],
            reasons: ['mode: focus', 'prep window active'],
          },
          meta: { request_id: 'req_ctx' },
        } as never
      }
      if (path === '/v1/explain/drift') {
        return {
          ok: true,
          data: {
            attention_state: 'on_task',
            drift_type: null,
            drift_severity: null,
            confidence: 0.82,
            reasons: ['Recent git activity indicates active work'],
            signals_used: ['sig_1'],
            signal_summaries: [],
            commitments_used: ['commit_1'],
          },
          meta: { request_id: 'req_drift' },
        } as never
      }
      throw new Error(`unexpected apiGet path: ${path}`)
    })
  })

  it('renders explain-backed context and drift details across State / Why / Debug modes', async () => {
    render(<ContextPanel />)

    await waitFor(() => {
      expect(screen.getByText('Current state')).toBeInTheDocument()
    })

    expect(screen.getByRole('button', { name: 'State' })).toHaveAttribute('aria-pressed', 'true')
    expect(screen.getByText('Focus')).toBeInTheDocument()
    expect(screen.getByText('engaged')).toBeInTheDocument()
    expect(screen.getByText('on_task')).toBeInTheDocument()
    expect(screen.getByText('commit_1')).toBeInTheDocument()
    expect(screen.getByText('pending')).toBeInTheDocument()

    fireEvent.click(screen.getByRole('button', { name: 'Why' }))

    await waitFor(() => {
      expect(screen.getByText('Why this context')).toBeInTheDocument()
    })

    expect(screen.getByRole('button', { name: 'Why' })).toHaveAttribute('aria-pressed', 'true')
    expect(screen.getByRole('button', { name: 'State' })).toHaveAttribute('aria-pressed', 'false')
    expect(screen.queryByText('Current state')).not.toBeInTheDocument()
    expect(screen.getByText('mode: focus')).toBeInTheDocument()
    expect(screen.getByText('Recent git activity indicates active work')).toBeInTheDocument()
    expect(screen.getByText('git_activity')).toBeInTheDocument()
    expect(screen.getAllByText(/repo: vel/i).length).toBeGreaterThan(0)
    expect(screen.getByText('Source summaries')).toBeInTheDocument()
    expect(screen.getByText('Adaptive policy overrides')).toBeInTheDocument()
    expect(screen.getByText(/Source:\s*Increase commute buffer/i)).toBeInTheDocument()
    expect(screen.getByText('Health')).toBeInTheDocument()
    expect(screen.getByText(/metric type: resting_heart_rate/i)).toBeInTheDocument()
    expect(screen.getByText('Recent note')).toBeInTheDocument()
    expect(screen.getByText(/path: daily\/today.md/i)).toBeInTheDocument()
    expect(screen.getByText('Recent transcript')).toBeInTheDocument()
    expect(screen.getByText(/conversation id: conv_context/i)).toBeInTheDocument()

    fireEvent.click(screen.getByRole('button', { name: 'Debug' }))

    await waitFor(() => {
      expect(screen.getByText('Debug payloads')).toBeInTheDocument()
    })

    expect(screen.getByRole('button', { name: 'Debug' })).toHaveAttribute('aria-pressed', 'true')
    expect(screen.getByRole('button', { name: 'Why' })).toHaveAttribute('aria-pressed', 'false')
    expect(screen.queryByText('Why this context')).not.toBeInTheDocument()
    expect(screen.getByText('Context JSON')).toBeInTheDocument()
    expect(screen.getByText('Signals used IDs')).toBeInTheDocument()
  })
})
