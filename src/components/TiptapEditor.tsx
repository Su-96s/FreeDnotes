import { useEditor, EditorContent, type Editor } from "@tiptap/react";
import { BubbleMenu } from "@tiptap/react/menus";
import StarterKit from "@tiptap/starter-kit";
import TaskList from "@tiptap/extension-task-list";
import TaskItem from "@tiptap/extension-task-item";
import Placeholder from "@tiptap/extension-placeholder";
import { TextStyle } from "@tiptap/extension-text-style";
import Color from "@tiptap/extension-color";
import { useEffect } from "react";

import { FontSize } from "../editor/fontSize";
import BubbleToolbar from "./BubbleToolbar";

interface Props {
  contentHtml: string;
  onChange: (html: string) => void;
  editorRef: (editor: Editor | null) => void;
}

export default function TiptapEditor({
  contentHtml,
  onChange,
  editorRef,
}: Props) {
  const editor = useEditor({
    extensions: [
      StarterKit,
      TextStyle,
      Color,
      FontSize,
      TaskList,
      TaskItem.configure({ nested: true }),
      Placeholder.configure({ placeholder: "写点什么…" }),
    ],
    content: contentHtml || "<p></p>",
    autofocus: "end",
    onUpdate: ({ editor }) => onChange(editor.getHTML()),
  });

  useEffect(() => {
    editorRef(editor);
  }, [editor, editorRef]);

  // 仅当外部数据变化且与当前 editor 内容不同时同步（避免光标跳动）
  useEffect(() => {
    if (!editor) return;
    const current = editor.getHTML();
    const incoming = contentHtml || "<p></p>";
    if (incoming !== current) {
      editor.commands.setContent(incoming, { emitUpdate: false });
    }
  }, [contentHtml, editor]);

  return (
    <div className="editor-wrap">
      <EditorContent editor={editor} className="editor-content" />

      {editor && (
        <BubbleMenu
          editor={editor}
          className="bubble-toolbar"
          shouldShow={({ editor, state }) =>
            !state.selection.empty ||
            (editor.isFocused && state.doc.textContent.trim().length > 0)
          }
          updateDelay={80}
          options={{ placement: "top", offset: 8 }}
        >
          <BubbleToolbar editor={editor} />
        </BubbleMenu>
      )}
    </div>
  );
}
