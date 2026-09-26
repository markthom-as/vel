import type { ApiResponse, NowNudgeBarData, NowNudgeBarKindData } from '../types';

export interface ErrorNudgeFallbackOptions {
  id: string;
  title: string;
  summary: string;
  primaryThreadId?: string | null;
  actions?: NowNudgeBarData['actions'];
  urgent?: boolean;
  kind?: NowNudgeBarKindData;
}

export function buildErrorNudge(
  error: unknown,
  options: ErrorNudgeFallbackOptions,
): NowNudgeBarData {
  return {
    id: options.id,
    kind: options.kind ?? 'trust_warning',
    title: options.title,
    summary: errorMessage(error, options.summary),
    timestamp: Math.floor(Date.now() / 1000),
    urgent: options.urgent ?? true,
    primary_thread_id: options.primaryThreadId ?? null,
    actions: options.actions ?? [],
  };
}

export function apiErrorToNudge<T>(
  response: ApiResponse<T>,
  fallback: ErrorNudgeFallbackOptions,
): NowNudgeBarData | null {
  if (!response.ok) {
    return buildErrorNudge(response.error?.message, fallback);
  }
  return null;
}

export function raiseApiErrorNudge<T>(
  response: ApiResponse<T>,
  fallback: ErrorNudgeFallbackOptions,
  raise?: (nudge: NowNudgeBarData) => void,
): NowNudgeBarData | null {
  const nudge = apiErrorToNudge(response, fallback);
  if (nudge) {
    raise?.(nudge);
  }
  return nudge;
}

export function raiseThrownErrorNudge(
  error: unknown,
  fallback: ErrorNudgeFallbackOptions,
  raise?: (nudge: NowNudgeBarData) => void,
): NowNudgeBarData {
  const nudge = buildErrorNudge(error, fallback);
  raise?.(nudge);
  return nudge;
}

function errorMessage(error: unknown, fallback: string): string {
  if (typeof error === 'string' && error.trim()) {
    return error;
  }
  if (error instanceof Error && error.message.trim()) {
    return error.message;
  }
  return fallback;
}
