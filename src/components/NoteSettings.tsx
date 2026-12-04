import { translate, type I18nKey } from "../i18n";
import type { Language, Note, Settings } from "../lib/types";

interface Props {
  note: Note;
  settings: Settings;
  language: Language;
  onChange: (patch: Partial<Note>) => void;
  onClose: () => void;
  onColorPickerOpened: () => void;
}

export default function NoteSettings({
  note,
  settings,
  language,
  onChange,
  onClose,
  onColorPickerOpened,
}: Props) {
  const tr = (key: I18nKey) => translate(language, key);
  return (
    <div
      className="settings-popover"
      onMouseDown={(e) => e.stopPropagation()}
    >
      <div className="sp-header">
        <span>{tr("appearance")}</span>
        <button className="sp-close" title={tr("close")} onClick={onClose}>
          ✕
        </button>
      </div>

      <section className="sp-section">
        <div className="sp-label">{tr("color")}</div>
        <div className="sp-colors">
          {settings.customPalette.map((c, i) => (
            <button
              key={i}
              type="button"
              className={`sp-swatch${
                note.color.toLowerCase() === c.toLowerCase() ? " active" : ""
              }`}
              style={{ background: c }}
              title={`${tr("preset")} ${i + 1}`}
              onMouseDown={(e) => e.preventDefault()}
              onClick={() => onChange({ color: c })}
            />
          ))}
          <label
            className="sp-custom"
            title={tr("customColor")}
            onMouseDown={onColorPickerOpened}
          >
            <span>＋</span>
            <input
              type="color"
              value={note.color}
              onMouseDown={onColorPickerOpened}
              onChange={(e) => onChange({ color: e.target.value })}
            />
          </label>
        </div>
      </section>

      <section className="sp-section">
        <SliderRow
          label={tr("shadow")}
          min={0}
          max={1}
          step={0.05}
          value={note.shadow}
          display={note.shadow.toFixed(2)}
          onChange={(v) => onChange({ shadow: v })}
        />
        <SliderRow
          label={tr("opacity")}
          min={0.3}
          max={1}
          step={0.05}
          value={note.opacity}
          display={`${Math.round(note.opacity * 100)}%`}
          onChange={(v) => onChange({ opacity: v })}
        />
      </section>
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
