import { getCurrentWindow } from '@tauri-apps/api/window';
import Clock from './Clock';
import SyncButton from './SyncButton';
import TaskList from './TaskList';
import MessageToast from './MessageToast';
import InputBox from './InputBox';

interface PanelProps {
  onComplete: (id: string) => void;
  onDelete: (id: string) => void;
  onCommand: (text: string) => void;
}

const startDrag = () => { getCurrentWindow().startDragging(); };

export default function Panel({ onComplete, onDelete, onCommand }: PanelProps) {
  return (
    <div className="panel">
      {/* Header — clock + sync, draggable */}
      <div className="panel-header" onMouseDown={startDrag}>
        <Clock />
        <SyncButton />
      </div>

      {/* Body — task list */}
      <div className="panel-body">
        <TaskList onComplete={onComplete} onDelete={onDelete} />
      </div>

      {/* Commander message */}
      <MessageToast />

      {/* Footer — input */}
      <div className="panel-footer">
        <InputBox onCommand={onCommand} />
      </div>
    </div>
  );
}
