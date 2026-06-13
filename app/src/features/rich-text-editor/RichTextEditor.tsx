// 正文富文本编辑器：工具栏 + 等宽 textarea（标签语法直接可见，对等旧 BodyRichTextEditor）
import { useState } from 'react'
import { Input } from 'antd'
import { IBLOCK_ICONS_EN, IBLOCK_ICONS_ZH, WRAP_TAGS, type WrapTagType } from './constants'
import EditorToolbar from './EditorToolbar'
import { FlavorModal, IblockModal, SizeModal } from './TagModals'
import { useInsert } from './useInsert'
import { useTranslation } from 'react-i18next'

interface Props {
  value: string
  rows?: number
  /** 卡牌语言（en 时关键词/iblock 用英文值） */
  language?: string
  onChange: (value: string) => void
}

type ModalKind = 'flavor' | 'iblock' | 'size' | null

export default function RichTextEditor({ value, rows = 10, language, onChange }: Props) {
  const { t } = useTranslation()
  const { ref, insertText, wrapSelection } = useInsert(onChange)
  const [modal, setModal] = useState<ModalKind>(null)
  const isEnglish = language === 'en'

  const iblockOptions = (isEnglish ? IBLOCK_ICONS_EN : IBLOCK_ICONS_ZH).map((i) => ({
    value: i.value,
    label: t(`bodyRichTextEditor.iconLabels.${i.labelKey}`, i.labelKey),
  }))

  const wrap = (type: WrapTagType) => {
    const tag = WRAP_TAGS[type]
    wrapSelection(tag.before, tag.after)
  }

  return (
    <div
      style={{
        border: '1px solid var(--ak-border)',
        borderRadius: 3,
        background: 'var(--ak-bg-panel)',
      }}
    >
      <EditorToolbar
        isEnglish={isEnglish}
        onWrap={wrap}
        onInsert={insertText}
        onOpenFlavor={() => setModal('flavor')}
        onOpenIblock={() => setModal('iblock')}
        onOpenSize={() => setModal('size')}
      />
      <Input.TextArea
        ref={(node) => {
          ref.current = node?.resizableTextArea?.textArea ?? null
        }}
        value={value}
        rows={rows}
        variant="borderless"
        style={{ fontFamily: 'var(--ak-font-mono)', fontSize: 13 }}
        onChange={(e) => onChange(e.target.value)}
      />
      <FlavorModal
        open={modal === 'flavor'}
        onSubmit={(before, after) => {
          wrapSelection(before, after)
          setModal(null)
        }}
        onCancel={() => setModal(null)}
      />
      <IblockModal
        open={modal === 'iblock'}
        iconOptions={iblockOptions}
        onSubmit={(before, after) => {
          wrapSelection(before, after)
          setModal(null)
        }}
        onCancel={() => setModal(null)}
      />
      <SizeModal
        open={modal === 'size'}
        onSubmit={(text) => {
          insertText(text)
          setModal(null)
        }}
        onCancel={() => setModal(null)}
      />
    </div>
  )
}
