import type { Note, Settings } from "../lib/types";

interface Props {
  note: Note;
  settings: Settings;
  onChange: (patch: Partial<Note>) => void;
}

export default function NoteSettings({ note, settings, onChange }: Props) {
  return (
    <div className="note-settings" onMouseDown={(e) => e.stopPropagation()}>
      <label className="ns-row">
        <span>颜色</span>
        <input
          type="color"
          value={note.color}
          onChange={(e) => onChange({ color: e.target.value })}
        />
        <div className="ns-presets">
          {settings.customPalette.map((c, i) => (
            <button
              key={i}
              type="button"
              className="ns-swatch"
              style={{ background: c }}
              title={`预设 ${i + 1}`}
              onMouseDown={(e) => e.preventDefault()}
              onClick={() => onChange({ color: c })}
            />
          ))}
        </div>
      </label>

      <label className="ns-row">
        <span>圆角</span>
        <input
          type="range"
          min={0}
          max={24}
          step={1}
          value={note.radius}
          onChange={(e) => onChange({ radius: Number(e.target.value) })}
        />
        <span className="ns-val">{Math.round(note.radius)}px</span>
      </label>

      <label className="ns-row">
        <span>阴影</span>
        <input
          type="range"
          min={0}
          max={1}
          step={0.05}
          value={note.shadow}
          onChange={(e) => onChange({ shadow: Number(e.target.value) })}
        />
        <span className="ns-val">{note.shadow.toFixed(2)}</span>
      </label>

      <label className="ns-row">
        <span>透明</span>
        <input
          type="range"
          min={0.3}
          max={1}
          step={0.05}
          value={note.opacity}
          onChange={(e) => onChange({ opacity: Number(e.target.value) })}
        />
        <span className="ns-val">{Math.round(note.opacity * 100)}%</span>
      </label>

      <label className="ns-row">
        <span>置顶</span>
        <input
          type="checkbox"
          checked={note.pinned}
          onChange={(e) => onChange({ pinned: e.target.checked })}
        />
      </label>
    </div>
  );
}
