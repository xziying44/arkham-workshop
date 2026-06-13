// 表单编辑面板：cardTypeConfigs 驱动动态表单（控件映射见 FieldControl）
import { useCallback } from 'react'
import { Button, Empty, Flex, Form, Select, Typography, App as AntApp } from 'antd'
import { SaveOutlined } from '@ant-design/icons'
import { useTranslation } from 'react-i18next'
import { cardTypeConfigs, cardTypeOptions } from '../../config/cardTypeConfigs'
import { saveFileContent } from '../../shared/api/workspace'
import { useWorkspaceStore } from '../../shared/store/workspace'
import PanelHeader from '../../shared/ui/PanelHeader'
import FieldControl, { isFieldVisible } from './FieldControl'
import CardTagsEditor from './controls/CardTagsEditor'

export default function FormEditPanel() {
  const { t } = useTranslation()
  const { message } = AntApp.useApp()
  const currentPath = useWorkspaceStore((s) => s.currentPath)
  const cardData = useWorkspaceStore((s) => s.cardData)
  const dirty = useWorkspaceStore((s) => s.dirty)
  const updateCard = useWorkspaceStore((s) => s.updateCard)
  const markSaved = useWorkspaceStore((s) => s.markSaved)

  const save = useCallback(async () => {
    if (!currentPath || !cardData) return
    try {
      await saveFileContent(currentPath, JSON.stringify(cardData, null, 2))
      markSaved()
      message.success(t('common.saveSuccess', '保存成功'))
    } catch (e) {
      message.error(String(e))
    }
  }, [currentPath, cardData, markSaved, message, t])

  if (!cardData) {
    return (
      <Flex align="center" justify="center" style={{ height: '100%' }}>
        <Empty description={t('workspaceMain.fileTree.emptyText')} />
      </Flex>
    )
  }

  const cardType = String(cardData.type ?? '')
  const config = cardTypeConfigs[cardType]

  return (
    <Flex vertical style={{ height: '100%' }}>
      <PanelHeader
        title={
          <Typography.Text style={{ fontFamily: 'var(--ak-font-mono)', fontSize: 12 }}>
            {currentPath}
            {dirty ? ' *' : ''}
          </Typography.Text>
        }
        extra={
          <Button
            type="primary"
            size="small"
            icon={<SaveOutlined />}
            disabled={!dirty}
            onClick={save}
          >
            {t('common.save', '保存')}
          </Button>
        }
      />
      <div style={{ flex: 1, overflow: 'auto', padding: 16 }}>
        <Form layout="vertical" size="small">
          <Form.Item label={t('cardEditor.cardType', '卡牌类型')}>
            <Select
              value={cardType}
              options={cardTypeOptions}
              onChange={(v) => updateCard({ type: v })}
              showSearch
            />
          </Form.Item>
          {config ? (
            config.fields
              .filter((f) => isFieldVisible(f, cardData))
              .map((f) => (
                <Form.Item
                  key={f.key}
                  label={f.name}
                  help={f.helpText}
                  style={{ marginBottom: 12 }}
                >
                  <FieldControl
                    field={f}
                    value={cardData[f.key]}
                    onChange={(v) => updateCard({ [f.key]: v })}
                  />
                </Form.Item>
              ))
          ) : (
            <Empty description={`未知卡型: ${cardType}`} />
          )}
        </Form>
        {/* 共享区：卡牌标签（对等旧 FormEditPanel 共享组件区） */}
        {config && <CardTagsEditor data={cardData} onChange={(tags) => updateCard(tags)} />}
      </div>
    </Flex>
  )
}
