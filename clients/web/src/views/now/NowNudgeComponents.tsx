import { cn } from '../../core/cn';
import { CalendarSyncIcon, ClockPlusIcon, EyeIcon, InboxIcon, SettingsIcon, SparkIcon, ThreadsIcon } from '../../core/Icons';
import type { IconProps } from '../../core/Icons/IconGlyphs';
import { nudgeOrbColorFamily, nudgeBadgeTone, nudgeIcon } from './nowNudgeHelpers';

/**
 * Floating lead marker: slightly inset gradient ring (shimmer + glow) and a soft glint on the glyph.
 * Styles: `index.css` — `.vel-nudge-orb-ring--*`, `.vel-nudge-orb-icon`.
 */
export function NudgeLeadOrb({
  kind,
  urgent,
  warmSurface,
  isPrimary,
  iconKind,
}: {
  kind: string;
  urgent: boolean;
  warmSurface: boolean;
  isPrimary: boolean;
  iconKind?: string;
}) {
  const resolvedKind = iconKind ?? kind;
  const family = warmSurface && nudgeOrbColorFamily(resolvedKind) === 'brand' ? 'warm' : nudgeOrbColorFamily(resolvedKind);
  const ringClass = `vel-nudge-orb-ring--${family}`;
  const iconClass = `vel-nudge-orb-icon--${family}`;

  return (
    <div
      className={cn(
        'relative size-[1.875rem] shrink-0',
        isPrimary ? 'scale-100' : 'scale-[0.98]',
      )}
    >
      <div
        className={cn(
          'pointer-events-none absolute inset-[2px] rounded-full p-[1.5px]',
          ringClass,
        )}
        aria-hidden
      >
        <div className="flex h-full w-full items-center justify-center rounded-full bg-zinc-950">
          <span
            className={cn(
              'vel-nudge-orb-icon flex items-center justify-center',
              iconClass,
              nudgeBadgeTone(resolvedKind, urgent),
            )}
          >
            {nudgeIcon(resolvedKind, urgent)}
          </span>
        </div>
      </div>
    </div>
  );
}

/** Icon-only nudge actions: thread-style actions use the open / external-link glyph. */
export function NudgeActionIcon({ kind, ...props }: IconProps & { kind: string }) {
  switch (kind) {
    case 'open_thread':
    case 'expand':
    case 'accept':
      return <ThreadsIcon {...props} />;
    case 'snooze':
      return <ClockPlusIcon {...props} />;
    case 'open_settings':
      return <SettingsIcon {...props} />;
    case 'open_inbox':
      return <InboxIcon {...props} />;
    default:
      if (kind.startsWith('reschedule_today')) {
        return <CalendarSyncIcon {...props} />;
      }
      if (kind.startsWith('jump_backlog')) {
        return <EyeIcon {...props} />;
      }
      if (kind.startsWith('open_settings')) {
        return <SettingsIcon {...props} />;
      }
      return <SparkIcon {...props} />;
  }
}
