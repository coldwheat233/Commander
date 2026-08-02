import { create } from 'zustand';

export type Priority = 'P0' | 'P1' | 'P2' | 'P3';
export type TaskStatus = 'todo' | 'in_progress' | 'done';

export interface Task {
  id: string;
  title: string;
  priority: Priority;
  estimated_hours: number;
  deadline: string;
  knowledge_domain: string;
  status: TaskStatus;
  created_at: string;
  completed_at: string | null;
}

export interface KnowledgeNode {
  domain: string;
  topic: string;
  proficiency: number; // 1-5
  last_reviewed: string | null;
  feishu_doc_link: string | null;
}

export interface KnowledgeMap {
  nodes: KnowledgeNode[];
  last_synced: string | null;
}

export type CharacterState = 'idle' | 'alert' | 'talking';

interface Message {
  id: string;
  text: string;
  from: 'user' | 'commander';
  time: string;
}

interface CommanderStore {
  // UI state
  isExpanded: boolean;
  setIsExpanded: (v: boolean) => void;
  characterState: CharacterState;
  setCharacterState: (s: CharacterState) => void;

  // Tasks
  tasks: Task[];
  setTasks: (tasks: Task[]) => void;
  addTask: (task: Task) => void;
  updateTask: (id: string, updates: Partial<Task>) => void;
  removeTask: (id: string) => void;

  // Knowledge
  knowledgeMap: KnowledgeMap;
  setKnowledgeMap: (map: KnowledgeMap) => void;

  // Time
  beijingTime: string;
  setBeijingTime: (t: string) => void;

  // Messages
  messages: Message[];
  addMessage: (msg: Omit<Message, 'id' | 'time'>) => void;

  // Overdue
  overdueTasks: Task[];
  setOverdueTasks: (tasks: Task[]) => void;

  // Input focus — prevents panel collapse while typing
  inputFocused: boolean;
  setInputFocused: (v: boolean) => void;

  // Speak trigger — increments each time commander speaks (drives voice)
  speakTrigger: number;
  triggerSpeak: () => void;
}

let msgId = 0;

export const useCommanderStore = create<CommanderStore>((set) => ({
  isExpanded: false,
  setIsExpanded: (v) => set({ isExpanded: v }),
  characterState: 'idle',
  setCharacterState: (s) => set({ characterState: s }),

  tasks: [],
  setTasks: (tasks) => set({ tasks }),
  addTask: (task) => set((s) => ({ tasks: [...s.tasks, task] })),
  updateTask: (id, updates) =>
    set((s) => ({
      tasks: s.tasks.map((t) => (t.id === id ? { ...t, ...updates } : t)),
    })),
  removeTask: (id) =>
    set((s) => ({ tasks: s.tasks.filter((t) => t.id !== id) })),

  knowledgeMap: { nodes: [], last_synced: null },
  setKnowledgeMap: (map) => set({ knowledgeMap: map }),

  beijingTime: '',
  setBeijingTime: (t) => set({ beijingTime: t }),

  messages: [],
  addMessage: (msg) =>
    set((s) => ({
      messages: [
        ...s.messages,
        { ...msg, id: String(++msgId), time: new Date().toLocaleTimeString('zh-CN', { hour: '2-digit', minute: '2-digit', timeZone: 'Asia/Shanghai' }) },
      ],
    })),

  overdueTasks: [],
  setOverdueTasks: (tasks) => set({ overdueTasks: tasks }),

  inputFocused: false,
  setInputFocused: (v) => set({ inputFocused: v }),

  speakTrigger: 0,
  triggerSpeak: () => set((s) => ({ speakTrigger: s.speakTrigger + 1, characterState: 'talking' as CharacterState })),
}));
