import { useEffect, useRef, useState } from 'react';
import { useCommanderStore } from '../store/commander';
import './Character.css';

const STAND_FRAMES = 5;
const SPEAK_FRAMES = 7;
const VOICE_FILES = 4;

export default function Character() {
  const characterState = useCommanderStore((s) => s.characterState);
  const overdueTasks = useCommanderStore((s) => s.overdueTasks);
  const speakTrigger = useCommanderStore((s) => s.speakTrigger);
  const hasAlert = overdueTasks.length > 0;

  const [frame, setFrame] = useState(0);
  const timerRef = useRef<ReturnType<typeof setInterval> | undefined>(undefined);
  const audioRef = useRef<HTMLAudioElement | null>(null);

  const totalFrames = characterState === 'talking' ? SPEAK_FRAMES : STAND_FRAMES;
  const folder = characterState === 'talking' ? 'speak' : 'stand';
  const interval = characterState === 'talking' ? 200 : 300;

  // Frame animation
  useEffect(() => {
    timerRef.current = setInterval(() => {
      setFrame((f) => (f + 1) % totalFrames);
    }, interval);
    return () => clearInterval(timerRef.current);
  }, [totalFrames, interval]);

  useEffect(() => { setFrame(0); }, [characterState]);

  // Play a random voice clip each time commander speaks
  useEffect(() => {
    if (speakTrigger === 0) return;
    const idx = Math.floor(Math.random() * VOICE_FILES) + 1;
    const audio = new Audio(`/voice/voice-${idx}.wav`);
    audio.volume = 0.7;
    audioRef.current = audio;
    audio.play().catch(() => {});
    return () => { audio.pause(); audioRef.current = null; };
  }, [speakTrigger]);

  return (
    <div className="char-wrap">
      {hasAlert && <span className="char-badge">{overdueTasks.length}</span>}
      <img
        className="char-img"
        src={`/${folder}/${folder}-${frame + 1}.png`}
        alt=""
        draggable={false}
      />
    </div>
  );
}
