import { useEditor, EditorContent, type Editor } from "@tiptap/react";
import StarterKit from "@tiptap/starter-kit";
import TaskList from "@tiptap/extension-task-list";
import TaskItem from "@tiptap/extension-task-item";
import Underline from "@tiptap/extension-underline";
import TextAlign from "@tiptap/extension-text-align";
import Placeholder from "@tiptap/extension-placeholder";
import Highlight from "@tiptap/extension-highlight";
import { useEffect } from "react";

interface Props {
  contentHtml: string;
  onChange: (html: string) => void;
  editorRef: (editor: Editor | null) => void;
}

export default function TiptapEditor({ contentHtml, onChange, editorRef }: Props) {
  const editor = useEditor({
    extensions: [
      StarterKit,
      Underline,
      Highlight,
      TextAlign.configure({ types: ["heading", "paragraph"] }),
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
    </div>
  );
}
