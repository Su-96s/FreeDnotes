import type { Note, Settings } from "../lib/types";

interface Props {
  note: Note;
  settings: Settings;
  onChange: (patch: Partial<Note>) => void;
  onClose: () => void;
}

export default function NoteSettings({ note, settings, onChange, onClose }: Props) {
  return (
    <div
      className="settings-popover"
      onMouseDown={(e) => e.stopPropagation()}
    >
      <div className="sp-header">
        <span>外观设置</span>
        <button className="sp-close" title="关闭" onClick={onClose}>
          ✕
        </button>
      </div>

      <section className="sp-section">
        <div className="sp-label">颜色</div>
        <div className="sp-colors">
          {settings.customPalette.map((c, i) => (
            <button
              key={i}
              type="button"
              className={`sp-swatch${
                note.color.toLowerCase() === c.toLowerCase() ? " active" : ""
              }`}
              style={{ background: c }}
              title={`预设 ${i + 1}`}
              onMouseDown={(e) => e.preventDefault()}
              onClick={() => onChange({ color: c })}
            />
          ))}
          <label className="sp-custom" title="自定义颜色">
            <span>＋</span>
            <input
              type="color"
              value={note.color}
              onChange={(e) => onChange({ color: e.target.value })}
            />
          </label>
        </div>
      </section>

      <section className="sp-section">
        <SliderRow
          label="圆角"
          min={0}
          max={24}
          step={1}
          value={note.radius}
          display={`${Math.round(note.radius)}px`}
          onChange={(v) => onChange({ radius: v })}
        />
        <SliderRow
          label="阴影"
          min={0}
          max={1}
          step={0.05}
          value={note.shadow}
          display={note.shadow.toFixed(2)}
          onChange={(v) => onChange({ shadow: v })}
        />
        <SliderRow
          label="透明度"
          min={0.3}
          max={1}
          step={0.05}
          value={note.opacity}
          display={`${Math.round(note.opacity * 100)}%`}
          onChange={(v) => onChange({ opacity: v })}
        />
      </section>

      <label className="sp-toggle">
        <span>窗口置顶</span>
        <input
          type="checkbox"
          checked={note.pinned}
          onChange={(e) => onChange({ pinned: e.target.checked })}
        />
      </label>
    </div>
  );
}

interface SliderRowProps {
  label: string;
  min: number;
  max: number;
  step: number;
  value: number;
  display: string;
  onChange: (value: number) => void;
}

function SliderRow({
  label,
  min,
  max,
  step,
  value,
  display,
  onChange,
}: SliderRowProps) {
  return (
    <label className="sp-slider">
      <span>{label}</span>
      <input
        type="range"
        min={min}
        max={max}
        step={step}
        value={value}
        onChange={(e) => onChange(Number(e.target.value))}
      />
      <span className="sp-val">{display}</span>
    </label>
  );
}
