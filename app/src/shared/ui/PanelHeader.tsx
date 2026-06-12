// 面板标题栏：三栏编辑器统一样式（衬线小标题 + 右侧操作区）
import type { ReactNode } from 'react'
import { Flex } from 'antd'

interface Props {
  title: ReactNode
  extra?: ReactNode
}

export default function PanelHeader({ title, extra }: Props) {
  return (
    <Flex
      justify="space-between"
      align="center"
      style={{
        padding: '8px 12px',
        borderBottom: '1px solid var(--ak-border-subtle)',
        flexShrink: 0,
      }}
    >
      <span
        className="ak-display"
        style={{
          fontSize: 13,
          color: 'var(--ak-text-secondary)',
          letterSpacing: '0.08em',
        }}
      >
        {title}
      </span>
      <span>{extra}</span>
    </Flex>
  )
}
