import { useEditorState, type Editor } from "@tiptap/react";

import { translate, type I18nKey } from "../i18n";
import type { Language } from "../lib/types";

interface Props {
  editor: Editor;
  language: Language;
  onColorPickerOpened?: () => void;
}

export default function FormatToolbar({
  editor,
  language,
  onColorPickerOpened,
}: Props) {
  const tr = (key: I18nKey) => translate(language, key);
  const state = useEditorState({
    editor,
    selector: ({ editor }) => ({
      bold: editor.isActive("bold"),
      taskList: editor.isActive("taskList"),
      fontSize:
        (editor.getAttributes("textStyle").fontSize as string | undefined) ??
        "14px",
      color:
        (editor.getAttributes("textStyle").color as string | undefined) ??
        "#2b2b2b",
    }),
  });

  const size = Number.parseInt(state.fontSize, 10) || 14;

  const applySize = (delta: number) => {
    const next = Math.min(32, Math.max(10, size + delta));
    editor.chain().focus().setFontSize(`${next}px`).run();
  };

  const safeColor = /^#[0-9a-f]{6}$/i.test(state.color)
    ? state.color
    : "#2b2b2b";

  return (
    <>
      <button
        type="button"
        className="bb-btn bb-step"
        title={tr("smaller")}
        onMouseDown={(e) => e.preventDefault()}
        onClick={() => applySize(-2)}
      >
        A−
      </button>
      <span className="bb-size">{size}</span>
      <button
        type="button"
        className="bb-btn bb-step"
        title={tr("larger")}
        onMouseDown={(e) => e.preventDefault()}
        onClick={() => applySize(2)}
      >
        A+
      </button>

      <span className="bb-sep" />

      <button
        type="button"
        className={`bb-btn${state.bold ? " active" : ""}`}
        title={tr("bold")}
        aria-pressed={state.bold}
        onMouseDown={(e) => e.preventDefault()}
        onClick={() => editor.chain().focus().toggleBold().run()}
      >
        B
      </button>

      <span className="bb-sep" />

      <label className="bb-color" title={tr("fontColor")}>
        <span className="bb-color-a" style={{ borderBottomColor: safeColor }}>
          A
        </span>
        <input
          type="color"
          value={safeColor}
          onMouseDown={onColorPickerOpened}
          onChange={(e) =>
            editor.chain().focus().setColor(e.target.value).run()
          }
        />
      </label>

      <span className="bb-sep" />

      <button
        type="button"
        className={`bb-btn${state.taskList ? " active" : ""}`}
        title={tr("todo")}
        aria-pressed={state.taskList}
        onMouseDown={(e) => e.preventDefault()}
        onClick={() => editor.chain().focus().toggleTaskList().run()}
      >
        ☑
      </button>
    </>
  );
}
