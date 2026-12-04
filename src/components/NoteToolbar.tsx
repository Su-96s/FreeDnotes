import type { Editor } from "@tiptap/react";

interface Props {
  editor: Editor | null;
}

export default function NoteToolbar({ editor }: Props) {
  if (!editor) return null;

  const btn = (
    label: string,
    isActive: boolean,
    onClick: () => void,
    title: string,
  ) => (
    <button
      type="button"
      className={`tb-btn${isActive ? " active" : ""}`}
      onClick={onClick}
      title={title}
      aria-label={title}
      aria-pressed={isActive}
      onMouseDown={(e) => e.preventDefault()}
    >
      {label}
    </button>
  );

  return (
    <div className="toolbar" role="toolbar" aria-label="格式工具栏">
      <div className="tb-group">
        {btn("B", editor.isActive("bold"), () => editor.chain().focus().toggleBold().run(), "加粗")}
        {btn("I", editor.isActive("italic"), () => editor.chain().focus().toggleItalic().run(), "斜体")}
        {btn("U", editor.isActive("underline"), () => editor.chain().focus().toggleUnderline().run(), "下划线")}
      </div>
      <div className="tb-sep" />
      <div className="tb-group">
        {btn("•", editor.isActive("bulletList"), () => editor.chain().focus().toggleBulletList().run(), "无序列表")}
        {btn("1.", editor.isActive("orderedList"), () => editor.chain().focus().toggleOrderedList().run(), "有序列表")}
        {btn("☑", editor.isActive("taskList"), () => editor.chain().focus().toggleTaskList().run(), "待办清单")}
      </div>
      <div className="tb-sep" />
      <div className="tb-group">
        {btn("←", editor.isActive({ textAlign: "left" }), () => editor.chain().focus().setTextAlign("left").run(), "左对齐")}
        {btn("↔", editor.isActive({ textAlign: "center" }), () => editor.chain().focus().setTextAlign("center").run(), "居中")}
        {btn("→", editor.isActive({ textAlign: "right" }), () => editor.chain().focus().setTextAlign("right").run(), "右对齐")}
      </div>
      <div className="tb-sep" />
      <div className="tb-group">
        {btn("↶", false, () => editor.chain().focus().undo().run(), "撤销")}
        {btn("↷", false, () => editor.chain().focus().redo().run(), "重做")}
      </div>
    </div>
  );
}
