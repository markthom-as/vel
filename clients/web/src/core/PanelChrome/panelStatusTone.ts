import { panelStatusToneForComponent, panelStatusToneForSync, type PanelStatusTone } from '../Theme/semanticAppearance';

export function syncStatusTone(status: string | null): PanelStatusTone {
  return panelStatusToneForSync(status);
}

export function componentHealthTone(status: string): PanelStatusTone {
  return panelStatusToneForComponent(status);
}
