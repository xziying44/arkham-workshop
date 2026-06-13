// 单语言文本映射表：键由系统定义，仅编辑显示文本
import { Table, Input } from 'antd'
import { useTranslation } from 'react-i18next'
import type { LanguageEntry } from '../../shared/api/language'

interface Props {
  entry: LanguageEntry
  onChange: (texts: Record<string, string>) => void
}

export default function TextTable({ entry, onChange }: Props) {
  const { t } = useTranslation()
  const rows = Object.entries(entry.texts).map(([key, value]) => ({ key, value }))

  return (
    <Table
      size="small"
      pagination={false}
      scroll={{ y: 320 }}
      dataSource={rows}
      columns={[
        { title: t('languageConfig.texts.headers.key'), dataIndex: 'key', width: 200 },
        {
          title: t('languageConfig.texts.headers.value'),
          dataIndex: 'value',
          render: (value: string, row) => (
            <Input
              value={value}
              onChange={(e) => onChange({ ...entry.texts, [row.key]: e.target.value })}
            />
          ),
        },
      ]}
    />
  )
}
