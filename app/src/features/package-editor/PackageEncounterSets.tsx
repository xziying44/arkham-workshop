// 内容包遭遇组集管理：添加/删除/上下移调序（order 字段决定编号时的遭遇组顺序）
import { useState } from 'react'
import { Button, Empty, Flex, Input, List } from 'antd'
import { ArrowDownOutlined, ArrowUpOutlined, DeleteOutlined, PlusOutlined } from '@ant-design/icons'
import { useTranslation } from 'react-i18next'
import { genCode } from './usePackages'
import type { EncounterSet, PackageFile } from './types'

interface Props {
  pkg: PackageFile
  onChange: (pkg: PackageFile) => void
}

export default function PackageEncounterSets({ pkg, onChange }: Props) {
  const { t } = useTranslation()
  const [name, setName] = useState('')
  const sets = pkg.encounter_sets ?? []

  /** 写回并按当前数组次序重写 order（0,1,2…），保证编号顺序与展示一致 */
  const commit = (next: EncounterSet[]) =>
    onChange({ ...pkg, encounter_sets: next.map((s, i) => ({ ...s, order: i })) })

  const add = () => {
    const trimmed = name.trim()
    if (!trimmed || sets.some((s) => s.name === trimmed)) return
    commit([...sets, { code: genCode(), name: trimmed, order: sets.length }])
    setName('')
  }

  const remove = (code: string) => commit(sets.filter((s) => s.code !== code))

  const move = (index: number, delta: number) => {
    const target = index + delta
    if (target < 0 || target >= sets.length) return
    const next = [...sets]
    ;[next[index], next[target]] = [next[target], next[index]]
    commit(next)
  }

  return (
    <Flex vertical gap={12} style={{ height: '100%' }}>
      <Flex gap={8}>
        <Input
          value={name}
          onChange={(e) => setName(e.target.value)}
          onPressEnter={add}
          placeholder={t('contentPackage.editor.fields.name', '遭遇组名称')}
        />
        <Button icon={<PlusOutlined />} onClick={add}>
          {t('contentPackage.actions.create', '添加')}
        </Button>
      </Flex>
      {sets.length ? (
        <List
          size="small"
          dataSource={sets}
          style={{ overflow: 'auto' }}
          renderItem={(set, index) => (
            <List.Item
              actions={[
                <Button
                  key="up"
                  size="small"
                  type="text"
                  icon={<ArrowUpOutlined />}
                  disabled={index === 0}
                  onClick={() => move(index, -1)}
                />,
                <Button
                  key="down"
                  size="small"
                  type="text"
                  icon={<ArrowDownOutlined />}
                  disabled={index === sets.length - 1}
                  onClick={() => move(index, 1)}
                />,
                <Button
                  key="del"
                  size="small"
                  type="text"
                  danger
                  icon={<DeleteOutlined />}
                  onClick={() => remove(set.code)}
                />,
              ]}
            >
              <span style={{ fontSize: 13 }}>
                {index + 1}. {set.name}
              </span>
            </List.Item>
          )}
        />
      ) : (
        <Empty description={t('contentPackage.encounters.empty.title', '还没有遭遇组')} />
      )}
    </Flex>
  )
}
