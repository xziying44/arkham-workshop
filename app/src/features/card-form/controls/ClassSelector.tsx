// 职阶选择器：主职阶单选 + 多职阶时的子职阶槽位（交互对等旧 ClassSelector.vue）
import { useTranslation } from 'react-i18next'

interface Props {
  value: string
  subclasses: string[]
  maxSubclasses?: number
  onChange: (value: string) => void
  onSubclassesChange: (value: string[]) => void
}

/** 阿卡姆职阶辨识色（领域常量，与卡面职阶色一致，非主题 token） */
const CLASS_COLORS: Record<string, string> = {
  守护者: '#316BCF',
  探求者: '#D4A635',
  流浪者: '#378E31',
  潜修者: '#6B2D75',
  生存者: '#C73E3A',
  中立: '#A0A0A0',
  弱点: '#5c5c5c',
  多职阶: '#E5A53A',
}

const MAIN_CLASSES: { value: string; labelKey: string; emoji: string }[] = [
  { value: '守护者', labelKey: 'guardian', emoji: '🛡️' },
  { value: '探求者', labelKey: 'seeker', emoji: '🔍' },
  { value: '流浪者', labelKey: 'rogue', emoji: '🚶' },
  { value: '潜修者', labelKey: 'mystic', emoji: '🧘' },
  { value: '生存者', labelKey: 'survivor', emoji: '🏕️' },
  { value: '中立', labelKey: 'neutral', emoji: '⚪' },
  { value: '弱点', labelKey: 'weakness', emoji: '⚫' },
  { value: '多职阶', labelKey: 'multiclass', emoji: '🌈' },
]

/** 可作为子职阶的五大主职阶 */
const SUBCLASS_POOL = MAIN_CLASSES.filter(
  (c) => !['中立', '弱点', '多职阶'].includes(c.value),
)

function classButtonStyle(color: string, selected: boolean): React.CSSProperties {
  return {
    display: 'inline-flex',
    alignItems: 'center',
    justifyContent: 'center',
    gap: 4,
    width: 104,
    padding: '5px 8px',
    borderRadius: 3,
    fontSize: 12,
    cursor: 'pointer',
    background: selected ? color : 'var(--ak-bg-elevated)',
    color: selected ? '#fff' : 'var(--ak-text-secondary)',
    border: `1px solid ${selected ? color : 'var(--ak-border)'}`,
    borderLeft: `3px solid ${color}`,
    transition: 'all 0.15s ease',
  }
}

export default function ClassSelector({
  value,
  subclasses,
  maxSubclasses = 3,
  onChange,
  onSubclassesChange,
}: Props) {
  const { t } = useTranslation()

  const selectClass = (v: string) => {
    onChange(v)
    // 离开多职阶时清空子职阶（对等旧逻辑）
    if (v !== '多职阶') onSubclassesChange([])
  }

  const toggleSubclass = (v: string) => {
    const idx = subclasses.indexOf(v)
    if (idx >= 0) {
      onSubclassesChange(subclasses.filter((s) => s !== v))
    } else if (subclasses.length < maxSubclasses) {
      onSubclassesChange([...subclasses, v])
    }
  }

  const label = (key: string) => t(`cardEditor.classSelector.${key}`, key)

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 10 }}>
      <div style={{ display: 'flex', flexWrap: 'wrap', gap: 6 }}>
        {MAIN_CLASSES.map((cls) => (
          <button
            key={cls.value}
            type="button"
            style={classButtonStyle(CLASS_COLORS[cls.value], value === cls.value)}
            onClick={() => selectClass(cls.value)}
          >
            <span>{cls.emoji}</span>
            <span>{label(cls.labelKey)}</span>
          </button>
        ))}
      </div>
      {value === '多职阶' && (
        <div
          style={{
            padding: 10,
            borderRadius: 3,
            border: '1px solid var(--ak-border)',
            background: 'var(--ak-bg-panel)',
          }}
        >
          <div style={{ fontSize: 12, color: 'var(--ak-text-secondary)', marginBottom: 6 }}>
            {t('cardEditor.classSelector.selectedSubclasses', '已选子职阶')}
          </div>
          <div style={{ display: 'flex', gap: 6, marginBottom: 10 }}>
            {Array.from({ length: maxSubclasses }, (_, i) => {
              const sub = subclasses[i]
              const color = sub ? CLASS_COLORS[sub] : undefined
              return (
                <div
                  key={i}
                  onClick={() => sub && toggleSubclass(sub)}
                  title={sub ? t('cardEditor.classSelector.removeHint', '点击移除') : undefined}
                  style={{
                    flex: 1,
                    minHeight: 32,
                    display: 'flex',
                    alignItems: 'center',
                    justifyContent: 'center',
                    gap: 4,
                    borderRadius: 3,
                    fontSize: 12,
                    cursor: sub ? 'pointer' : 'default',
                    border: sub ? `1px solid ${color}` : '1px dashed var(--ak-border)',
                    background: sub ? color : 'transparent',
                    color: sub ? '#fff' : 'var(--ak-text-secondary)',
                  }}
                >
                  <span style={{ opacity: 0.7 }}>{i + 1}</span>
                  {sub && (
                    <span>{label(MAIN_CLASSES.find((c) => c.value === sub)?.labelKey ?? sub)}</span>
                  )}
                </div>
              )
            })}
          </div>
          <div style={{ fontSize: 12, color: 'var(--ak-text-secondary)', marginBottom: 6 }}>
            {t('cardEditor.classSelector.selectSubclasses', '选择子职阶')}
          </div>
          <div style={{ display: 'flex', flexWrap: 'wrap', gap: 6 }}>
            {SUBCLASS_POOL.map((cls) => {
              const selected = subclasses.includes(cls.value)
              const full = !selected && subclasses.length >= maxSubclasses
              return (
                <button
                  key={cls.value}
                  type="button"
                  disabled={full}
                  style={{
                    ...classButtonStyle(CLASS_COLORS[cls.value], selected),
                    opacity: full ? 0.45 : 1,
                    cursor: full ? 'not-allowed' : 'pointer',
                  }}
                  onClick={() => toggleSubclass(cls.value)}
                >
                  {label(cls.labelKey)}
                </button>
              )
            })}
          </div>
        </div>
      )}
    </div>
  )
}
