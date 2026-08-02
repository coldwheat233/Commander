import { useEffect, useCallback, useRef } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { isPermissionGranted, requestPermission, sendNotification } from '@tauri-apps/plugin-notification';
import { useCommanderStore } from './store/commander';
import { useDrawer } from './hooks/useHover';
import { useTasks } from './hooks/useTasks';
import Character from './components/Character';
import Panel from './components/Panel';
import './App.css';

interface BrainTask {
  title: string;
  priority: string;
  hours: number;
  deadline: string;
  domain: string;
}
interface BrainReply {
  reply: string;
  new_tasks?: BrainTask[];
}

function App() {
  const { isExpanded, expand, collapse, startDrag, toggle } = useDrawer();
  const { addTask, completeTask, deleteTask } = useTasks();
  const setBeijingTime = useCommanderStore((s) => s.setBeijingTime);
  const tasks = useCommanderStore((s) => s.tasks);
  const setCharacterState = useCommanderStore((s) => s.setCharacterState);
  const triggerSpeak = useCommanderStore((s) => s.triggerSpeak);
  const addMessage = useCommanderStore((s) => s.addMessage);
  const messages = useCommanderStore((s) => s.messages);
  const lastMsgCount = useRef(0);

  // System notification + speak animation on commander message
  useEffect(() => {
    if (messages.length > lastMsgCount.current) {
      const latest = messages[messages.length - 1];
      lastMsgCount.current = messages.length;
      if (latest.from === 'commander') {
        triggerSpeak();
        // Speak duration scales with reply length
        const dur = Math.min(8000, Math.max(2000, latest.text.length * 70));
        setTimeout(() => setCharacterState('idle'), dur);
        // System notification
        (async () => {
          try {
            let granted = await isPermissionGranted();
            if (!granted) {
              const req = await requestPermission();
              granted = req === 'granted';
            }
            if (granted) {
              await sendNotification({ title: '指挥官', body: latest.text.slice(0, 100) });
            }
          } catch {}
        })();
      }
    }
  }, [messages, setCharacterState, triggerSpeak]);

  useEffect(() => {
    const update = async () => {
      try {
        const t = await invoke<string>('get_beijing_time');
        setBeijingTime(t);
      } catch {
        setBeijingTime(new Date().toLocaleString('zh-CN', { timeZone: 'Asia/Shanghai' }));
      }
    };
    update();
    const id = setInterval(update, 1000);
    return () => clearInterval(id);
  }, [setBeijingTime]);

  useEffect(() => {
    const unlistenMorning = listen('commander:morning-check', () => {
      addMessage({ text: '🌅 早上好！来看看今天的任务安排吧。', from: 'commander' });
    });
    const unlistenEvening = listen('commander:evening-check', () => {
      const undone = tasks.filter((t) => t.status !== 'done').length;
      addMessage({ text: `🌙 夜深了。今天还有 ${undone} 个任务未完成，需要调整计划吗？`, from: 'commander' });
    });
    const unlistenWeekly = listen('commander:weekly-review', () => {
      addMessage({ text: '📊 周日了！本周任务回顾 & 下周计划生成中...', from: 'commander' });
    });
    // Random urging (30-60 min) — commander speaks contextually
    const unlistenUrge = listen('commander:urge', async () => {
      try {
        const res = await invoke<BrainReply>('chat_commander', {
          message: '[系统催促触发] 现在随机抽查。根据当前任务进度和超时情况，严厉催促用户，有过期任务重点点名，没过期就推进下一个任务。简短有力。',
        });
        addMessage({ text: res.reply, from: 'commander' });
        if (res.new_tasks && res.new_tasks.length > 0) {
          for (const t of res.new_tasks) {
            await addTask(t.title, t.priority, t.hours, t.deadline, t.domain);
          }
        }
      } catch {
        // Silent — maybe no API key yet
      }
    });
    return () => {
      unlistenMorning.then((f) => f());
      unlistenEvening.then((f) => f());
      unlistenWeekly.then((f) => f());
      unlistenUrge.then((f) => f());
    };
  }, [addMessage, tasks, addTask]);

  const handleCommand = useCallback(
    async (text: string) => {
      addMessage({ text, from: 'user' });

      // Fast path: set API key
      if (text.startsWith('setkey:') || text.startsWith('设置密钥:')) {
        const key = text.replace(/^(setkey:|设置密钥:)/i, '').trim();
        try {
          await invoke('set_deepseek_key', { key });
          addMessage({ text: '✓ DeepSeek 密钥已保存，现在可以正常对话了', from: 'commander' });
        } catch (e) {
          addMessage({ text: `保存失败: ${e}`, from: 'commander' });
        }
        return;
      }

      // Set user's own situation
      if (text.startsWith('我的情况:') || text.startsWith('profile:')) {
        const profile = text.replace(/^(我的情况:|profile:)/i, '').trim();
        try {
          await invoke('set_user_profile', { profile });
          addMessage({ text: '✓ 已记录你的情况，我会据此规划任务。现在告诉我你的第一个目标。', from: 'commander' });
        } catch (e) {
          addMessage({ text: `保存失败: ${e}`, from: 'commander' });
        }
        return;
      }

      // Set custom persona (empty restores default)
      if (text.startsWith('人设:') || text.startsWith('persona:')) {
        const persona = text.replace(/^(人设:|persona:)/i, '').trim();
        try {
          await invoke('set_persona', { persona });
          addMessage({ text: persona ? '✓ 指挥官人设已更新' : '✓ 已恢复默认人设', from: 'commander' });
        } catch (e) {
          addMessage({ text: `保存失败: ${e}`, from: 'commander' });
        }
        return;
      }

      // Show settings
      if (text === '设置' || text === 'settings') {
        try {
          const s = await invoke<{ has_api_key: boolean; user_profile: string | null; using_default_persona: boolean }>('get_settings');
          addMessage({
            text: `⚙️ 当前设置\n• 密钥: ${s.has_api_key ? '已配置' : '未配置（setkey: sk-xxx）'}\n• 我的情况: ${s.user_profile ? '已填写' : '未填写（我的情况: ...）'}\n• 人设: ${s.using_default_persona ? '默认' : '自定义（人设: ... 清空恢复默认）'}`,
            from: 'commander',
          });
        } catch (e) {
          addMessage({ text: `读取失败: ${e}`, from: 'commander' });
        }
        return;
      }

      // Fast path: complete task by name
      if (text.startsWith('完成:') || text.startsWith('done:')) {
        const payload = text.replace(/^(完成:|done:)/i, '').trim();
        const match = tasks.find((t) => t.title.toLowerCase().includes(payload.toLowerCase()));
        if (match) {
          await completeTask(match.id);
          addMessage({ text: `✓ 已完成: ${match.title}`, from: 'commander' });
        } else {
          addMessage({ text: `没找到任务: "${payload}"`, from: 'commander' });
        }
        return;
      }

      // Everything else → LLM commander brain
      try {
        const res = await invoke<BrainReply>('chat_commander', { message: text });
        addMessage({ text: res.reply, from: 'commander' });
        // Auto-add any tasks the commander assigns
        if (res.new_tasks && res.new_tasks.length > 0) {
          for (const t of res.new_tasks) {
            await addTask(t.title, t.priority, t.hours, t.deadline, t.domain);
          }
        }
      } catch (e) {
        const msg = String(e);
        if (msg.includes('NO_API_KEY')) {
          addMessage({
            text: '还没配置。按顺序来:\n1. setkey: sk-你的DeepSeek密钥\n2. 我的情况: 你的目标/背景/时间线\n3. 然后直接跟我说话',
            from: 'commander',
          });
        } else {
          addMessage({ text: `指挥官思考失败: ${msg.slice(0, 60)}`, from: 'commander' });
        }
      }
    },
    [tasks, addTask, completeTask, addMessage]
  );

  return (
    <div className="app-root">
      {/* Character handle — hover triggers expand, drag to move, click to toggle */}
      <div
        className="character-handle"
        onMouseDown={startDrag}
        onMouseEnter={expand}
        onClick={toggle}
      >
        <Character />
      </div>

      {/* Drawer panel */}
      <div
        className={`panel-drawer ${isExpanded ? 'panel-drawer--open' : ''}`}
        onMouseEnter={expand}
        onMouseLeave={collapse}
      >
        <Panel
          onComplete={completeTask}
          onDelete={deleteTask}
          onCommand={handleCommand}
        />
      </div>
    </div>
  );
}

export default App;
