// 命名弹窗（新建文件夹/新建卡牌/重命名共用）；新建卡牌时附带卡型选择
import { useEffect, useState } from 'react'
import { Input, Modal, Select } from 'antd'
import { useTranslation } from 'react-i18next'

export type NameModalKind = 'newFolder' | 'newCard' | 'rename'

interface TypeOption {
  label?: string
  value: string
  disabled?: boolean
}

interface Props {
  kind: NameModalKind | null
  title: string
  initialValue: string
  /** 新建卡牌时的可选卡型；为空则不显示卡型选择 */
  cardTypeOptions?: TypeOption[]
  /** 新建卡牌的默认卡型 */
  defaultCardType?: string
  onSubmit: (name: string, cardType?: string) => void
  onCancel: () => void
}

export default function NameModal({
  kind,
  title,
  initialValue,
  cardTypeOptions,
  defaultCardType = '技能卡',
  onSubmit,
  onCancel,
}: Props) {
  const { t } = useTranslation()
  const [value, setValue] = useState(initialValue)
  const [cardType, setCardType] = useState(defaultCardType)
  // 仅新建卡牌且提供了卡型选项时显示卡型下拉
  const showType = kind === 'newCard' && !!cardTypeOptions?.length

  // 每次打开重置输入与卡型
  useEffect(() => {
    if (kind !== null) {
      setValue(initialValue)
      setCardType(defaultCardType)
    }
  }, [kind, initialValue, defaultCardType])

  const submit = () => {
    if (value.trim()) onSubmit(value.trim(), showType ? cardType : undefined)
  }

  return (
    <Modal open={kind !== null} title={title} onOk={submit} onCancel={onCancel} width={380}>
      {showType && (
        <Select
          value={cardType}
          options={cardTypeOptions}
          onChange={setCardType}
          showSearch
          placeholder={t('cardEditor.cardType', '卡牌类型')}
          style={{ width: '100%', marginBottom: 8 }}
        />
      )}
      <Input
        value={value}
        onChange={(e) => setValue(e.target.value)}
        onPressEnter={submit}
        autoFocus
      />
    </Modal>
  )
}
