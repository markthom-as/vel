import '@testing-library/jest-dom/vitest';
import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { SystemDocumentField } from './SystemDocument';

describe('SystemDocumentField', () => {
  afterEach(() => {
    vi.restoreAllMocks();
  });

  it('renders autosave failures without creating an unhandled rejection', async () => {
    const onUnhandledRejection = vi.fn();
    window.addEventListener('unhandledrejection', onUnhandledRejection);
    const onCommit = vi.fn().mockRejectedValue(new Error('API 502: /api/integrations/todoist'));

    try {
      render(
        <SystemDocumentField
          label="Replace Todoist API token"
          value=""
          onCommit={onCommit}
        />,
      );

      fireEvent.change(screen.getByLabelText('Replace Todoist API token'), {
        target: { value: 'todoist-token' },
      });

      await waitFor(() => {
        expect(onCommit).toHaveBeenCalledWith('todoist-token');
      }, { timeout: 1500 });

      expect(
        await screen.findByText('Save failed: API 502: /api/integrations/todoist'),
      ).toBeInTheDocument();
      expect(onUnhandledRejection).not.toHaveBeenCalled();
    } finally {
      window.removeEventListener('unhandledrejection', onUnhandledRejection);
    }
  });
});
