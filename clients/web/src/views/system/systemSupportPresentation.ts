export function formatMaybeTimestamp(timestamp: number | null): string {
  if (!timestamp) {
    return 'Never';
  }
  try {
    return new Intl.DateTimeFormat('en-US', {
      month: 'short',
      day: 'numeric',
      hour: 'numeric',
      minute: '2-digit',
    }).format(new Date(timestamp * 1000));
  } catch {
    return String(timestamp);
  }
}
