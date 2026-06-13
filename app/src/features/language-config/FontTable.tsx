// 单语言字体设置表：每个字体类别可选字体名、字号百分比、垂直偏移
import { Table, Select, InputNumber } from 'antd'
import { useTranslation } from 'react-i18next'
import type { FontCategory, FontSetting, LanguageEntry } from '../../shared/api/language'
import { FONT_CATEGORIES } from './useLanguageConfig'

interface Props {
  entry: LanguageEntry
  fonts: string[]
  onChange: (fonts: LanguageEntry['fonts']) => void
}

export default function FontTable({ entry, fonts, onChange }: Props) {
  const { t } = useTranslation()

  const patch = (cat: FontCategory, p: Partial<FontSetting>) => {
    onChange({ ...entry.fonts, [cat]: { ...entry.fonts[cat], ...p } })
  }

  const rows = FONT_CATEGORIES.map((cat) => ({ key: cat, cat, ...entry.fonts[cat] }))
  const fontOptions = fonts.map((f) => ({ label: f, value: f }))

  return (
    <Table
      size="small"
      pagination={false}
      dataSource={rows}
      columns={[
        {
          title: t('languageConfig.fonts.headers.category'),
          dataIndex: 'cat',
          width: 120,
          render: (cat: FontCategory) => t(`languageConfig.fonts.categories.${cat}`),
        },
        {
          title: t('languageConfig.fonts.headers.name'),
          dataIndex: 'name',
          render: (name: string, row) => (
            <Select
              showSearch
              allowClear
              style={{ width: '100%' }}
              value={name || undefined}
              options={fontOptions}
              // 允许填入未在列表中的自定义字体名
              onChange={(v) => patch(row.cat, { name: v ?? '' })}
            />
          ),
        },
        {
          title: t('languageConfig.fonts.headers.size'),
          dataIndex: 'size_percent',
          width: 120,
          render: (v: number, row) => (
            <InputNumber
              step={0.05}
              min={0.1}
              value={v}
              onChange={(n) => patch(row.cat, { size_percent: n ?? 1 })}
            />
          ),
        },
        {
          title: t('languageConfig.fonts.headers.offset'),
          dataIndex: 'vertical_offset',
          width: 120,
          render: (v: number, row) => (
            <InputNumber
              value={v}
              onChange={(n) => patch(row.cat, { vertical_offset: n ?? 0 })}
            />
          ),
        },
      ]}
    />
  )
}
