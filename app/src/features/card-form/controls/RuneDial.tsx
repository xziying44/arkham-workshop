// 符文转盘：点击核心展开环形数值按钮，支持自定义输入（交互对等旧 RuneDial.vue）
import { useEffect, useRef, useState } from 'react'
import {
  buttonPosition,
  clampInput,
  DIAL_COLORS,
  dialButtons,
  displayValue,
  type DialButton,
  type DialTheme,
} from './runeDialConfig'

interface Props {
  value: number
  theme: DialTheme
  onChange: (value: number) => void
}

/** 同页多个转盘互斥展开的全局事件名 */
const DIAL_OPEN_EVENT = 'arkham-rune-dial-open'

export default function RuneDial({ value, theme, onChange }: Props) {
  const [open, setOpen] = useState(false)
  const [inputMode, setInputMode] = useState(false)
  const [inputValue, setInputValue] = useState('')
  const wrapperRef = useRef<HTMLDivElement>(null)
  const inputRef = useRef<HTMLInputElement>(null)
  const color = DIAL_COLORS[theme]
  const buttons = dialButtons(theme)
  const hasInputMode = theme !== 'level'

  const confirmInput = () => {
    const raw = parseInt(inputValue, 10)
    if (!Number.isNaN(raw)) onChange(clampInput(theme, raw))
    setInputMode(false)
  }

  const close = () => {
    if (inputMode) confirmInput()
    setOpen(false)
    setInputMode(false)
  }

  // 点击转盘外部关闭 + 其他转盘展开时互斥关闭
  useEffect(() => {
    if (!open) return
    const onDocClick = (e: MouseEvent) => {
      if (wrapperRef.current && !wrapperRef.current.contains(e.target as Node)) close()
    }
    const onOtherOpen = (e: Event) => {
      if ((e as CustomEvent).detail !== wrapperRef.current) close()
    }
    document.addEventListener('click', onDocClick)
    window.addEventListener(DIAL_OPEN_EVENT, onOtherOpen)
    return () => {
      document.removeEventListener('click', onDocClick)
      window.removeEventListener(DIAL_OPEN_EVENT, onOtherOpen)
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [open, inputMode, inputValue])

  const toggle = () => {
    if (inputMode) {
      inputRef.current?.focus()
      return
    }
    if (open) {
      close()
    } else {
      window.dispatchEvent(new CustomEvent(DIAL_OPEN_EVENT, { detail: wrapperRef.current }))
      setOpen(true)
    }
  }

  const onButtonClick = (btn: DialButton) => {
    if (btn.val === 'edit') {
      if (!hasInputMode) return
      setInputMode(true)
      setInputValue('')
      setTimeout(() => inputRef.current?.focus(), 0)
    } else {
      onChange(btn.val)
      setOpen(false)
      setInputMode(false)
    }
  }

  return (
    <div
      ref={wrapperRef}
      style={{
        position: 'relative',
        width: 60,
        height: 60,
        margin: '0 auto',
        userSelect: 'none',
        zIndex: open ? 100 : 1,
      }}
    >
      {/* 展开后的背景盘 */}
      <div
        style={{
          position: 'absolute',
          top: '50%',
          left: '50%',
          transform: 'translate(-50%, -50%)',
          borderRadius: '50%',
          width: open ? 220 : 58,
          height: open ? 220 : 58,
          opacity: open ? 1 : 0,
          background: 'var(--ak-bg-elevated)',
          border: '1px solid var(--ak-border)',
          boxShadow: open ? '0 8px 30px rgba(0,0,0,0.35)' : 'none',
          transition: 'all 0.25s ease-out',
          pointerEvents: 'none',
          zIndex: -1,
        }}
      />
      {/* 符文环按钮 */}
      <div
        style={{
          position: 'absolute',
          top: '50%',
          left: '50%',
          width: 200,
          height: 200,
          transform: `translate(-50%, -50%) scale(${open ? 1 : 0.8})`,
          opacity: open ? 1 : 0,
          pointerEvents: open ? 'auto' : 'none',
          transition: 'all 0.25s ease-out',
          zIndex: 2,
        }}
      >
        {buttons.map((btn, i) => (
          <button
            key={btn.txt}
            type="button"
            onClick={(e) => {
              e.stopPropagation()
              onButtonClick(btn)
            }}
            style={{
              position: 'absolute',
              ...buttonPosition(i, buttons.length),
              width: 36,
              height: 36,
              borderRadius: '50%',
              background: 'var(--ak-bg-panel)',
              color,
              border: `1px ${btn.val === 'edit' ? 'dashed' : 'solid'} var(--ak-border)`,
              fontWeight: 600,
              fontSize: 15,
              cursor: 'pointer',
            }}
          >
            {btn.txt}
          </button>
        ))}
      </div>
      {/* 核心：当前值显示 / 输入模式 */}
      <div
        onClick={(e) => {
          e.stopPropagation()
          toggle()
        }}
        style={{
          width: '100%',
          height: '100%',
          borderRadius: '50%',
          background: 'var(--ak-bg-elevated)',
          border: `2px solid ${color}`,
          display: 'flex',
          alignItems: 'center',
          justifyContent: 'center',
          cursor: 'pointer',
          position: 'relative',
        }}
      >
        {!inputMode && (
          <span style={{ fontSize: 22, fontWeight: 700, color }}>{displayValue(theme, value)}</span>
        )}
        {hasInputMode && inputMode && (
          <input
            ref={inputRef}
            type="number"
            value={inputValue}
            onChange={(e) => setInputValue(e.target.value)}
            onKeyDown={(e) => e.key === 'Enter' && confirmInput()}
            onClick={(e) => e.stopPropagation()}
            style={{
              width: 44,
              background: 'transparent',
              border: 'none',
              borderBottom: `2px solid ${color}`,
              textAlign: 'center',
              fontSize: 18,
              fontWeight: 700,
              color,
              outline: 'none',
            }}
          />
        )}
      </div>
    </div>
  )
}
