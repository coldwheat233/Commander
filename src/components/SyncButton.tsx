import { useState, useCallback } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { useCommanderStore } from '../store/commander';

export default function SyncButton() {
  const [syncing, setSyncing] = useState(false);
  const addMessage = useCommanderStore((s) => s.addMessage);

  const handleSync = useCallback(async () => {
    setSyncing(true);
    try {
      const spaces = await invoke<unknown[]>('list_wiki_spaces');
      addMessage({ text: `飞书已连接，发现 ${spaces.length} 个知识空间`, from: 'commander' });
    } catch (e) {
      addMessage({ text: `同步失败: ${String(e).slice(0, 50)}`, from: 'commander' });
    }
    setSyncing(false);
  }, [addMessage]);

  return (
    <button className="sync-btn" onClick={handleSync} disabled={syncing}>
      {syncing ? '⏳' : '🔄 飞书'}
    </button>
  );
}
