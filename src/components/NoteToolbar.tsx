import type { Editor } from "@tiptap/react";

interface Props {
  editor: Editor | null;
}

export default function NoteToolbar({ editor }: Props) {
  if (!editor) return null;

  const btn = (label: string, isActive: boolean, onClick: () => void, title: string) => (
    <button
      type="button"
      className={`tb-btn${isActive ? " active" : ""}`}
      onClick={onClick}
      title={title}
      onMouseDown={(e) => e.preventDefault()}
    >
      {label}
    </button>
  );

  return (
    <div className="toolbar" onMouseDown={(e) => e.stopPropagation()}>
      <div className="tb-group">
        {btn("B", editor.isActive("bold"), () => editor.chain().focus().toggleBold().run(), "加粗")}
        {btn("I", editor.isActive("italic"), () => editor.chain().focus().toggleItalic().run(), "斜体")}
        {btn("U", editor.isActive("underline"), () => editor.chain().focus().toggleUnderline().run(), "下划线")}
      </div>
      <div className="tb-sep" />
      <div className="tb-group">
        {btn("•", editor.isActive("bulletList"), () => editor.chain().focus().toggleBulletList().run(), "无序列表")}
        {btn("1.", editor.isActive("orderedList"), () => editor.chain().focus().toggleOrderedList().run(), "有序列表")}
        {btn("☐", editor.isActive("taskList"), () => editor.chain().focus().toggleTaskList().run(), "待办清单")}
      </div>
      <div className="tb-sep" />
      <div className="tb-group">
        {btn("⬅", editor.isActive({ textAlign: "left" }), () => editor.chain().focus().setTextAlign("left").run(), "左对齐")}
        {btn("⬌", editor.isActive({ textAlign: "center" }), () => editor.chain().focus().setTextAlign("center").run(), "居中")}
        {btn("➡", editor.isActive({ textAlign: "right" }), () => editor.chain().focus().setTextAlign("right").run(), "右对齐")}
      </div>
      <div className="tb-sep" />
      <div className="tb-group">
        <button
          type="button"
          className="tb-btn"
          title="撤销"
          onMouseDown={(e) => e.preventDefault()}
          onClick={() => editor.chain().focus().undo().run()}
        >↶</button>
        <button
          type="button"
          className="tb-btn"
          title="重做"
          onMouseDown={(e) => e.preventDefault()}
          onClick={() => editor.chain().focus().redo().run()}
        >↷</button>
      </div>
    </div>
  );
}
