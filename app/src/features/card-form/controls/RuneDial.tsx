// 符文数值控件：32px chip 显示当前值，点击弹 Popover 选值（生命/理智/费用/等级）
import { useState } from 'react'
import { Input, Popover } from 'antd'
import {
  clampInput,
  dialButtons,
  displayValue,
  DIAL_COLOR_VARS,
  type DialButton,
  type DialTheme,
} from './runeDialConfig'

interface Props {
  value: number
  theme: DialTheme
  onChange: (value: number) => void
}

export default function RuneDial({ value, theme, onChange }: Props) {
  const [open, setOpen] = useState(false)
  const [draft, setDraft] = useState('')
  const color = DIAL_COLOR_VARS[theme]
  const buttons = dialButtons(theme)
  const hasInputMode = theme !== 'level'

  const pick = (btn: DialButton) => {
    if (btn.val === 'edit') return
    onChange(btn.val)
    setOpen(false)
  }

  const confirmDraft = () => {
    const raw = parseInt(draft, 10)
    if (!Number.isNaN(raw)) {
      onChange(clampInput(theme, raw))
      setOpen(false)
      setDraft('')
    }
  }

  const panel = (
    <div style={{ width: 168 }}>
      <div style={{ display: 'grid', gridTemplateColumns: 'repeat(4, 1fr)', gap: 6 }}>
        {buttons
          .filter((b) => b.val !== 'edit')
          .map((btn) => {
            const active = btn.val === value
            return (
              <button
                key={btn.txt}
                type="button"
                onClick={() => pick(btn)}
                style={{
                  height: 30,
                  borderRadius: 3,
                  cursor: 'pointer',
                  fontSize: 13,
                  fontWeight: active ? 700 : 500,
                  color: active ? 'var(--ak-bg-base)' : color,
                  background: active ? color : 'var(--ak-bg-panel)',
                  border: `1px solid ${active ? color : 'var(--ak-border)'}`,
                }}
              >
                {btn.txt}
              </button>
            )
          })}
      </div>
      {hasInputMode && (
        <Input
          size="small"
          type="number"
          placeholder="自定义"
          value={draft}
          onChange={(e) => setDraft(e.target.value)}
          onPressEnter={confirmDraft}
          onBlur={confirmDraft}
          style={{ marginTop: 8 }}
        />
      )}
    </div>
  )

  return (
    <Popover open={open} onOpenChange={setOpen} trigger="click" content={panel} placement="bottomLeft">
      <div
        role="button"
        tabIndex={0}
        style={{
          width: 32,
          height: 32,
          borderRadius: '50%',
          border: `2px solid ${color}`,
          background: 'var(--ak-bg-elevated)',
          color,
          display: 'flex',
          alignItems: 'center',
          justifyContent: 'center',
          fontSize: 15,
          fontWeight: 700,
          cursor: 'pointer',
          userSelect: 'none',
        }}
      >
        {displayValue(theme, value)}
      </div>
    </Popover>
  )
}
