import { describe, expect, it, vi } from 'vitest';
import type { ApiResponse } from '../types';
import { apiErrorToNudge, buildErrorNudge, raiseApiErrorNudge, raiseThrownErrorNudge } from './errorNudges';

describe('error nudges', () => {
  it('passes through backend-provided error nudges unchanged', () => {
    const response: ApiResponse<{ ok: true }> = {
      ok: false,
      error: {
        code: 'writeback_disabled',
        message: 'SAFE MODE blocked this upstream task change.',
        nudge: {
          id: 'writeback_disabled',
          kind: 'trust_warning',
          title: 'Enable writeback to change external tasks',
          summary: 'SAFE MODE blocked this upstream task change.',
          urgent: true,
          primary_thread_id: null,
          actions: [{ kind: 'open_settings', label: 'Open settings' }],
        },
      },
      meta: { request_id: 'req_1' },
    };

    expect(apiErrorToNudge(response, {
      id: 'fallback',
      title: 'Fallback',
      summary: 'Fallback summary',
    })).toEqual(response.error?.nudge);
  });

  it('builds a fallback error nudge when the API error has no nudge', () => {
    const response: ApiResponse<{ ok: true }> = {
      ok: false,
      error: {
        code: 'internal_error',
        message: 'Provider handshake failed.',
      },
      meta: { request_id: 'req_2' },
    };

    expect(apiErrorToNudge(response, {
      id: 'provider_handshake_failed',
      title: 'Provider handshake failed',
      summary: 'Vel could not complete the provider handshake.',
      actions: [{ kind: 'open_settings', label: 'Open system' }],
    })).toEqual(expect.objectContaining({
      id: 'provider_handshake_failed',
      kind: 'error',
      title: 'Provider handshake failed',
      summary: 'Provider handshake failed.',
      actions: [{ kind: 'open_settings', label: 'Open system' }],
      urgent: true,
    }));
  });

  it('raises thrown exceptions as shell error nudges', () => {
    vi.useFakeTimers();
    vi.setSystemTime(new Date('2026-03-30T09:00:00Z'));
    const raise = vi.fn();

    const nudge = raiseThrownErrorNudge(new Error('Retry failed'), {
      id: 'assistant_retry_failed',
      title: 'Assistant entry failed',
      summary: 'Vel could not retry this request.',
      primaryThreadId: 'conv_1',
    }, raise);

    expect(nudge).toEqual(expect.objectContaining({
      id: 'assistant_retry_failed',
      kind: 'error',
      title: 'Assistant entry failed',
      summary: 'Retry failed',
      primary_thread_id: 'conv_1',
      timestamp: 1774861200,
    }));
    expect(raise).toHaveBeenCalledWith(nudge);
    vi.useRealTimers();
  });

  it('builds direct error nudges from fallback summaries when the exception is empty', () => {
    const nudge = buildErrorNudge(null, {
      id: 'generic_error',
      title: 'Generic failure',
      summary: 'Something went wrong.',
    });

    expect(nudge).toEqual(expect.objectContaining({
      id: 'generic_error',
      title: 'Generic failure',
      summary: 'Something went wrong.',
      kind: 'error',
    }));
  });

  it('raises API-derived fallback nudges through the provided callback', () => {
    const raise = vi.fn();
    const response: ApiResponse<{ ok: true }> = {
      ok: false,
      error: {
        code: 'internal_error',
        message: 'OpenAI OAuth proxy launch failed.',
      },
      meta: { request_id: 'req_3' },
    };

    const nudge = raiseApiErrorNudge(response, {
      id: 'openai_proxy_launch_failed',
      title: 'OpenAI OAuth proxy launch failed',
      summary: 'Vel could not launch the OpenAI OAuth proxy.',
    }, raise);

    expect(raise).toHaveBeenCalledWith(nudge);
    expect(nudge).toEqual(expect.objectContaining({
      id: 'openai_proxy_launch_failed',
      summary: 'OpenAI OAuth proxy launch failed.',
    }));
  });
});
