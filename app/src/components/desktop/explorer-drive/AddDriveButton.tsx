import { useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { toast } from 'sonner';

interface ExplorerDriveStatus {
    supported: boolean;
    mapped_letter: string | null;
}

interface ExplorerDriveResult {
    restart_required: boolean;
    mapped_letter: string | null;
    message: string;
}

/**
 * One-click "Add Drive to Explorer". Shows exactly what will change before
 * doing anything. Drop into the WebDAV settings tab; no other wiring.
 * Order matters: check platform/already-mapped BEFORE regenerating the
 * token, so an existing drive or old link is never broken by a no-op press.
 */
export function AddDriveButton() {
    const [busy, setBusy] = useState(false);
    const [showConfirm, setShowConfirm] = useState(false);
    const [notice, setNotice] = useState<string | null>(null);

    const add = async () => {
        setBusy(true);
        try {
            const status = await invoke<ExplorerDriveStatus>(
                'cmd_explorer_drive_status',
                { url: null },
            );
            if (!status.supported) {
                throw new Error('Explorer drive is available on Windows only');
            }
            if (status.mapped_letter) {
                setNotice(
                    `Tele Stash is already added as ${status.mapped_letter}`,
                );
                setShowConfirm(false);
                return;
            }
            // Fresh connection link (old manual links stop working).
            const { url } = await invoke<{ url: string }>(
                'cmd_regenerate_webdav_token',
            );
            // Make sure the server is on and Explorer can write.
            const port = Number(new URL(url).port) || 8551;
            await invoke('cmd_update_webdav_settings', {
                enabled: true,
                port,
                writeEnabled: true,
                exposeUnlockedEncrypted: null,
            });
            const result = await invoke<ExplorerDriveResult>(
                'cmd_explorer_drive_add',
                { url },
            );
            // Persistent notice, not just a toast: restart instruction must
            // stay visible until the user acts on it.
            setNotice(result.message);
            toast.success(result.message);
            setShowConfirm(false);
        } catch (error) {
            toast.error(String(error));
        } finally {
            setBusy(false);
        }
    };

    return (
        <div>
            {notice && <p role="status">{notice}</p>}
            {!showConfirm ? (
                <button type="button" onClick={() => setShowConfirm(true)}>
                    Add Drive to Explorer
                </button>
            ) : (
                <div role="dialog" aria-label="Add Drive to Explorer">
                    <h3>Add Tele Stash to File Explorer?</h3>
                    <p>
                        Windows will ask for permission once. These changes
                        will be made:
                    </p>
                    <ul>
                        <li>Turn on the WebDAV server with file changes allowed</li>
                        <li>
                            Turn on the Windows WebClient service (Automatic
                            start)
                        </li>
                        <li>
                            Allow Windows to connect to the Tele Stash server
                            on this PC, including large files
                        </li>
                        <li>
                            Add a drive named Tele Stash with its logo in
                            Explorer
                        </li>
                        <li>
                            Create a new connection link (old links stop
                            working)
                        </li>
                    </ul>
                    <p>
                        If Windows needs a restart, we will tell you. After
                        restarting, press Add Drive again and the drive will
                        appear. Tele Stash must stay open for the drive to
                        work.
                    </p>
                    <button type="button" disabled={busy} onClick={add}>
                        {busy ? 'Adding…' : 'Add Drive'}
                    </button>
                    <button
                        type="button"
                        disabled={busy}
                        onClick={() => setShowConfirm(false)}
                    >
                        Cancel
                    </button>
                </div>
            )}
        </div>
    );
}
