// 槽位选择器：按钮组单选，点击已选项取消（交互对等旧 SlotSelector.vue）
import { useTranslation } from 'react-i18next'

interface Props {
  value: string
  onChange: (value: string) => void
}

const SLOTS: { value: string; labelKey: string; emoji: string }[] = [
  { value: '盟友', labelKey: 'ally', emoji: '👤' },
  { value: '身体', labelKey: 'body', emoji: '👕' },
  { value: '饰品', labelKey: 'accessory', emoji: '💍' },
  { value: '手部', labelKey: 'hand', emoji: '✋' },
  { value: '双手', labelKey: 'twoHands', emoji: '🙌' },
  { value: '法术', labelKey: 'arcane', emoji: '✨' },
  { value: '双法术', labelKey: 'twoArcane', emoji: '🌟' },
  { value: '塔罗', labelKey: 'tarot', emoji: '🃏' },
]

export default function SlotSelector({ value, onChange }: Props) {
  const { t } = useTranslation()

  return (
    <div style={{ display: 'flex', flexWrap: 'wrap', gap: 6 }}>
      {SLOTS.map((slot) => {
        const selected = value === slot.value
        return (
          <button
            key={slot.value}
            type="button"
            // 点击已选项取消选择（对等旧 toggle 行为）
            onClick={() => onChange(selected ? '' : slot.value)}
            style={{
              display: 'inline-flex',
              alignItems: 'center',
              justifyContent: 'center',
              gap: 4,
              width: 104,
              padding: '5px 8px',
              borderRadius: 3,
              fontSize: 12,
              cursor: 'pointer',
              background: selected ? 'var(--ak-accent)' : 'var(--ak-bg-elevated)',
              color: selected ? 'var(--ak-bg-base)' : 'var(--ak-text-secondary)',
              border: `1px solid ${selected ? 'var(--ak-accent)' : 'var(--ak-border)'}`,
              transition: 'all 0.15s ease',
            }}
          >
            <span>{slot.emoji}</span>
            <span>{t(`cardEditor.slotSelector.${slot.labelKey}`, slot.value)}</span>
          </button>
        )
      })}
    </div>
  )
}
