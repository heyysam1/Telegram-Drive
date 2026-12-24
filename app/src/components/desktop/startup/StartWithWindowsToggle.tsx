import { useEffect, useState } from 'react';
import { Power } from 'lucide-react';
import { toast } from 'sonner';
import { useTranslation } from 'react-i18next';
import { invoke } from '@tauri-apps/api/core';
import { platform } from '@tauri-apps/plugin-os';
import { SettingsRow, SettingsToggle } from '../dashboard/settings/SettingsControls';

interface StartupStatus {
  supported: boolean;
  enabled: boolean;
}

/**
 * "Start with Windows" row for Desktop Behavior, beside
 * "Keep running after the window closes". The registry entry is
 * the source of truth (default off: nothing exists until the user
 * turns this on), so no desktop preference is stored. Renders
 * nothing on macOS/Linux/Android, where the command reports
 * supported: false. On Windows the app starts hidden in the tray;
 * the description says so.
 */
export function StartWithWindowsToggle() {
  const { t } = useTranslation();
  const [supported, setSupported] = useState<boolean | null>(null);
  const [enabled, setEnabled] = useState(false);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    let active = true;
    // Platform first: the row must never appear off Windows, even
    // if the status command itself fails there.
    let isWindows = false;
    try {
      isWindows = platform() === 'windows';
    } catch {
      isWindows = false;
    }
    if (!isWindows) {
      setSupported(false);
      return () => { active = false; };
    }
    void invoke<StartupStatus>('cmd_windows_startup_status')
      .then((status) => {
        if (!active) return;
        setSupported(status.supported);
        setEnabled(status.enabled);
      })
      .catch(() => {
        // A failed status read on Windows must not silently hide
        // the row; show it disabled and say what happened.
        if (!active) return;
        setSupported(true);
        toast.error(t('settings.desktop_start_with_windows_failed'));
      });
    return () => { active = false; };
  }, [t]);

  if (supported !== true) return null;

  const toggle = async () => {
    setBusy(true);
    try {
      const status = await invoke<StartupStatus>('cmd_windows_startup_set', {
        enabled: !enabled,
      });
      setEnabled(status.enabled);
    } catch {
      toast.error(t('settings.desktop_start_with_windows_failed'));
    } finally {
      setBusy(false);
    }
  };

  return (
    <SettingsRow
      icon={<Power className="h-4 w-4 text-telegram-subtext" />}
      title={t('settings.desktop_start_with_windows')}
      description={t('settings.desktop_start_with_windows_desc')}
      control={(
        <SettingsToggle
          disabled={busy}
          checked={enabled}
          label={t('settings.desktop_start_with_windows')}
          onChange={() => void toggle()}
        />
      )}
    />
  );
}
