import type { ThreadContinuationData } from '../../types';

// Display only the server-reported continuation gate. This is context, not
// an approval action, permission grant, or inference from message history.
export function ThreadReviewRequirements({ continuation }: { continuation?: ThreadContinuationData | null }) {
  if (!continuation) return null;
  const needsInput = continuation.continuation_category === 'needs_input';
  const requirements = [...new Set(continuation.review_requirements.map(value => value.trim()).filter(Boolean))];
  if (!needsInput && requirements.length === 0) return null;

  return (
    <section aria-label="Reported review requirements" aria-live="polite"
      className="rounded-lg border border-[var(--vel-color-border)] bg-[var(--vel-color-panel)]/40 px-3 py-3 text-sm">
      <h3 className="font-medium text-[var(--vel-color-accent-soft)]">
        {needsInput ? 'Needs your input' : 'Review required'}
      </h3>
      {requirements.length > 0 ? (
        <ul className="mt-2 list-disc space-y-1 pl-5 text-[var(--vel-color-text)]">
          {requirements.map(requirement => <li key={requirement}>{requirement}</li>)}
        </ul>
      ) : (
        <p className="mt-1 text-[var(--vel-color-muted)]">This thread is waiting for input; no specific requirement was reported.</p>
      )}
    </section>
  );
}
