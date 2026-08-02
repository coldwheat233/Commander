import { useCommanderStore } from '../store/commander';

export default function Clock() {
  const beijingTime = useCommanderStore((s) => s.beijingTime);
  const tasks = useCommanderStore((s) => s.tasks);
  const done = tasks.filter((t) => t.status === 'done').length;

  // Show only HH:MM:SS
  const time = beijingTime ? beijingTime.split(' ')[1] || beijingTime : '--:--:--';

  return (
    <div className="panel-clock">
      <span className="panel-clock-time">{time}</span>
      <span className="panel-clock-tz">UTC+8</span>
      {tasks.length > 0 && (
        <span className="panel-clock-stat">{done}/{tasks.length}</span>
      )}
    </div>
  );
}
