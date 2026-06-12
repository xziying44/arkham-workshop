// 命名弹窗（新建文件夹/新建卡牌/重命名共用）
import { useEffect, useState } from 'react'
import { Input, Modal } from 'antd'

export type NameModalKind = 'newFolder' | 'newCard' | 'rename'

interface Props {
  kind: NameModalKind | null
  title: string
  initialValue: string
  onSubmit: (name: string) => void
  onCancel: () => void
}

export default function NameModal({ kind, title, initialValue, onSubmit, onCancel }: Props) {
  const [value, setValue] = useState(initialValue)

  // 每次打开重置输入
  useEffect(() => {
    if (kind !== null) setValue(initialValue)
  }, [kind, initialValue])

  const submit = () => {
    if (value.trim()) onSubmit(value.trim())
  }

  return (
    <Modal open={kind !== null} title={title} onOk={submit} onCancel={onCancel} width={380}>
      <Input
        value={value}
        onChange={(e) => setValue(e.target.value)}
        onPressEnter={submit}
        autoFocus
      />
    </Modal>
  )
}
