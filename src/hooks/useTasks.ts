import { useCallback, useEffect, useRef } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { useCommanderStore } from '../store/commander';
import type { Task } from '../store/commander';

export function useTasks() {
  const setTasks = useCommanderStore((s) => s.setTasks);
  const addTaskToStore = useCommanderStore((s) => s.addTask);
  const updateTaskInStore = useCommanderStore((s) => s.updateTask);
  const removeTaskFromStore = useCommanderStore((s) => s.removeTask);
  const setOverdueTasks = useCommanderStore((s) => s.setOverdueTasks);
  const setCharacterState = useCommanderStore((s) => s.setCharacterState);
  const addMessage = useCommanderStore((s) => s.addMessage);
  const lastOverdueCount = useRef(0);

  const refreshOverdue = useCallback(async () => {
    try {
      // Auto-downgrade first
      const downgraded = await invoke<Task[]>('downgrade_overdue_tasks');
      if (downgraded.length > 0) {
        for (const t of downgraded) {
          addMessage({ text: `⚠️ 任务超时降级: ${t.title} → ${t.priority}`, from: 'commander' });
        }
        // reload
        const tasks = await invoke<Task[]>('get_tasks');
        setTasks(tasks);
      }
      const overdue = await invoke<Task[]>('get_overdue_tasks');
      setOverdueTasks(overdue);

      // Alert state + 催促 notification when overdue appears
      if (overdue.length > 0) {
        setCharacterState('alert');
        if (overdue.length > lastOverdueCount.current) {
          addMessage({
            text: `⏰ 有 ${overdue.length} 个任务超时，尽快处理！输入"完成: 任务名"标记完成`,
            from: 'commander',
          });
        }
      } else {
        setCharacterState('idle');
      }
      lastOverdueCount.current = overdue.length;
    } catch (e) {
      console.error('refreshOverdue failed:', e);
    }
  }, [setOverdueTasks, setCharacterState, addMessage, setTasks]);

  const loadTasks = useCallback(async () => {
    try {
      const tasks = await invoke<Task[]>('get_tasks');
      setTasks(tasks);
      await refreshOverdue();
    } catch (e) {
      console.error('Failed to load tasks:', e);
    }
  }, [setTasks, refreshOverdue]);

  const addTask = useCallback(
    async (title: string, priority: string, estimatedHours: number, deadline: string, domain: string) => {
      try {
        const task = await invoke<Task>('add_task', {
          title, priority, estimatedHours, deadline, knowledgeDomain: domain,
        });
        addTaskToStore(task);
        return task;
      } catch (e) {
        console.error('Failed to add task:', e);
        return null;
      }
    },
    [addTaskToStore]
  );

  const completeTask = useCallback(
    async (id: string) => {
      try {
        const task = await invoke<Task>('complete_task', { id });
        updateTaskInStore(id, task);
        await refreshOverdue();
      } catch (e) {
        console.error('Failed to complete task:', e);
      }
    },
    [updateTaskInStore, refreshOverdue]
  );

  const deleteTask = useCallback(
    async (id: string) => {
      try {
        await invoke('delete_task', { id });
        removeTaskFromStore(id);
        await refreshOverdue();
      } catch (e) {
        console.error('Failed to delete task:', e);
      }
    },
    [removeTaskFromStore, refreshOverdue]
  );

  useEffect(() => {
    loadTasks();
    // Periodic overdue check every 10 minutes
    const id = setInterval(refreshOverdue, 600000);
    return () => clearInterval(id);
  }, [loadTasks, refreshOverdue]);

  return { loadTasks, addTask, completeTask, deleteTask, refreshOverdue };
}
