// 面板标题栏：三栏编辑器统一样式（衬线小标题 + 右侧操作区）
import type { ReactNode } from 'react'
import { Flex } from 'antd'
import { useIsMobile } from '../hooks/useIsMobile'

interface Props {
  title: ReactNode
  extra?: ReactNode
}

const titleStyle: React.CSSProperties = {
  fontSize: 13,
  color: 'var(--ak-text-secondary)',
  letterSpacing: '0.08em',
}

export default function PanelHeader({ title, extra }: Props) {
  const isMobile = useIsMobile()

  // 移动端：纵向堆叠，标题独占整行（长路径不再被工具条挤成竖排），操作区移到下一行
  if (isMobile) {
    return (
      <Flex
        vertical
        gap={8}
        style={{
          padding: '8px 12px',
          borderBottom: '1px solid var(--ak-border-subtle)',
          flexShrink: 0,
        }}
      >
        <span className="ak-display" style={{ ...titleStyle, minWidth: 0, overflow: 'hidden' }}>
          {title}
        </span>
        {extra && <span>{extra}</span>}
      </Flex>
    )
  }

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
      <span className="ak-display" style={titleStyle}>
        {title}
      </span>
      <span>{extra}</span>
    </Flex>
  )
}
