// 字段标签 + 信息图标气泡：把平铺的 helpText 收进 Popover（短提示与多行格式说明通吃）
import type { ReactNode } from 'react'
import { Popover } from 'antd'
import { QuestionCircleOutlined } from '@ant-design/icons'

interface Props {
  label: ReactNode
  help?: string
}

export default function FieldHelp({ label, help }: Props) {
  if (!help) return <>{label}</>
  return (
    <span style={{ display: 'inline-flex', alignItems: 'center', gap: 4 }}>
      {label}
      <Popover
        trigger={['hover', 'click']}
        content={<div style={{ maxWidth: 280, whiteSpace: 'pre-wrap', fontSize: 12 }}>{help}</div>}
      >
        <QuestionCircleOutlined
          style={{ color: 'var(--ak-text-secondary)', cursor: 'help', fontSize: 13 }}
        />
      </Popover>
    </span>
  )
}
