// 内容包卡牌管理：列出已收录卡 + 从工作区卡牌中添加（多选，去重）
import { useState } from 'react'
import { Button, Empty, Flex, List, Modal, Transfer } from 'antd'
import { DeleteOutlined, PlusOutlined } from '@ant-design/icons'
import { useTranslation } from 'react-i18next'
import type { ContentFile, PackageCard, PackageFile } from './types'

interface Props {
  pkg: PackageFile
  cards: ContentFile[]
  onChange: (pkg: PackageFile) => void
}

export default function PackageCards({ pkg, cards, onChange }: Props) {
  const { t } = useTranslation()
  const [pickerOpen, setPickerOpen] = useState(false)
  const included = pkg.cards ?? []
  const [targetKeys, setTargetKeys] = useState<string[]>([])

  const openPicker = () => {
    setTargetKeys(included.map((c) => c.filename))
    setPickerOpen(true)
  }

  const confirmPicker = () => {
    // 保留已收录卡的附加属性，新增卡只存 filename
    const next: PackageCard[] = targetKeys.map(
      (path) => included.find((c) => c.filename === path) ?? { filename: path },
    )
    onChange({ ...pkg, cards: next })
    setPickerOpen(false)
  }

  const remove = (filename: string) =>
    onChange({ ...pkg, cards: included.filter((c) => c.filename !== filename) })

  const cardName = (filename: string) =>
    cards.find((c) => c.path === filename)?.name ?? filename.split('/').pop()?.replace(/\.card$/, '') ?? filename

  return (
    <Flex vertical gap={12} style={{ height: '100%' }}>
      <Flex justify="space-between" align="center">
        <span style={{ fontSize: 13, color: 'var(--ak-text-secondary)' }}>
          {included.length} {t('contentPackage.cards.unit', '张')}
        </span>
        <Button size="small" icon={<PlusOutlined />} onClick={openPicker}>
          {t('contentPackage.cards.actions.addCard', '添加卡牌')}
        </Button>
      </Flex>
      {included.length ? (
        <List
          size="small"
          dataSource={included}
          style={{ overflow: 'auto' }}
          renderItem={(card) => (
            <List.Item
              actions={[
                <Button
                  key="del"
                  size="small"
                  type="text"
                  danger
                  icon={<DeleteOutlined />}
                  onClick={() => remove(card.filename)}
                />,
              ]}
            >
              <List.Item.Meta
                title={<span style={{ fontSize: 13 }}>🎯 {cardName(card.filename)}</span>}
                description={<span style={{ fontSize: 11 }}>{card.filename}</span>}
              />
            </List.Item>
          )}
        />
      ) : (
        <Empty description={t('contentPackage.cards.empty.title', '还没有添加卡牌')} />
      )}

      <Modal
        open={pickerOpen}
        title={t('contentPackage.cards.dialog.title', '添加卡牌')}
        onOk={confirmPicker}
        onCancel={() => setPickerOpen(false)}
        width={640}
        okText={t('contentPackage.actions.save', '确定')}
        cancelText={t('contentPackage.actions.cancel', '取消')}
      >
        <Transfer
          dataSource={cards.map((c) => ({ key: c.path, title: c.name, description: c.path }))}
          targetKeys={targetKeys}
          onChange={(keys) => setTargetKeys(keys as string[])}
          render={(item) => item.title}
          showSearch
          // 分页渲染：工作区可达数千张卡，避免一次性渲染全部 DOM 项卡死
          pagination={{ pageSize: 50 }}
          filterOption={(kw, item) =>
            item.title.toLowerCase().includes(kw.toLowerCase()) ||
            (item.description ?? '').toLowerCase().includes(kw.toLowerCase())
          }
          listStyle={{ width: 280, height: 380 }}
          locale={{ itemUnit: '', itemsUnit: '' }}
        />
      </Modal>
    </Flex>
  )
}
