// V1→V2 双面卡转换：确认弹窗 + 按正面类型自动设默认背面（对等旧 convertToVersion2）
import { useState } from 'react'
import { Alert, App as AntApp, Button, Modal, Typography } from 'antd'
import { SwapOutlined } from '@ant-design/icons'
import { useTranslation } from 'react-i18next'
import { getDefaultBackType } from '../../config/cardTypeConfigs'
import { useWorkspaceStore, type CardData } from '../../shared/store/workspace'

export default function ConvertToV2Button() {
  const { t } = useTranslation()
  const { message } = AntApp.useApp()
  const [open, setOpen] = useState(false)
  const cardData = useWorkspaceStore((s) => s.cardData)
  const updateCard = useWorkspaceStore((s) => s.updateCard)
  const setSide = useWorkspaceStore((s) => s.setSide)

  if (!cardData || cardData.version === '2.0') return null

  const cardType = String(cardData.type ?? '')
  const cardName = String(cardData.name ?? '')
  const backConfig = getDefaultBackType(cardType)

  const convert = () => {
    if (!cardType || !cardName) {
      message.warning(t('cardEditor.panel.needCardNameAndType', '请先填写卡牌名称和类型'))
      return
    }
    const back: CardData = {
      ...((cardData.back as CardData) ?? {}),
      language: cardData.language ?? 'zh',
      type: backConfig?.type ?? '卡背',
    }
    if (backConfig?.is_back !== undefined) back.is_back = backConfig.is_back
    if (backConfig?.location_type !== undefined) back.location_type = backConfig.location_type
    updateCard({ version: '2.0', back })
    setOpen(false)
    message.success(t('cardEditor.panel.versionConvertSuccess', '成功转换为2.0版本！'))
    // 切到背面让用户直接看到新生成的背面（对等旧交互）
    setSide('back')
  }

  return (
    <>
      <Button size="small" icon={<SwapOutlined />} onClick={() => setOpen(true)}>
        {t('cardEditor.panel.convertToV2', '转换为2.0版本')}
      </Button>
      <Modal
        open={open}
        title={t('cardEditor.panel.convertToV2Confirm', '转换为2.0版本')}
        okText={t('cardEditor.panel.convertToV2', '转换为2.0版本')}
        onOk={convert}
        onCancel={() => setOpen(false)}
        width={460}
      >
        <Alert
          type="info"
          showIcon
          message={t('cardEditor.panel.versionConvertInfo', '版本转换信息')}
          description={
            <>
              <div>{t('cardEditor.panel.versionConvertDescription', '将当前卡牌转换为双面卡牌')}</div>
              <div style={{ marginTop: 6, fontWeight: 500 }}>
                {t('cardEditor.panel.convertWillCreateBack', '系统将自动设置合适的背面类型。')}
              </div>
            </>
          }
          style={{ marginBottom: 12 }}
        />
        <Typography.Paragraph style={{ marginBottom: 4 }}>
          <strong>{t('cardEditor.panel.currentCard', '当前卡牌')}:</strong> {cardName || '-'}
        </Typography.Paragraph>
        <Typography.Paragraph style={{ marginBottom: 4 }}>
          <strong>{t('cardEditor.panel.currentType', '当前类型')}:</strong> {cardType || '-'}
        </Typography.Paragraph>
        <Typography.Text type="secondary" style={{ fontSize: 12 }}>
          {t('cardEditor.panel.autoSetBackType', '将自动设置背面类型')}: {backConfig?.type ?? '卡背'}
        </Typography.Text>
      </Modal>
    </>
  )
}
