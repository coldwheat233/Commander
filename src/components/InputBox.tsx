import { useState, useCallback, useRef } from 'react';
import { useCommanderStore } from '../store/commander';

interface InputBoxProps {
  onCommand: (text: string) => void;
}

export default function InputBox({ onCommand }: InputBoxProps) {
  const [input, setInput] = useState('');
  const inputRef = useRef<HTMLInputElement>(null);
  const setInputFocused = useCommanderStore((s) => s.setInputFocused);

  const handleSubmit = useCallback(() => {
    const text = input.trim();
    if (!text) return;
    onCommand(text);
    setInput('');
  }, [input, onCommand]);

  const handleKeyDown = useCallback(
    (e: React.KeyboardEvent) => {
      if (e.key === 'Enter') {
        e.preventDefault();
        handleSubmit();
      }
    },
    [handleSubmit]
  );

  return (
    <div className="input-bar">
      <input
        ref={inputRef}
        type="text"
        className="input-bar-field"
        placeholder="对话 / 我的情况: / setkey: / 人设: / 设置"
        value={input}
        onChange={(e) => setInput(e.target.value)}
        onKeyDown={handleKeyDown}
        onFocus={() => setInputFocused(true)}
        onBlur={() => setInputFocused(false)}
      />
      <button className="input-bar-btn" onClick={handleSubmit}>
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.5" strokeLinecap="round">
          <line x1="12" y1="5" x2="12" y2="19" />
          <line x1="5" y1="12" x2="19" y2="12" />
        </svg>
      </button>
    </div>
  );
}
