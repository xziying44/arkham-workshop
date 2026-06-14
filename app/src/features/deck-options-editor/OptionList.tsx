// 选项列表：渲染 OptionCard + 底部「添加选项」；空态提示
import { Button, Empty } from 'antd'
import { PlusOutlined } from '@ant-design/icons'
import { useTranslation } from 'react-i18next'
import type { DeckOption } from './deckOptions'
import { addOption, moveOption, patchOption, removeOption } from './deckOptions'
import OptionCard from './OptionCard'

interface Props {
  options: DeckOption[]
  onChange: (next: DeckOption[]) => void
}

export default function OptionList({ options, onChange }: Props) {
  const { t } = useTranslation()
  return (
    <div>
      {options.length === 0 && <Empty description={t('deckOptionEditor.noOptions')} />}
      {options.map((opt, idx) => (
        <OptionCard
          key={idx}
          option={opt}
          index={idx}
          total={options.length}
          onPatch={(patch) => onChange(patchOption(options, idx, patch))}
          onRemove={() => onChange(removeOption(options, idx))}
          onMove={(dir) => onChange(moveOption(options, idx, dir))}
        />
      ))}
      <Button type="dashed" icon={<PlusOutlined />} block onClick={() => onChange(addOption(options))}>
        {t('deckOptionEditor.addOption')}
      </Button>
    </div>
  )
}
