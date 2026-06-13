// 表单编辑面板：cardTypeConfigs 驱动动态表单（控件映射见 FieldControl），双面卡支持正背切换
import { useCallback } from 'react'
import { Button, Empty, Flex, Form, Radio, Select, Typography, App as AntApp } from 'antd'
import { SaveOutlined } from '@ant-design/icons'
import { useTranslation } from 'react-i18next'
import { cardTypeConfigs, cardTypeOptions } from '../../config/cardTypeConfigs'
import { saveFileContent } from '../../shared/api/workspace'
import { useWorkspaceStore, type CardData, type CardSide } from '../../shared/store/workspace'
import PanelHeader from '../../shared/ui/PanelHeader'
import FieldHelp from '../../shared/ui/FieldHelp'
import ConvertToV2Button from './ConvertToV2Button'
import ExportButton from './ExportButton'
import FieldControl, { isFieldVisible } from './FieldControl'
import TextBoundaryEditor, { type TextBoundary } from './TextBoundaryEditor'
import CardTagsEditor from './controls/CardTagsEditor'

/** back 缺失时的稳定空对象（避免每次渲染生成新引用） */
const EMPTY_SIDE: CardData = {}

export default function FormEditPanel() {
  const { t } = useTranslation()
  const { message } = AntApp.useApp()
  const currentPath = useWorkspaceStore((s) => s.currentPath)
  const cardData = useWorkspaceStore((s) => s.cardData)
  const side = useWorkspaceStore((s) => s.currentSide)
  const dirty = useWorkspaceStore((s) => s.dirty)
  const setSide = useWorkspaceStore((s) => s.setSide)
  const updateSideField = useWorkspaceStore((s) => s.updateSideField)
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

  const isDoubleSided = cardData.version === '2.0'
  const sideData =
    isDoubleSided && side === 'back' ? ((cardData.back as CardData) ?? EMPTY_SIDE) : cardData
  const cardType = String(sideData.type ?? '')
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
          <Flex gap={8}>
            <ExportButton />
            <ConvertToV2Button />
            <Button
              type="primary"
              size="small"
              icon={<SaveOutlined />}
              disabled={!dirty}
              onClick={save}
            >
              {t('common.save', '保存')}
            </Button>
          </Flex>
        }
      />
      <div style={{ flex: 1, overflow: 'auto', padding: 16 }}>
        {isDoubleSided && (
          <Flex justify="center" style={{ marginBottom: 12 }}>
            <Radio.Group
              value={side}
              buttonStyle="solid"
              size="small"
              onChange={(e) => setSide(e.target.value as CardSide)}
            >
              <Radio.Button value="front">{t('cardEditor.panel.frontSide', '正面')}</Radio.Button>
              <Radio.Button value="back">{t('cardEditor.panel.backSide', '反面')}</Radio.Button>
            </Radio.Group>
          </Flex>
        )}
        <Form layout="vertical" size="small">
          <Form.Item label={t('cardEditor.cardType', '卡牌类型')}>
            <Select
              value={cardType}
              options={cardTypeOptions}
              onChange={(v) => updateSideField('type', v)}
              showSearch
            />
          </Form.Item>
          {config ? (
            config.fields
              .filter((f) => isFieldVisible(f, sideData))
              .map((f) => (
                <Form.Item
                  key={f.key}
                  label={<FieldHelp label={f.name} help={f.helpText} />}
                  style={{ marginBottom: 12 }}
                >
                  <FieldControl
                    field={f}
                    value={sideData[f.key]}
                    onChange={(v) => updateSideField(f.key, v)}
                  />
                </Form.Item>
              ))
          ) : (
            <Empty description={`未知卡型: ${cardType}`} />
          )}
        </Form>
        {/* 共享区：文本边界 + 卡牌标签，按当前面读写（对等旧 FormEditPanel 共享组件区） */}
        {config && (
          <TextBoundaryEditor
            value={sideData.text_boundary as Partial<TextBoundary> | undefined}
            onChange={(v) => updateSideField('text_boundary', v)}
          />
        )}
        {config && (
          <CardTagsEditor
            data={sideData}
            onChange={(tags) =>
              Object.entries(tags).forEach(([k, v]) => updateSideField(k, v))
            }
          />
        )}
      </div>
    </Flex>
  )
}
