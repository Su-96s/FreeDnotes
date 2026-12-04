import type { Language } from "../lib/types";

const zh = {
  newNote: "新增便签",
  pin: "置顶",
  unpin: "取消置顶",
  more: "更多",
  closeNote: "关闭便签",
  style: "定义便签样式",
  settings: "设置",
  history: "打开历史数据库",
  wip: "开发中",
  undo: "撤销",
  redo: "重做",
  saving: "保存中…",
  saveNow: "Ctrl+S 立即保存",
  placeholder: "写点什么…",
  smaller: "减小字号",
  larger: "增大字号",
  bold: "加粗",
  fontColor: "字体颜色",
  todo: "待办事项",
  appearance: "便签样式",
  close: "关闭",
  color: "颜色",
  shadow: "阴影",
  opacity: "透明度",
  preset: "预设",
  customColor: "自定义颜色",
  autoLaunch: "开机时自动启动",
  language: "界面语言",
  autoLaunchHint: "开启后，登录 Windows 时会自动启动 FreeDnotes。",
} as const;

export type I18nKey = keyof typeof zh;

const en: Record<I18nKey, string> = {
  newNote: "New note",
  pin: "Pin on top",
  unpin: "Unpin",
  more: "More",
  closeNote: "Close note",
  style: "Note style",
  settings: "Settings",
  history: "Open history",
  wip: "In development",
  undo: "Undo",
  redo: "Redo",
  saving: "Saving…",
  saveNow: "Save now (Ctrl+S)",
  placeholder: "Write something…",
  smaller: "Decrease font size",
  larger: "Increase font size",
  bold: "Bold",
  fontColor: "Text color",
  todo: "To-do list",
  appearance: "Note style",
  close: "Close",
  color: "Color",
  shadow: "Shadow",
  opacity: "Opacity",
  preset: "Preset",
  customColor: "Custom color",
  autoLaunch: "Launch at login",
  language: "Language",
  autoLaunchHint: "FreeDnotes will start automatically when you sign in to Windows.",
};

export function translate(language: Language, key: I18nKey): string {
  const dict = language === "en" ? en : zh;
  return dict[key];
}
