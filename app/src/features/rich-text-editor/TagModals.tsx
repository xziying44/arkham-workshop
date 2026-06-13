// flavor / iblock / size 标签配置弹窗
import { useState } from 'react'
import { Form, InputNumber, Modal, Select, Switch } from 'antd'
import { useTranslation } from 'react-i18next'
import { DEFAULT_FLAVOR, DEFAULT_IBLOCK } from './constants'

interface FlavorModalProps {
  open: boolean
  onSubmit: (before: string, after: string) => void
  onCancel: () => void
}

export function FlavorModal({ open, onSubmit, onCancel }: FlavorModalProps) {
  const { t } = useTranslation()
  const [cfg, setCfg] = useState({ ...DEFAULT_FLAVOR })

  const submit = () => {
    const attrs = `align="${cfg.align}" flex="${cfg.flex}" padding="${cfg.padding}" quote="${cfg.quote}"`
    onSubmit(`<flavor ${attrs}>`, '</flavor>')
    setCfg({ ...DEFAULT_FLAVOR })
  }

  return (
    <Modal
      open={open}
      title={t('bodyRichTextEditor.flavorTag', '风味文本')}
      onOk={submit}
      onCancel={onCancel}
      width={380}
    >
      <Form layout="vertical" size="small">
        <Form.Item label={t('bodyRichTextEditor.flavorAlign', '对齐')}>
          <Select
            value={cfg.align}
            options={['left', 'center', 'right'].map((v) => ({ value: v, label: v }))}
            onChange={(v) => setCfg({ ...cfg, align: v })}
          />
        </Form.Item>
        <Form.Item label="padding">
          <InputNumber
            value={cfg.padding}
            min={0}
            style={{ width: '100%' }}
            onChange={(v) => setCfg({ ...cfg, padding: v ?? 0 })}
          />
        </Form.Item>
        <Form.Item label={t('bodyRichTextEditor.flavorQuote', '引号装饰')}>
          <Switch checked={cfg.quote} onChange={(v) => setCfg({ ...cfg, quote: v })} />
        </Form.Item>
        <Form.Item label="flex">
          <Switch checked={cfg.flex} onChange={(v) => setCfg({ ...cfg, flex: v })} />
        </Form.Item>
      </Form>
    </Modal>
  )
}

interface IblockModalProps {
  open: boolean
  iconOptions: { value: string; label: string }[]
  onSubmit: (before: string, after: string) => void
  onCancel: () => void
}

export function IblockModal({ open, iconOptions, onSubmit, onCancel }: IblockModalProps) {
  const { t } = useTranslation()
  const [cfg, setCfg] = useState({ ...DEFAULT_IBLOCK })

  const submit = () => {
    const icon = cfg.icon || iconOptions[0]?.value || ''
    const gap = Math.min(200, Math.max(0, Math.round(cfg.gap)))
    onSubmit(`<iblock icon="${icon}" gap="${gap}">`, '</iblock>')
    setCfg({ ...DEFAULT_IBLOCK })
  }

  return (
    <Modal
      open={open}
      title={t('bodyRichTextEditor.iblockTag', '图标块')}
      onOk={submit}
      onCancel={onCancel}
      width={380}
    >
      <Form layout="vertical" size="small">
        <Form.Item label={t('bodyRichTextEditor.iblockIcon', '图标')}>
          <Select
            showSearch
            value={cfg.icon || iconOptions[0]?.value}
            options={iconOptions}
            onChange={(v) => setCfg({ ...cfg, icon: v })}
          />
        </Form.Item>
        <Form.Item label={t('bodyRichTextEditor.iblockGap', '间距')}>
          <InputNumber
            value={cfg.gap}
            min={0}
            max={200}
            style={{ width: '100%' }}
            onChange={(v) => setCfg({ ...cfg, gap: v ?? 0 })}
          />
        </Form.Item>
      </Form>
    </Modal>
  )
}

interface SizeModalProps {
  open: boolean
  onSubmit: (text: string) => void
  onCancel: () => void
}

export function SizeModal({ open, onSubmit, onCancel }: SizeModalProps) {
  const { t } = useTranslation()
  const [size, setSize] = useState(2)

  return (
    <Modal
      open={open}
      title={t('bodyRichTextEditor.sizeTag', '字号调整')}
      onOk={() => {
        onSubmit(`<size "${size}">`)
        setSize(2)
      }}
      onCancel={onCancel}
      width={320}
    >
      <InputNumber
        value={size}
        style={{ width: '100%' }}
        onChange={(v) => setSize(v ?? 2)}
      />
    </Modal>
  )
}
