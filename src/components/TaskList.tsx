import { useCommanderStore } from '../store/commander';
import type { Task, Priority } from '../store/commander';

const PRIORITY_COLORS: Record<Priority, string> = {
  P0: '#ef4444',
  P1: '#f59e0b',
  P2: '#3b82f6',
  P3: '#64748b',
};

interface TaskListProps {
  onComplete: (id: string) => void;
  onDelete: (id: string) => void;
}

export default function TaskList({ onComplete, onDelete }: TaskListProps) {
  const tasks = useCommanderStore((s) => s.tasks);

  const active = tasks.filter((t) => t.status !== 'done');
  const done = tasks.filter((t) => t.status === 'done');

  return (
    <div className="task-list">
      <div className="task-list-head">
        <span>任务</span>
        {tasks.length > 0 && (
          <span className="task-list-count">{active.length} 待办</span>
        )}
      </div>

      {tasks.length === 0 ? (
        <div className="task-list-empty">暂无任务，在下方输入框添加</div>
      ) : (
        <div className="task-list-scroll">
          {active.map((t) => (
            <TaskRow key={t.id} task={t} onComplete={onComplete} onDelete={onDelete} />
          ))}
          {done.slice(0, 3).map((t) => (
            <TaskRow key={t.id} task={t} onComplete={onComplete} onDelete={onDelete} />
          ))}
        </div>
      )}
    </div>
  );
}

function TaskRow({ task, onComplete, onDelete }: {
  task: Task;
  onComplete: (id: string) => void;
  onDelete: (id: string) => void;
}) {
  const isDone = task.status === 'done';
  const isOverdue = !isDone && task.deadline < new Date().toISOString().slice(0, 10);

  return (
    <div className={`tsk ${isDone ? 'tsk--done' : ''} ${isOverdue ? 'tsk--late' : ''}`}>
      {/* Priority dot */}
      <span
        className="tsk-dot"
        style={{ background: PRIORITY_COLORS[task.priority] }}
      />

      {/* Content */}
      <div className="tsk-body" onClick={() => !isDone && onComplete(task.id)}>
        <div className="tsk-title">{task.title}</div>
        <div className="tsk-meta">
          <span className="tsk-tag">{task.priority}</span>
          <span>{task.knowledge_domain}</span>
          {task.deadline && (
            <span className={isOverdue ? 'tsk-due--late' : ''}>
              {task.deadline}
            </span>
          )}
        </div>
      </div>

      {/* Delete */}
      <button className="tsk-del" onClick={() => onDelete(task.id)}>
        <svg width="10" height="10" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round">
          <line x1="18" y1="6" x2="6" y2="18" />
          <line x1="6" y1="6" x2="18" y2="18" />
        </svg>
      </button>
    </div>
  );
}
