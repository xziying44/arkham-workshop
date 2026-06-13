// 布局编辑入口按钮：从 store 取图片与布局，Modal 内挂编辑器，写回 picture_layout
import { useState } from 'react'
import { Button, Modal } from 'antd'
import { LayoutOutlined } from '@ant-design/icons'
import { useTranslation } from 'react-i18next'
import { useWorkspaceStore } from '../../shared/store/workspace'
import IllustrationLayoutEditor from './IllustrationLayoutEditor'
import type { PictureLayout } from './types'

export default function LayoutModalButton() {
  const { t } = useTranslation()
  const [open, setOpen] = useState(false)
  const cardData = useWorkspaceStore((s) => s.cardData)
  const updateCard = useWorkspaceStore((s) => s.updateCard)

  const imageSrc = cardData?.picture_base64 as string | undefined
  if (!imageSrc) return null

  return (
    <>
      <Button icon={<LayoutOutlined />} onClick={() => setOpen(true)} style={{ marginLeft: 8 }}>
        {t('cardEditor.illustrationLayout.title', '插画布局')}
      </Button>
      <Modal
        open={open}
        title={t('cardEditor.illustrationLayout.title', '插画布局')}
        footer={null}
        width={860}
        onCancel={() => setOpen(false)}
        destroyOnHidden
      >
        <IllustrationLayoutEditor
          imageSrc={imageSrc}
          layout={cardData?.picture_layout as Partial<PictureLayout> | undefined}
          cardType={cardData?.type as string | undefined}
          onChange={(layout) => updateCard({ picture_layout: layout })}
        />
      </Modal>
    </>
  )
}
