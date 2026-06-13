// textarea 光标插入：execCommand 优先（保留原生撤销栈），回退 setRangeText
import { useRef } from 'react'

export function useInsert(onChange: (value: string) => void) {
  const ref = useRef<HTMLTextAreaElement | null>(null)

  /** 在光标处插入文本（有选区则替换） */
  const insertText = (text: string) => {
    const ta = ref.current
    if (!ta) return
    ta.focus()
    // execCommand 已废弃但仍是唯一保留原生 undo 的方式；失败回退 setRangeText
    if (!document.execCommand('insertText', false, text)) {
      ta.setRangeText(text, ta.selectionStart, ta.selectionEnd, 'end')
    }
    onChange(ta.value)
  }

  /** 包裹选区（无选区则插入空标签对并把光标置于中间） */
  const wrapSelection = (before: string, after: string) => {
    const ta = ref.current
    if (!ta) return
    ta.focus()
    const { selectionStart: start, selectionEnd: end } = ta
    const selected = ta.value.slice(start, end)
    if (!document.execCommand('insertText', false, before + selected + after)) {
      ta.setRangeText(before + selected + after, start, end, 'end')
    }
    // 光标回到 after 标签之前（选中原文或置中）
    const cursor = start + before.length + selected.length
    ta.setSelectionRange(start + before.length, cursor)
    onChange(ta.value)
  }

  return { ref, insertText, wrapSelection }
}
