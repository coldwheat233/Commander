import { useCommanderStore } from '../store/commander';

export default function MessageToast() {
  const messages = useCommanderStore((s) => s.messages);
  if (messages.length === 0) return null;
  const last = messages[messages.length - 1];

  return (
    <div className={`mtoast mtoast--${last.from}`}>
      <span className="mtoast-icon">{last.from === 'commander' ? '🎖️' : '👤'}</span>
      <span className="mtoast-text">{last.text}</span>
    </div>
  );
}
