// 编辑器工具栏：格式/快捷标签/图标网格/关键词/弹窗标签
import { Button, Divider, Dropdown, Popover, Space, Tooltip } from 'antd'
import {
  AlignCenterOutlined,
  AlignRightOutlined,
  BoldOutlined,
  ColumnHeightOutlined,
  ItalicOutlined,
  LineOutlined,
  MinusOutlined,
  SmileOutlined,
  TagOutlined,
  UserOutlined,
} from '@ant-design/icons'
import { useTranslation } from 'react-i18next'
import { ICON_LIST, KEYWORDS_EN, KEYWORDS_ZH, type WrapTagType } from './constants'

interface Props {
  isEnglish: boolean
  onWrap: (type: WrapTagType) => void
  onInsert: (text: string) => void
  onOpenFlavor: () => void
  onOpenIblock: () => void
  onOpenSize: () => void
}

export default function EditorToolbar({
  isEnglish,
  onWrap,
  onInsert,
  onOpenFlavor,
  onOpenIblock,
  onOpenSize,
}: Props) {
  const { t } = useTranslation()
  const keywords = isEnglish ? KEYWORDS_EN : KEYWORDS_ZH

  const wrapButtons: { type: WrapTagType; icon: React.ReactNode; tipKey: string }[] = [
    { type: 'bold', icon: <BoldOutlined />, tipKey: 'bold' },
    { type: 'trait', icon: <TagOutlined />, tipKey: 'trait' },
    { type: 'italic', icon: <ItalicOutlined />, tipKey: 'italic' },
    { type: 'center', icon: <AlignCenterOutlined />, tipKey: 'center' },
    { type: 'right', icon: <AlignRightOutlined />, tipKey: 'right' },
  ]

  const quickInserts: { text: string; icon: React.ReactNode; tipKey: string }[] = [
    { text: '<hr>', icon: <MinusOutlined />, tipKey: 'hr' },
    { text: '<nbsp>', icon: <LineOutlined />, tipKey: 'nbsp' },
    { text: '<fullname>', icon: <UserOutlined />, tipKey: 'fullname' },
    { text: '<upg>', icon: <ColumnHeightOutlined />, tipKey: 'upgrade' },
  ]

  return (
    <Space
      size={4}
      wrap
      style={{
        padding: '6px 8px',
        borderBottom: '1px solid var(--ak-border-subtle)',
        width: '100%',
      }}
    >
      {wrapButtons.map((b) => (
        <Tooltip key={b.type} title={t(`bodyRichTextEditor.tags.${b.tipKey}`, b.tipKey)}>
          <Button size="small" type="text" icon={b.icon} onClick={() => onWrap(b.type)} />
        </Tooltip>
      ))}
      <Divider type="vertical" />
      {quickInserts.map((q) => (
        <Tooltip key={q.text} title={t(`bodyRichTextEditor.tags.${q.tipKey}`, q.text)}>
          <Button size="small" type="text" icon={q.icon} onClick={() => onInsert(q.text)} />
        </Tooltip>
      ))}
      <Button size="small" type="text" onClick={onOpenSize}>
        {t('bodyRichTextEditor.sizeTag', '字号')}
      </Button>
      <Divider type="vertical" />
      <Popover
        trigger="click"
        content={
          <div
            style={{
              display: 'grid',
              gridTemplateColumns: 'repeat(5, 1fr)',
              gap: 4,
              maxWidth: 320,
            }}
          >
            {ICON_LIST.map((icon) => (
              <Button
                key={icon.key}
                size="small"
                type="text"
                onClick={() => onInsert(icon.emoji)}
                title={t(`bodyRichTextEditor.iconLabels.${icon.key}`, icon.key)}
              >
                {icon.emoji}
              </Button>
            ))}
          </div>
        }
      >
        <Button size="small" type="text" icon={<SmileOutlined />}>
          {t('bodyRichTextEditor.icons', '图标')}
        </Button>
      </Popover>
      <Dropdown
        menu={{
          items: keywords.map((k) => ({
            key: k.value,
            label: `${t(`bodyRichTextEditor.keywordLabels.${k.labelKey}`, k.labelKey)} ${k.value}`,
          })),
          onClick: ({ key }) => onInsert(key),
        }}
      >
        <Button size="small" type="text">
          {t('bodyRichTextEditor.keywords', '关键词')}
        </Button>
      </Dropdown>
      <Button size="small" type="text" onClick={onOpenFlavor}>
        {t('bodyRichTextEditor.flavorTag', '风味')}
      </Button>
      <Button size="small" type="text" onClick={onOpenIblock}>
        {t('bodyRichTextEditor.iblockTag', '图标块')}
      </Button>
    </Space>
  )
}
