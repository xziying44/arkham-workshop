// 绑定卡牌字段：从工作区文件树选取单张 .card（对等旧 BindCardField + CardFileBrowser 简化为 TreeSelect）
import { Button, Space, TreeSelect, Typography } from 'antd'
import { useTranslation } from 'react-i18next'
import type { FileNode } from '../../../shared/api/types'
import { useWorkspaceStore } from '../../../shared/store/workspace'

interface Props {
  path: string
  label?: string
  /** 未绑定时的占位文案（由调用方按场景传入，对等旧组件 noneText） */
  placeholder?: string
  clearText?: string
  onChange: (path: string) => void
}

interface TreeOption {
  title: string
  value: string
  selectable: boolean
  children?: TreeOption[]
}

/** 文件树 → TreeSelect 选项：目录可展开不可选，.card 可选，其余文件剔除 */
function toOptions(node: FileNode): TreeOption | null {
  if (node.is_dir) {
    const children = (node.children ?? [])
      .map(toOptions)
      .filter((c): c is TreeOption => c !== null)
    if (children.length === 0) return null
    return { title: node.name, value: node.path, selectable: false, children }
  }
  if (!node.name.endsWith('.card')) return null
  return { title: node.name, value: node.path, selectable: true }
}

export default function BindCardField({ path, label, placeholder, clearText, onChange }: Props) {
  const { t } = useTranslation()
  const tree = useWorkspaceStore((s) => s.tree)
  const root = tree ? toOptions(tree) : null
  // 根节点本身不作为选项，直接展开其子级
  const options = root?.children ?? []

  return (
    <Space direction="vertical" size={4} style={{ width: '100%' }}>
      {label && (
        <Typography.Text type="secondary" style={{ fontSize: 12 }}>
          {label}
        </Typography.Text>
      )}
      <Space.Compact style={{ width: '100%' }}>
        <TreeSelect
          value={path || undefined}
          treeData={options}
          placeholder={placeholder ?? t('common.none', '无')}
          showSearch
          treeNodeFilterProp="title"
          style={{ flex: 1 }}
          onChange={(v) => onChange(v ?? '')}
        />
        {path && (
          <Button danger onClick={() => onChange('')}>
            {clearText ?? t('common.clear', '清除')}
          </Button>
        )}
      </Space.Compact>
    </Space>
  )
}
